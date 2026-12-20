// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/scavenger.cc, src/heap/scavenger.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_internal::{ARRAY_BUFFER_EXTENSION_TAG, MB, TagRange};
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandle, JobHandleVtable, JobTask, Platform, PlatformVtable, TaskPriority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::atomic::{AtomicBaseBool, AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED, atomic};
use crate::lib::functional::{function_106, function_3, function_86};
use crate::lib::hash_table::{
    HashConstIteratorHeapObjectTaggedHashValueTypeHashNodePtr, HashIteratorEphemeronHashTable, HashNodeUsizePairVector,
    __hash_iterator,
};
use crate::lib::iterator::{WrapIterUsizePairPtr_4, __wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrJobHandle, UniquePtrJobTask, UniquePtrJobTask_3, UniquePtrQuarantinedPageSweeper, UniquePtrScavenger,
    UniquePtrScavengerJobTask, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_246_VALUE, SOURCE_LOCATION_IMPL_491_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{get_0_3, get_1_2, get_2_2};
use crate::lib::unordered_map::{
    UnorderedMapI32FlatHashSet, UnorderedMapMap, UnorderedMapUsizePairVector, __hash_map_const_iterator,
    __hash_map_iterator, eq, eq_hash_const_iterator,
};
use crate::lib::utility::{PairEphemeronHashTableTaggedConst, PairHeapObjectTaggedConstMap, pair};
use crate::lib::vector::{
    VectorHeapObjectTaggedTupleAllocator, VectorHeapObjectTaggedUnorderedMapAllocator, VectorParallelWorkItem,
    VectorPinnedObjectEntry, VectorScavenger, VectorUsizePairAllocatorUsize,
};
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::LazyInstanceImplMutex;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_collections_gen;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    AccessMode, AllocationSpace, AllocationType, CompactionSpaceKind, GarbageCollector, HeapObjectReferenceType,
    RELAXED_LOAD, RELAXED_STORE, TAGGED_SIZE, ThreadKind, TrustedPointerMode,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::cmp_eq_impl_allocation_space;
use crate::src::copies::lib::memory::{make_unique_job_task, make_unique_scavenger, make_unique_scavenger_job_task};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::{mark_compact, minor_mark_sweep};
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeper, ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, SlotCallbackResult};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base::worklist::{
    Worklist, WorklistEphemeronHashTable128, WorklistJSWeakRef, WorklistLocal, WorklistLocalEphemeronHashTable128,
    WorklistLocalJSWeakRef, WorklistLocalWeakCell, WorklistWeakCell,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitorBase;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::FreeMode;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{
    ClearStaleLeftTrimmedPointerVisitor, Heap, IterateRootsMode, SkipRoot, StackScanMode, WeakObjectRetainer,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    HeapVisitorVtable, MaybeObjectSize, NewSpaceVisitor, UsePrecomputedObjectSize, VisitMapPointerIfNeeded,
};
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::marking_visitor::{VisitExternalPointer, VisitPointers, VisitPointers_2};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, OldSpace, PagedSpaceBase};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::SlotType;
use crate::src::heap::spaces::{PageIteratorImpl, Space, SpaceVtable};
use crate::src::heap::zapping::{should_zap_garbage, zap_block, zap_value};
use crate::src::init::v8::V8;
use crate::src::objects::casting::{cast, gc_safe_cast, sbx_cast_ptr, unchecked_cast_heap_object};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase,
    ObjectHashTableBase,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, RemoveUnregisterTokenMode, WeakCell};
use crate::src::objects::map::{Map, ObjectFields, VisitorId};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{
    UpdateHeapObjectReferenceSlot, update_heap_object_reference_slot_compressed_heap_object_slot,
    update_heap_object_reference_slot_full_heap_object_slot,
};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::objects_body_descriptors::{
    BodyDescriptorBase, IterateBody, IterateCustomWeakPointer, IteratePointers, JSWeakRefBodyDescriptor,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullHeapObjectSlot, FullMaybeObjectSlot, FullObjectSlot, SlotBaseCompressedMaybeObjectSlot,
    SlotBaseCompressedObjectSlot, SlotBaseFullObjectSlot, TrustedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, String, ThinString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{UnionHeapObjectWeakHeapObject, UnionJSReceiver};
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::compactible_external_entity_table::EvacuateMarkMode;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::utils::utils::{TimedScope, print_isolate};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorI32FlatHashSetPolicy, ne, raw_hash_set,
};

/// Remove this crashkey after chromium:1010312 is fixed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFullHeapCrashKey {
    pub active: bool,
}

impl rt::Destroy for ScopedFullHeapCrashKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedFullHeapCrashKey) { ScopedFullHeapCrashKey::destroy(this) }
}

/// A semi-space copying garbage collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector {
    pub heap: *mut Heap,
    pub quarantined_page_sweeper: UniquePtrQuarantinedPageSweeper,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectAge {
    Old,
    Young,
}

pub unsafe fn add_to_remembered_set<const TYPE: u32, const N: usize>(
    heap: *const Heap,
    host: TaggedHeapObject,
    slot: usize,
) {
    let chunk = MemoryChunk::from_heap_object_heap_object(host);
    let page = sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata_with_isolate(
        chunk,
        Heap::isolate(heap),
    ));
    RememberedSet::<TYPE>::insert::<
        { AccessMode::ATOMIC as i32 },
        N,
        { BasicSlotSetAccessMode::ATOMIC as u8 },
        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
    >(page, MemoryChunk::offset(chunk, slot));
}

pub unsafe fn heap_object_will_be_old(heap: *const Heap, object: TaggedHeapObject) -> bool {
    if !HeapLayout::in_young_generation_heap_object(object) {
        return true;
    }
    if HeapLayout::in_any_large_space(object) {
        return true;
    }
    if HeapLayout::is_self_forwarded(object)
        && BasePage::will_be_promoted(BasePage::from_heap_object_isolate(Heap::isolate(heap), object))
    {
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn is_unscavenged_heap_object(object: TaggedObject) -> bool {
    Heap::in_from_page(object)
        && !HeapObject::map_word(
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object).arrow(),
            RELAXED_LOAD,
        )
        .is_forwarding_address()
}

pub unsafe fn is_unscavenged_heap_object_slot(heap: *mut Heap, p: FullObjectSlot) -> bool {
    is_unscavenged_heap_object(p.deref())
}

pub unsafe fn is_unscavenged_heap_object_slot_plain(p0: *mut Heap, p1: usize) -> bool {
    is_unscavenged_heap_object_slot(p0, rt::same_bytes(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessorRetainer {
    pub base: WeakObjectRetainer,
    pub heap: *const Heap,
}

impl ScavengerWeakObjectsProcessorRetainer {
    #[inline]
    pub unsafe fn new(heap: *const Heap) -> Self {
        let mut this = Self { base: WeakObjectRetainer::new(), heap };
        this.base.vptr = &raw const SCAVENGER_WEAK_OBJECTS_PROCESSOR_RETAINER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn retain_as(this: *mut Self, object: TaggedObject) -> TaggedObject {
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
        if is_unscavenged_heap_object(TaggedObject::from_tagged_impl(heap_object.base)) {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        if !Heap::in_from_page_heap_object(heap_object) {
            return object;
        }
        let map_word = HeapObject::map_word(heap_object.arrow(), RELAXED_LOAD);
        let retained_as = map_word.to_forwarding_address(heap_object);
        TaggedObject::from_tagged_impl(retained_as.base)
    }

    #[inline]
    pub unsafe fn should_record_slots(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn record_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        object: TaggedHeapObject,
    ) {
        // `JSFinalizationRegistry` objects are generally long living and thus are
        // unlikely to be young.
        if heap_object_will_be_old((*this).heap, host) && !heap_object_will_be_old((*this).heap, object) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }, 0>(
                (*this).heap,
                host,
                slot.base.address(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessorRetainerVtable {
    pub destroy: unsafe fn(*mut ScavengerWeakObjectsProcessorRetainer),
    pub delete: unsafe fn(*mut ScavengerWeakObjectsProcessorRetainer),
    pub retain_as: unsafe fn(*mut ScavengerWeakObjectsProcessorRetainer, usize) -> TaggedObject,
    pub should_record_slots: unsafe fn(*const ScavengerWeakObjectsProcessorRetainer) -> bool,
    pub record_slot: unsafe fn(*mut ScavengerWeakObjectsProcessorRetainer, usize, usize, usize),
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn process(heap: *mut Heap, js_weak_refs: *mut WorklistJSWeakRef, weak_cells: *mut WorklistWeakCell) {
        let mut weak_object_retainer = ScavengerWeakObjectsProcessorRetainer::new(heap);
        // Iterate the weak list of dirty finalization registries. Dead registries
        // are dropped from the list, and addresses of live scavenged registries are
        // updated.
        Heap::process_dirty_js_finalization_registries(heap, &raw mut weak_object_retainer as *mut WeakObjectRetainer);
        // Clear the target field of JSWeakRef if the target is dead.
        Self::process_js_weak_refs(heap, js_weak_refs);
        // For each WeakCell:
        // 1) If the target is dead, clear the target field, mark the finalization
        // registry as dirty, and schedule it to be cleaned up (in a task). 2) If
        // the unregister token is dead, clear the token field and remove the cell
        // from the registry's token-to-cell map.
        Self::process_weak_cells(heap, weak_cells);
    }
}

impl ScavengerWeakObjectsProcessorRetainer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WeakObjectRetainer::destroy(this as *mut WeakObjectRetainer); }
}

pub static SCAVENGER_WEAK_OBJECTS_PROCESSOR_RETAINER_VTABLE: rt::Const<(
    rt::VTable<ScavengerWeakObjectsProcessorRetainerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerWeakObjectsProcessorRetainerVtable {
        destroy: ScavengerWeakObjectsProcessorRetainer::destroy,
        delete: |p0| unsafe {
            ScavengerWeakObjectsProcessorRetainer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        retain_as: |p0, p1| unsafe { ScavengerWeakObjectsProcessorRetainer::retain_as(p0, rt::same_bytes(p1)) },
        should_record_slots: ScavengerWeakObjectsProcessorRetainer::should_record_slots,
        record_slot: |p0, p1, p2, p3| unsafe {
            ScavengerWeakObjectsProcessorRetainer::record_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
    },
},));

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn process_field<dead_callback_auto: Copy>(
        heap: *const Heap,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        dead_callback: dead_callback_auto,
    ) where
        dead_callback_auto: Call_3,
    {
        let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(slot.load());
        if Heap::in_from_page_heap_object(object) {
            if is_unscavenged_heap_object(TaggedObject::from_tagged_impl(object.base)) {
                // The object is dead.
                <dead_callback_auto as Call_3>::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
                let new_object = map_word.to_forwarding_address(object);
                // `host` is younger than `object`, but in rare cases
                // `host` could be promoted to old gen while `object` remains in
                // young gen. For such cases a write barrier is needed to update the
                // old-to-new remembered set.
                slot.store(TaggedObject::from_tagged_impl(new_object.base));
                if heap_object_will_be_old(heap, host) {
                    if !heap_object_will_be_old(heap, new_object) {
                        add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }, 0>(
                            heap,
                            host,
                            slot.base.address(),
                        );
                    } else if HeapLayout::in_writable_shared_space(new_object) {
                        add_to_remembered_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }, 3>(
                            heap,
                            host,
                            slot.base.address(),
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn process_js_weak_refs(heap: *mut Heap, js_weak_refs: *mut WorklistJSWeakRef) {
        let on_dead_target_callback = ScavengerWeakObjectsProcessorProcessJSWeakRefsClosure { heap };
        rt::scoped!(WorklistLocalJSWeakRef, local_js_weak_refs = WorklistLocalJSWeakRef::new(js_weak_refs));
        let mut js_weak_ref = <Tagged<JSWeakRef>>::new();
        while WorklistLocalJSWeakRef::pop(&raw mut local_js_weak_refs, &raw mut js_weak_ref) {
            Self::process_field::<ScavengerWeakObjectsProcessorProcessJSWeakRefsClosure>(
                heap,
                js_weak_ref.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*js_weak_ref.arrow()).target
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                on_dead_target_callback,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessorProcessJSWeakRefsClosure {
    pub heap: *mut Heap,
}

impl ScavengerWeakObjectsProcessorProcessJSWeakRefsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, host: TaggedHeapObject, p2: TaggedHeapObject) {
        JSWeakRef::set_target(
            cast::<TaggedHeapObject, Tagged<JSWeakRef>, JSWeakRef, HeapObject>(host).arrow(),
            <TaggedUnion<UnionJSReceiver>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(Heap::isolate((*this).heap)).undefined_value(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn process_weak_cells(heap: *mut Heap, weak_cells: *mut WorklistWeakCell) {
        let on_slot_updated_callback = ScavengerWeakObjectsProcessorProcessWeakCellsClosure { heap };
        let on_dead_target_callback =
            ScavengerWeakObjectsProcessorProcessWeakCellsClosure_2 { heap, on_slot_updated_callback };
        let on_dead_unregister_token_callback =
            ScavengerWeakObjectsProcessorProcessWeakCellsClosure_3 { heap, on_slot_updated_callback };
        rt::scoped!(WorklistLocalWeakCell, local_weak_cells = WorklistLocalWeakCell::new(weak_cells));
        let mut weak_cell = <Tagged<WeakCell>>::new();
        while WorklistLocalWeakCell::pop(&raw mut local_weak_cells, &raw mut weak_cell) {
            Self::process_field::<ScavengerWeakObjectsProcessorProcessWeakCellsClosure_2>(
                heap,
                weak_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_cell.arrow()).target
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                on_dead_target_callback,
            );
            Self::process_field::<ScavengerWeakObjectsProcessorProcessWeakCellsClosure_3>(
                heap,
                weak_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_cell.arrow()).unregister_token
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                on_dead_unregister_token_callback,
            );
        }
        Heap::post_finalization_registry_cleanup_task_if_needed(heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessorProcessWeakCellsClosure {
    pub heap: *mut Heap,
}

impl ScavengerWeakObjectsProcessorProcessWeakCellsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: TaggedHeapObject,
        slot: CompressedObjectSlot,
        target: TaggedHeapObject,
    ) {
        if heap_object_will_be_old((*this).heap, object) && !heap_object_will_be_old((*this).heap, target) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }, 0>(
                (*this).heap,
                object,
                slot.base.address(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessorProcessWeakCellsClosure_2 {
    pub heap: *mut Heap,
    pub on_slot_updated_callback: ScavengerWeakObjectsProcessorProcessWeakCellsClosure,
}

impl ScavengerWeakObjectsProcessorProcessWeakCellsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, host: TaggedHeapObject, p2: TaggedHeapObject) {
        let weak_cell = cast::<TaggedHeapObject, Tagged<WeakCell>, WeakCell, HeapObject>(host);
        // The WeakCell is liove but its value is dead. WeakCell retains the
        // JSFinalizationRegistry, so it's also guaranteed to be live.
        let finalization_registry = cast::<
            Tagged<JSFinalizationRegistry>,
            Tagged<JSFinalizationRegistry>,
            JSFinalizationRegistry,
            JSFinalizationRegistry,
        >(WeakCell::finalization_registry(weak_cell.arrow()));
        if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.arrow()) {
            {
                rt::temp!(t, function_106);
                Heap::enqueue_dirty_js_finalization_registry(
                    (*this).heap,
                    finalization_registry,
                    {
                        function_106::construct::<ScavengerWeakObjectsProcessorProcessWeakCellsClosure>(
                            t.p(),
                            (*this).on_slot_updated_callback,
                        );
                        t.live()
                    },
                    WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                );
            }
        }
        // We're modifying the pointers in WeakCell and JSFinalizationRegistry
        // during GC; thus we need to record the slots it writes. The normal
        // write barrier is not enough, since it's disabled before GC.
        WeakCell::nullify::<ScavengerWeakObjectsProcessorProcessWeakCellsClosure>(
            weak_cell.arrow(),
            Heap::isolate((*this).heap),
            (*this).on_slot_updated_callback,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessorProcessWeakCellsClosure_3 {
    pub heap: *mut Heap,
    pub on_slot_updated_callback: ScavengerWeakObjectsProcessorProcessWeakCellsClosure,
}

impl ScavengerWeakObjectsProcessorProcessWeakCellsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, host: TaggedHeapObject, dead_unregister_token: TaggedHeapObject) {
        let weak_cell = cast::<TaggedHeapObject, Tagged<WeakCell>, WeakCell, HeapObject>(host);
        // The unregister token is dead. Remove any corresponding entries in
        // the key map. Multiple WeakCell with the same token will have all
        // their unregister_token field set to undefined when processing the
        // first WeakCell. Like above, we're modifying pointers during GC, so
        // record the slots.
        let finalization_registry = cast::<
            Tagged<JSFinalizationRegistry>,
            Tagged<JSFinalizationRegistry>,
            JSFinalizationRegistry,
            JSFinalizationRegistry,
        >(WeakCell::finalization_registry(weak_cell.arrow()));
        JSFinalizationRegistry::remove_unregister_token::<ScavengerWeakObjectsProcessorProcessWeakCellsClosure>(
            finalization_registry.arrow(),
            dead_unregister_token,
            Heap::isolate((*this).heap),
            RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
            (*this).on_slot_updated_callback,
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self, host: TaggedHeapObject, dead_unregister_token: TaggedHeapObject);
}

impl Call_3 for ScavengerWeakObjectsProcessorProcessJSWeakRefsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, host: TaggedHeapObject, p2: TaggedHeapObject) {
        ScavengerWeakObjectsProcessorProcessJSWeakRefsClosure::call(this, host, p2)
    }
}

impl builtins_collections_gen::Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>
    for ScavengerWeakObjectsProcessorProcessWeakCellsClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) {
        ScavengerWeakObjectsProcessorProcessWeakCellsClosure::call(this, object, slot, target)
    }
}

impl Call_3 for ScavengerWeakObjectsProcessorProcessWeakCellsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, host: TaggedHeapObject, p2: TaggedHeapObject) {
        ScavengerWeakObjectsProcessorProcessWeakCellsClosure_2::call(this, host, p2)
    }
}

impl Call_3 for ScavengerWeakObjectsProcessorProcessWeakCellsClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, host: TaggedHeapObject, dead_unregister_token: TaggedHeapObject) {
        ScavengerWeakObjectsProcessorProcessWeakCellsClosure_3::call(this, host, dead_unregister_token)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger {
    pub heap: *mut Heap,
    pub local_empty_chunks: WorklistLocal<*mut MutablePage, 64>,
    pub local_copied_list: WorklistLocal<ScavengedObjectListEntry, 256>,
    pub local_promoted_list: WorklistLocal<ScavengedObjectListEntry, 256>,
    pub local_ephemeron_table_list: WorklistLocalEphemeronHashTable128,
    pub local_js_weak_refs_list: WorklistLocalJSWeakRef,
    pub local_weak_cells_list: WorklistLocalWeakCell,
    pub local_ephemeron_remembered_set: UnorderedMapI32FlatHashSet,
    pub local_surviving_new_large_objects: UnorderedMapMap,
    pub copied_size: usize,
    pub promoted_size: usize,
    pub allocator: EvacuationAllocator,
    pub rng: optional<RandomNumberGenerator>,
    pub is_logging: bool,
    pub shared_string_table: bool,
    pub mark_shared_heap: bool,
    pub shortcut_strings: bool,
    pub should_handle_weak_objects_weakly: bool,
    pub promote_all_young_objects: bool,
}

impl Scavenger {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        EvacuationAllocator::destroy(&raw mut (*this).allocator);
        UnorderedMapMap::destroy(&raw mut (*this).local_surviving_new_large_objects);
        UnorderedMapI32FlatHashSet::destroy_i32_flat_hash_set(&raw mut (*this).local_ephemeron_remembered_set);
        WorklistLocalWeakCell::destroy(&raw mut (*this).local_weak_cells_list);
        WorklistLocalJSWeakRef::destroy(&raw mut (*this).local_js_weak_refs_list);
        WorklistLocalEphemeronHashTable128::destroy(&raw mut (*this).local_ephemeron_table_list);
        WorklistLocal::<ScavengedObjectListEntry, 256>::destroy(&raw mut (*this).local_promoted_list);
        WorklistLocal::<ScavengedObjectListEntry, 256>::destroy(&raw mut (*this).local_copied_list);
        WorklistLocal::<*mut MutablePage, 64>::destroy(&raw mut (*this).local_empty_chunks);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Scavenger::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengedObjectListEntry {
    pub heap_object: TaggedHeapObject,
    pub map: Tagged<Map>,
    pub size: StrongAlias<HeapObjectSizeTag, u32>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromotionHeapChoice {
    PromoteIntoLocalHeap,
    PromoteIntoSharedHeap,
}

impl ScavengedObjectListEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            heap_object: TaggedHeapObject::new(),
            map: <Tagged<Map>>::new(),
            size: rt::zeroed!(StrongAlias<HeapObjectSizeTag, u32>),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).heap_object = (*p1).heap_object;
        (*this).map = (*p1).map;
        (*this).size = (*p1).size;
        this
    }
}

impl Scavenger {
    #[inline]
    pub unsafe fn bytes_copied(this: *const Self) -> usize { (*this).copied_size }

    #[inline]
    pub unsafe fn bytes_promoted(this: *const Self) -> usize { (*this).promoted_size }

    #[inline]
    pub unsafe fn promote_all_young_objects(this: *const Self) -> bool { (*this).promote_all_young_objects }
}

impl PromotionHeapChoice {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn promotion_heap_choice(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Scavenger {
    /// Number of objects to process before interrupting for potentially waking
    /// up other tasks.
    pub const INTERRUPT_THRESHOLD: i32 = 128;

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap }

    #[inline(always)]
    pub unsafe fn should_handle_weak_objects_weakly(this: *const Self) -> bool {
        (*this).should_handle_weak_objects_weakly
    }
}

impl rt::Destroy for Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scavenger) { Scavenger::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase<ConcreteVisitor, const EXPECTED_OBJECT_AGE: i32> {
    pub base: NewSpaceVisitor<ConcreteVisitor>,
    pub scavenger: *mut Scavenger,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

impl ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::destroy(
            this as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::new(Heap::isolate(Scavenger::heap(scavenger))),
            scavenger,
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        let handle = slot.relaxed_load_handle();
        let heap = Scavenger::heap((*this).scavenger);
        let table = Isolate::external_pointer_table(Heap::isolate(heap));
        // For survivor objects, mark their EPT entries when they are
        // copied. Scavenger then sweeps the young EPT space at the end of
        // collection, reclaiming unmarked EPT entries.
        ExternalPointerTable::mark(
            table,
            Heap::young_external_pointer_space(heap),
            handle,
            slot.base.address(),
            slot.tag_range(),
        );
        let array_buffer_extension: *mut ArrayBufferExtension =
            if slot.tag_range().eq(TagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                ExternalPointerTable::get(table, handle, TagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
                    as *mut ArrayBufferExtension
            } else {
                std::ptr::null_mut::<ArrayBufferExtension>()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::young_mark(array_buffer_extension);
        }
    }
}

impl ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::destroy(
            this as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::new(Heap::isolate(Scavenger::heap(scavenger))),
            scavenger,
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        let mut handle = slot.relaxed_load_handle();
        let heap = Scavenger::heap((*this).scavenger);
        let table = Isolate::external_pointer_table(Heap::isolate(heap));
        // When promoting, we evacuate the entry from new to old space.
        // Entries in the young EPT space are allocated unmarked and Scavenger
        // never runs during incremental marking, so the entry must be unmarked.
        handle = ExternalPointerTable::evacuate(
            table,
            Heap::young_external_pointer_space(heap),
            Heap::old_external_pointer_space(heap),
            handle,
            slot.base.address(),
            EvacuateMarkMode::LeaveUnmarked,
            slot.tag_range(),
        );
        let array_buffer_extension: *mut ArrayBufferExtension =
            if slot.tag_range().eq(TagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                ExternalPointerTable::get(table, handle, TagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
                    as *mut ArrayBufferExtension
            } else {
                std::ptr::null_mut::<ArrayBufferExtension>()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::young_mark_promoted(array_buffer_extension);
        }
    }
}

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32>
    ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>
{
    #[inline(always)]
    pub unsafe fn use_precomputed_object_size() -> bool { true }

    #[inline(always)]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        ConcreteVisitor: HandleSlot,
    {
        Self::visit_pointers_impl(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        ConcreteVisitor: HandleSlot,
    {
        Self::visit_pointers_impl_compressed_maybe_object_slot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_custom_weak_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        ConcreteVisitor: HandleSlot,
    {
        if Scavenger::should_handle_weak_objects_weakly((*this).scavenger) {
            return;
        }
        // Strongify the weak pointers.
        Self::visit_pointers_impl(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_js_weak_ref(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<JSWeakRef>,
        maybe_size: MaybeObjectSize,
    ) -> usize
    where
        Scavenger: ShouldRecordWeakObject<EXPECTED_OBJECT_AGE>,
        HeapVisitorVtable<ConcreteVisitor>: VisitMapPointerIfNeeded<{ VisitorId::VisitJSObject as u32 }>,
        JSWeakRefBodyDescriptor: IterateBody<ConcreteVisitor>,
    {
        Scavenger::record_js_weak_ref_if_needed::<EXPECTED_OBJECT_AGE>((*this).scavenger, object);
        HeapVisitorVtable::<ConcreteVisitor>::visit_js_weak_ref_2::<
            ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>,
        >(&raw mut (*(this as *mut NewSpaceVisitor<ConcreteVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn visit_weak_cell(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<WeakCell>,
        maybe_size: MaybeObjectSize,
    ) -> usize
    where
        Scavenger: ShouldRecordWeakObject<EXPECTED_OBJECT_AGE>,
        HeapVisitorVtable<ConcreteVisitor>: VisitMapPointerIfNeeded<{ VisitorId::VisitWeakCell as u32 }>,
        BodyDescriptorBase: IteratePointers<ConcreteVisitor> + IterateCustomWeakPointer<ConcreteVisitor>,
    {
        Scavenger::record_weak_cell_if_needed::<EXPECTED_OBJECT_AGE>((*this).scavenger, object);
        HeapVisitorVtable::<ConcreteVisitor>::visit_weak_cell_2::<
            ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>,
        >(&raw mut (*(this as *mut NewSpaceVisitor<ConcreteVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn cast<T: Copy>(object: TaggedHeapObject, heap: *const Heap) -> Tagged<T> {
        gc_safe_cast::<T>(TaggedObject::from_tagged_impl(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        ConcreteVisitor: HandleSlot,
    {
        let mut slot = start;
        while slot.base.lt(end.base) {
            'next: {
                let optional_object = HeapVisitorVtable::<ConcreteVisitor>::get_object_filter_read_only_and_smi_fast(
                    &raw const (*this).base.base.base,
                    slot,
                );
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object =
                    TaggedMaybeObject::from_tagged_object(*optional::<TaggedObject>::deref(&raw const optional_object));
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.base.get_heap_object_with_result(&raw mut heap_object) {
                    <ConcreteVisitor as HandleSlot>::handle_slot(
                        this as *mut ConcreteVisitor,
                        host,
                        CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBaseCompressedMaybeObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedMaybeObjectSlot);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        ConcreteVisitor: HandleSlot,
    {
        let mut slot = start;
        while slot.base.lt(end.base) {
            'next: {
                let optional_object = HeapVisitorVtable::<ConcreteVisitor>::get_object_filter_read_only_and_smi_fast_compressed_object_slot(&raw const (*this).base.base.base, slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional::<TaggedObject>::deref(&raw const optional_object);
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.base.get_heap_object_with_result(&raw mut heap_object) {
                    <ConcreteVisitor as HandleSlot>::handle_slot(
                        this as *mut ConcreteVisitor,
                        host,
                        CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBaseCompressedObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedObjectSlot);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase_2<ConcreteVisitor, const EXPECTED_OBJECT_AGE: i32> {
    pub destroy: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>),
    pub delete: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>),
    pub visit_pointers:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize, usize),
    pub visit_pointers_2:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize, usize),
    pub visit_instruction_stream_pointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_custom_weak_pointers:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_custom_weak_pointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_ephemeron:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, i32, usize, usize),
    pub visit_code_target:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, *mut RelocInfo),
    pub visit_embedded_pointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, *mut RelocInfo),
    pub visit_external_reference:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, *mut RelocInfo),
    pub visit_internal_reference:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, *mut RelocInfo),
    pub visit_off_heap_target:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, *mut RelocInfo),
    pub visit_external_pointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_trusted_pointer: unsafe fn(
        *mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>,
        usize,
        TrustedPointerSlot,
        i32,
    ),
    pub visit_protected_pointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_protected_pointer_2:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, usize),
    pub visit_trusted_pointer_table_entry:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, u32),
    pub visit_js_dispatch_table_entry_2:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, usize),
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBase_2<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerObjectVisitorBase_2::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> {
        destroy: ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::destroy,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_pointers_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_custom_weak_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_code_target(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_embedded_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_trusted_pointer(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::trusted_pointer_mode(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_map_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBase_2<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerObjectVisitorBase_2::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> {
        destroy: ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::destroy,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_pointers_compressed_maybe_object_slot(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_custom_weak_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_code_target(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_embedded_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_trusted_pointer(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::trusted_pointer_mode(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_map_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32> UsePrecomputedObjectSize
    for ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>
{
    #[inline(always)]
    unsafe fn use_precomputed_object_size() -> bool {
        ScavengerObjectVisitorBase::<ConcreteVisitor, EXPECTED_OBJECT_AGE>::use_precomputed_object_size()
    }
}

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32> VisitPointers
    for ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>
where
    ConcreteVisitor: HandleSlot,
{
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        ScavengerObjectVisitorBase::<ConcreteVisitor, EXPECTED_OBJECT_AGE>::visit_pointers(this, host, start, end)
    }
}

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32> VisitPointers_2
    for ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>
where
    ConcreteVisitor: HandleSlot,
{
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        ScavengerObjectVisitorBase::<ConcreteVisitor, EXPECTED_OBJECT_AGE>::visit_pointers_compressed_maybe_object_slot(
            this, host, start, end,
        )
    }
}

impl VisitExternalPointer for ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_external_pointer(
            this, host, slot,
        )
    }
}

impl VisitExternalPointer for ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_external_pointer(
            this, host, slot,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitor {
    pub base: ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
}

impl ScavengerCopiedObjectVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ScavengerObjectVisitorBase::<Self, { ObjectAge::Young as i32 }>::destroy(
            this as *mut ScavengerObjectVisitorBase<Self, { ObjectAge::Young as i32 }>,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self { base: ScavengerObjectVisitorBase::<Self, { ObjectAge::Young as i32 }>::new(scavenger) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        this: *mut Self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with the scavenger, so it can take care of the weak keys
        // later. This allows to only iterate the tables' values, which are treated
        // as strong independently of whether the key is live.
        Scavenger::add_ephemeron_hash_table((*this).base.scavenger, table);
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let value_slot =
                <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                    table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i) as u32,
                );
            ObjectVisitor::visit_pointer(&raw mut (*this).base.base.base.base.base.base, table.base, value_slot);
            InternalIndex::inc(&raw mut begin);
        }
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut HeapObject::safe_size_from_map(
            table.arrow() as *const HeapObject,
            map,
        )) as usize
    }

    #[inline(always)]
    pub unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        if HeapLayout::in_young_generation_heap_object(heap_object) {
            Scavenger::scavenge_object::<CompressedHeapObjectSlot>((*this).base.scavenger, slot, heap_object);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitorVtable {
    pub destroy: unsafe fn(*mut ScavengerCopiedObjectVisitor),
    pub delete: unsafe fn(*mut ScavengerCopiedObjectVisitor),
    pub visit_pointers: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize),
}

pub static SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<ScavengerCopiedObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScavengerCopiedObjectVisitorVtable {
            destroy: ScavengerCopiedObjectVisitor::destroy,
            delete: |p0| unsafe {
                ScavengerCopiedObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_pointers(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_pointers_compressed_maybe_object_slot(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_instruction_stream_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_custom_weak_pointers(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_code_target(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_embedded_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::visit_external_pointer(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::trusted_pointer_mode(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::visit_map_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

pub trait HandleSlot: Sized {
    unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

impl HandleSlot for ScavengerCopiedObjectVisitor {
    #[inline(always)]
    unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        ScavengerCopiedObjectVisitor::handle_slot(this, host, slot, heap_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitor {
    pub base: ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
}

impl ScavengerPromotedObjectVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ScavengerObjectVisitorBase::<Self, { ObjectAge::Old as i32 }>::destroy(
            this as *mut ScavengerObjectVisitorBase<Self, { ObjectAge::Old as i32 }>,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self { base: ScavengerObjectVisitorBase::<Self, { ObjectAge::Old as i32 }>::new(scavenger) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        obj: TaggedHeapObject,
        entry: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ObjectVisitor::visit_pointer(&raw mut (*this).base.base.base.base.base.base, obj, value);
        if HeapLayout::in_young_generation(key.deref()) {
            // We cannot check the map here, as it might be a large object.
            Scavenger::remember_promoted_ephemeron(
                (*this).base.scavenger,
                unchecked_cast_heap_object::<Tagged<EphemeronHashTable>>(obj),
                entry,
            );
        } else {
            ObjectVisitor::visit_pointer(&raw mut (*this).base.base.base.base.base.base, obj, key);
        }
    }

    #[inline(always)]
    pub unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        mut target: TaggedHeapObject,
    ) {
        if Heap::in_from_page_heap_object(target) {
            let result = Scavenger::scavenge_object::<CompressedHeapObjectSlot>((*this).base.scavenger, slot, target);
            slot.deref().base.get_heap_object_with_result(&raw mut target);
            if matches!(result, SlotCallbackResult::KEEP_SLOT) {
                // Sweeper is stopped during scavenge, so we can directly
                // insert into its remembered set here.
                add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }, 0>(
                    (*this).base.base.base.base.heap,
                    host,
                    slot.base.address(),
                );
                return;
            }
        }
        if HeapLayout::in_writable_shared_space(target) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }, 3>(
                (*this).base.base.base.base.heap,
                host,
                slot.base.address(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitorVtable {
    pub destroy: unsafe fn(*mut ScavengerPromotedObjectVisitor),
    pub delete: unsafe fn(*mut ScavengerPromotedObjectVisitor),
    pub visit_pointers: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize),
}

pub static SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<ScavengerPromotedObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScavengerPromotedObjectVisitorVtable {
            destroy: ScavengerPromotedObjectVisitor::destroy,
            delete: |p0| unsafe {
                ScavengerPromotedObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_pointers(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_pointers_compressed_maybe_object_slot(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_instruction_stream_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_custom_weak_pointers(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ScavengerPromotedObjectVisitor::visit_ephemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_code_target(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_embedded_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::visit_external_pointer(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::trusted_pointer_mode(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::visit_map_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

pub trait VisitEphemeron: Sized {
    unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    );
}

impl VisitEphemeron for ScavengerPromotedObjectVisitor {
    #[inline(always)]
    unsafe fn visit_ephemeron(
        this: *mut Self,
        obj: TaggedHeapObject,
        entry: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ScavengerPromotedObjectVisitor::visit_ephemeron(this, obj, entry, key, value)
    }
}

impl HandleSlot for ScavengerPromotedObjectVisitor {
    #[inline(always)]
    unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        target: TaggedHeapObject,
    ) {
        ScavengerPromotedObjectVisitor::handle_slot(this, host, slot, target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask {
    pub base: JobTask,
    pub heap: *mut Heap,
    pub scavengers: *mut VectorScavenger,
    pub old_to_new_chunks: VectorParallelWorkItem,
    pub remaining_memory_chunks: AtomicUsize,
    pub generator: IndexGenerator,
    pub copied_list: *const Worklist<ScavengedObjectListEntry, 256>,
    pub promoted_list: *const Worklist<ScavengedObjectListEntry, 256>,
    pub trace_id: usize,
    pub estimate_concurrency: *mut AtomicUsize,
}

impl ScavengerJobTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SCAVENGER_JOB_TASK_VTABLE.0.0.slots as *const rt::Table;
        IndexGenerator::destroy(&raw mut (*this).generator);
        VectorParallelWorkItem::destroy(&raw mut (*this).old_to_new_chunks);
        JobTask::destroy(this as *mut JobTask);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTaskVtable {
    pub destroy: unsafe fn(*mut ScavengerJobTask),
    pub delete: unsafe fn(*mut ScavengerJobTask),
    pub run: unsafe fn(*mut ScavengerJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ScavengerJobTask, usize) -> usize,
}

pub static SCAVENGER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<ScavengerJobTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerJobTaskVtable {
        destroy: ScavengerJobTask::destroy,
        delete: |p0| unsafe {
            ScavengerJobTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ScavengerJobTask::run,
        get_max_concurrency: ScavengerJobTask::get_max_concurrency,
    },
},));

impl ScavengerJobTask {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        scavengers: *mut VectorScavenger,
        old_to_new_chunks: *mut VectorParallelWorkItem,
        copied_list: *const Worklist<ScavengedObjectListEntry, 256>,
        promoted_list: *const Worklist<ScavengedObjectListEntry, 256>,
        estimate_concurrency: *mut AtomicUsize,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const SCAVENGER_JOB_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).scavengers = scavengers;
        (*this).old_to_new_chunks = VectorParallelWorkItem::new_move(old_to_new_chunks);
        (*this).remaining_memory_chunks =
            AtomicUsize::from_d(VectorParallelWorkItem::size(&raw const (*this).old_to_new_chunks));
        IndexGenerator::construct(
            &raw mut (*this).generator,
            VectorParallelWorkItem::size(&raw const (*this).old_to_new_chunks),
        );
        (*this).copied_list = copied_list;
        (*this).promoted_list = promoted_list;
        (*this).trace_id = this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize;
        (*this).estimate_concurrency = estimate_concurrency;
    }

    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        AtomicBaseTrue::<usize>::fetch_add(
            (*this).estimate_concurrency as *mut AtomicBaseTrue<usize>,
            1,
            MEMORY_ORDER_RELAXED,
        );
        let scavenger = (*VectorScavenger::index(
            (*this).scavengers,
            ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as usize,
        ))
        .get();
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL,
                ThreadKind::Main,
            ));
            Self::process_items(this, delegate, scavenger);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
                ThreadKind::Background,
            ));
            Self::process_items(this, delegate, scavenger);
        }
    }

    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        // We need to account for local segments held by worker_count in addition to
        // GlobalPoolSize() of copied_list, pinned_list and promoted_list.
        let wanted_num_workers =
            AtomicBaseUsize::load(&raw const (*this).remaining_memory_chunks.base.base, MEMORY_ORDER_RELAXED).max(
                worker_count
                    .wrapping_add(Worklist::<ScavengedObjectListEntry, 256>::size((*this).copied_list))
                    .wrapping_add(Worklist::<ScavengedObjectListEntry, 256>::size((*this).promoted_list)),
            );
        if !Heap::should_use_background_threads((*this).heap) || Heap::should_optimize_for_battery((*this).heap) {
            return wanted_num_workers.min(1);
        }
        VectorScavenger::size((*this).scavengers).min(wanted_num_workers)
    }

    pub unsafe fn process_items(this: *mut Self, delegate: *mut JobDelegate, scavenger: *mut Scavenger) {
        let mut scavenging_time: f64 = 0.0;
        {
            let _scope = rt::scoped(TimedScope::new(&raw mut scavenging_time));
            Self::concurrent_scavenge_pages(this, scavenger);
            Scavenger::process(scavenger, delegate);
        }
        if (*V8_FLAGS.p()).trace_parallel_scavenge.to_bool() {
            print_isolate(
                Heap::isolate((*this).heap) as *mut rt::c_void,
                c"scavenge[%p]: time=%.2f copied=%zu promoted=%zu\n".as_ptr(),
                rt::va!(
                    this as *mut rt::c_void,
                    scavenging_time,
                    Scavenger::bytes_copied(scavenger),
                    Scavenger::bytes_promoted(scavenger)
                ),
            );
        }
    }

    pub unsafe fn concurrent_scavenge_pages(this: *mut Self, scavenger: *mut Scavenger) {
        while AtomicBaseUsize::load(&raw const (*this).remaining_memory_chunks.base.base, MEMORY_ORDER_RELAXED) > 0 {
            let mut index = IndexGenerator::get_next(&raw mut (*this).generator);
            if !index.to_bool() {
                return;
            }
            let mut i = *optional::<usize>::deref_mut(&raw mut index);
            while i < VectorParallelWorkItem::size(&raw const (*this).old_to_new_chunks) {
                let work_item = VectorParallelWorkItem::index(&raw mut (*this).old_to_new_chunks, i);
                if !ParallelWorkItem::try_acquire(&raw mut (*work_item).first) {
                    break;
                }
                Scavenger::scavenge_page(scavenger, (*work_item).second);
                if AtomicBaseTrue::<usize>::fetch_sub(
                    &raw mut (*this).remaining_memory_chunks.base,
                    1,
                    MEMORY_ORDER_RELAXED,
                ) <= 1
                {
                    return;
                }
                i += 1;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PinnedObjectEntry {
    pub address: usize,
    pub map_word: MapWord,
    pub size: StrongAlias<HeapObjectSizeTag, u32>,
    pub metadata: *mut MutablePage,
}

/// Quarantined pages must be swept before the next GC. If the next GC uses
/// conservative scanning and encounters a stale object left over from a
/// previous GC, this can result in memory corruptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeper {
    pub heap: *mut Heap,
    pub job_handle: UniquePtrJobHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeperJobTask {
    pub base: JobTask,
    pub heap: *mut Heap,
    pub trace_id: usize,
    pub should_zap: bool,
    pub pinned_objects: VectorPinnedObjectEntry,
    pub is_done: atomic<bool, AtomicBaseBool>,
    pub pinned_object_per_page: UnorderedMapUsizePairVector,
    pub next_page_iterator: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizePairVector>>,
}

impl QuarantinedPageSweeperJobTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE.0.0.slots as *const rt::Table;
        UnorderedMapUsizePairVector::destroy_2(&raw mut (*this).pinned_object_per_page);
        VectorPinnedObjectEntry::destroy(&raw mut (*this).pinned_objects);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        (if AtomicBaseBool::load(&raw const (*this).is_done.base, MEMORY_ORDER_RELAXED) { 0i32 } else { 1i32 }) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeperJobTaskVtable {
    pub destroy: unsafe fn(*mut QuarantinedPageSweeperJobTask),
    pub delete: unsafe fn(*mut QuarantinedPageSweeperJobTask),
    pub run: unsafe fn(*mut QuarantinedPageSweeperJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const QuarantinedPageSweeperJobTask, usize) -> usize,
}

impl QuarantinedPageSweeper {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap, job_handle: UniquePtrJobHandle::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_sweeping(this) {
            Self::finish_sweeping(this);
        }
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    #[inline]
    pub unsafe fn is_sweeping(this: *const Self) -> bool { !(*this).job_handle.get().is_null() }
}

pub static QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<QuarantinedPageSweeperJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: QuarantinedPageSweeperJobTaskVtable {
            destroy: QuarantinedPageSweeperJobTask::destroy,
            delete: |p0| unsafe {
                QuarantinedPageSweeperJobTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: QuarantinedPageSweeperJobTask::run,
            get_max_concurrency: QuarantinedPageSweeperJobTask::get_max_concurrency,
        },
    },));

impl Destroy<(), (), (), 0, 0, 0> for QuarantinedPageSweeper {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { QuarantinedPageSweeper::destroy(this) }
}

impl ScavengerCollector {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).quarantined_page_sweeper = make_unique::<QuarantinedPageSweeper>(QuarantinedPageSweeper::new(heap));
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrQuarantinedPageSweeper::destroy_2::<()>(&raw mut (*this).quarantined_page_sweeper);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ScavengerCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ScavengerCollector::destroy(this) }
}

/// Helper class for updating weak global handles. There's no additional scavenge
/// processing required here as this phase runs after actual scavenge.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitor {
    pub base: RootVisitor,
}

impl GlobalHandlesWeakRootsUpdatingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new() };
        this.base.vptr = &raw const GLOBAL_HANDLES_WEAK_ROOTS_UPDATING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::update_pointer(this, p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::update_pointer(this, p);
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn update_pointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.deref();
        // The object may be in the old generation as global handles over
        // approximates the list of young nodes. This checks also bails out for
        // Smis.
        if !HeapLayout::in_young_generation(object) {
            return;
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
        // TODO(chromium:1336158): Turn the following CHECKs into DCHECKs after
        // flushing out potential issues.
        check!(Heap::in_from_page_heap_object(heap_object), c"Heap::InFromPage(heap_object)");
        let first_word = HeapObject::map_word(heap_object.arrow(), RELAXED_LOAD);
        check!(first_word.is_forwarding_address(), c"first_word.IsForwardingAddress()");
        let dest = first_word.to_forwarding_address(heap_object);
        if heap_object.base.eq(dest.base) {
            return;
        }
        update_heap_object_reference_slot_full_heap_object_slot(
            FullHeapObjectSlot::from_slot_base::<FullObjectSlot>(p.base),
            dest,
        );
        // The destination object should be in the "to" space. However, it could
        // also be a large string if the original object was a shortcut candidate.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitorVtable {
    pub destroy: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor),
    pub delete: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor),
    pub visit_root_pointers: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers:
        unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, u32),
    pub collector: unsafe fn(*const GlobalHandlesWeakRootsUpdatingVisitor) -> i32,
}

pub static GLOBAL_HANDLES_WEAK_ROOTS_UPDATING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesWeakRootsUpdatingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesWeakRootsUpdatingVisitorVtable {
        destroy: GlobalHandlesWeakRootsUpdatingVisitor::destroy,
        delete: |p0| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::visit_root_pointers(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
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
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

/// Remove this crashkey after chromium:1010312 is fixed.
pub static G_DUMP_TYPE_CRASH_KEY_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub static G_ACTIVE_HEAP_DUMPS: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn get_dump_type_crash_key() -> *mut rt::c_void {
    if GET_DUMP_TYPE_CRASH_KEY_KEY_GUARD.begin() {
        *GET_DUMP_TYPE_CRASH_KEY_KEY.p() = V8::allocate_crash_key(c"dump-type".as_ptr(), CrashKeySize::Size32);
        GET_DUMP_TYPE_CRASH_KEY_KEY_GUARD.end();
    }
    *GET_DUMP_TYPE_CRASH_KEY_KEY.p()
}

pub static GET_DUMP_TYPE_CRASH_KEY_KEY: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static GET_DUMP_TYPE_CRASH_KEY_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ScopedFullHeapCrashKey {
    pub unsafe fn construct(this: *mut Self) {
        (*this).active = V8::has_crash_key_callbacks();
        if !(*this).active {
            return;
        }
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_DUMP_TYPE_CRASH_KEY_MUTEX.p())));
        let v = *G_ACTIVE_HEAP_DUMPS.p();
        *G_ACTIVE_HEAP_DUMPS.p() = v.wrapping_add(1);
        if v == 0 {
            V8::set_crash_key(
                get_dump_type_crash_key(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"heap".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        {
            if !(*this).active {
                return;
            }
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(
                G_DUMP_TYPE_CRASH_KEY_MUTEX.p(),
            )));
            *G_ACTIVE_HEAP_DUMPS.p() = (*G_ACTIVE_HEAP_DUMPS.p()).wrapping_sub(1);
            if *G_ACTIVE_HEAP_DUMPS.p() == 0 {
                V8::set_crash_key(
                    get_dump_type_crash_key(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                );
            }
        }
    }
}

/// A conservative stack scanning visitor implementation that:
/// 1) Filters out non-young objects, and
/// 2) Use the marking bitmap as a temporary object start bitmap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>,
    pub isolate: *mut Isolate,
}

impl YoungGenerationConservativeStackVisitor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, root_visitor: *mut RootVisitor) {
        *(this as *mut ConservativeStackVisitorBase<Self>) =
            ConservativeStackVisitorBase::<Self>::new(isolate, root_visitor);
        (*this).base.base.vptr =
            &raw const YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        let range = SemiSpaceNewSpace::from_space(Heap::semi_space_new_space(Isolate::heap((*this).isolate)));
        let mut begin = SemiSpace::begin(range);
        let end = SemiSpace::end(range);
        while begin.ne(end) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
            MarkingBitmap::clear_non_atomic(MutablePage::marking_bitmap(page as *mut MutablePage));
            PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
        }
        ConservativeStackVisitorBase::<Self>::destroy(this as *mut ConservativeStackVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn filter_page(chunk: *const MemoryChunk) -> bool { MemoryChunk::is_from_page(chunk) }

    #[inline]
    pub unsafe fn filter_large_object(object: TaggedHeapObject, map_word: MapWord) -> bool {
        !HeapLayout::is_self_forwarded_with_map_word(object, map_word)
    }

    #[inline]
    pub unsafe fn filter_normal_object(
        object: TaggedHeapObject,
        map_word: MapWord,
        bitmap: *mut MarkingBitmap,
    ) -> bool {
        if map_word.is_forwarding_address() {
            return false;
        }
        MarkBit::set(&mut MarkingBitmap::mark_bit_from_address(bitmap, HeapObject::address(object.arrow())));
        true
    }

    #[inline]
    pub unsafe fn handle_object_found(object: TaggedHeapObject, object_size: usize, bitmap: *mut MarkingBitmap) {
        let object_address = HeapObject::address(object.arrow());
        if object_address.wrapping_add(object_size)
            < BasePage::area_end(NormalPage::from_heap_object(object) as *const BasePage)
        {
            MarkBit::set(&mut MarkingBitmap::mark_bit_from_address(bitmap, object_address.wrapping_add(object_size)));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationConservativeStackVisitorVtable {
    pub destroy: unsafe fn(*mut YoungGenerationConservativeStackVisitor),
    pub delete: unsafe fn(*mut YoungGenerationConservativeStackVisitor),
    pub visit_pointer: unsafe fn(*mut YoungGenerationConservativeStackVisitor, *const rt::c_void),
}

impl rt::Destroy for YoungGenerationConservativeStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationConservativeStackVisitor) {
        YoungGenerationConservativeStackVisitor::destroy(this)
    }
}

pub static YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationConservativeStackVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationConservativeStackVisitorVtable {
        destroy: YoungGenerationConservativeStackVisitor::destroy,
        delete: |p0| unsafe {
            YoungGenerationConservativeStackVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: |p0, p1| unsafe {
            ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::visit_pointer(
                p0 as *mut ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>,
                p1,
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase<ConcreteVisitor> {
    pub base: RootVisitor,
    pub heap: *const Heap,
    pub scavenger: *mut Scavenger,
    pub pinned_objects: *mut VectorPinnedObjectEntry,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

impl ObjectPinningVisitorBase<ConservativeObjectPinningVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(
        heap: *const Heap,
        scavenger: *mut Scavenger,
        pinned_objects: *mut VectorPinnedObjectEntry,
    ) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), heap, scavenger, pinned_objects, _of: std::marker::PhantomData };
        this.base.vptr = &raw const OBJECT_PINNING_VISITOR_BASE_CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }
}

impl ObjectPinningVisitorBase<PreciseObjectPinningVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(
        heap: *const Heap,
        scavenger: *mut Scavenger,
        pinned_objects: *mut VectorPinnedObjectEntry,
    ) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), heap, scavenger, pinned_objects, _of: std::marker::PhantomData };
        this.base.vptr =
            &raw const OBJECT_PINNING_VISITOR_BASE_PRECISE_OBJECT_PINNING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl<ConcreteVisitor: Copy> ObjectPinningVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot)
    where
        ConcreteVisitor: HandlePointer,
    {
        <ConcreteVisitor as HandlePointer>::handle_pointer(this as *mut ConcreteVisitor, p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) where
        ConcreteVisitor: HandlePointer,
    {
        let mut p = start;
        while p.base.lt(end.base) {
            <ConcreteVisitor as HandlePointer>::handle_pointer(this as *mut ConcreteVisitor, p);
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn handle_heap_object(this: *mut Self, object: TaggedHeapObject) {
        if Scavenger::promote_if_large_object((*this).scavenger, object) {
            // Large objects are not moved and thus don't require pinning. Instead,
            // we scavenge large pages eagerly to keep them from being reclaimed (if
            // the page is only reachable from stack).
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        let metadata = sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate(chunk, Heap::isolate((*this).heap)),
        );
        let object_address = object.address();
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        let object_size = HeapObject::safe_size_from_map(object.arrow(), map_word.to_map());
        VectorPinnedObjectEntry::push_back_move_move_2(
            (*this).pinned_objects,
            &mut PinnedObjectEntry { address: object_address, map_word, size: object_size, metadata },
        );
        if !BasePage::is_quarantined(metadata as *const BasePage) {
            BasePage::set_is_quarantined(metadata as *mut BasePage, true);
            if (*V8_FLAGS.p()).scavenger_promote_quarantined_pages.to_bool()
                && (Scavenger::promote_all_young_objects((*this).scavenger)
                    || SemiSpaceNewSpace::should_page_be_promoted(Heap::semi_space_new_space((*this).heap), chunk))
            {
                BasePage::set_will_be_promoted(metadata as *mut BasePage, true);
            }
        }
        Scavenger::pin_and_push_object((*this).scavenger, metadata, object, map_word);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase_2<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>),
    pub visit_root_pointers: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, i32, *const i8, usize),
    pub visit_compressed_root_pointers:
        unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, usize, usize),
    pub synchronize: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, u32),
    pub collector: unsafe fn(*const ObjectPinningVisitorBase<ConcreteVisitor>) -> i32,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static OBJECT_PINNING_VISITOR_BASE_CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBase_2<ConservativeObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPinningVisitorBase_2::<ConservativeObjectPinningVisitor> {
        destroy: ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::destroy,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::visit_root_pointers(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::visit_root_pointer(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
            )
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
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        _of: std::marker::PhantomData,
    },
},));

pub static OBJECT_PINNING_VISITOR_BASE_PRECISE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBase_2<PreciseObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPinningVisitorBase_2::<PreciseObjectPinningVisitor> {
        destroy: ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::destroy,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::visit_root_pointers(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::visit_root_pointer(
                p0,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
            )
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
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
}

impl ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectPinningVisitorBase::<Self>::destroy(this as *mut ObjectPinningVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(
        heap: *const Heap,
        scavenger: *mut Scavenger,
        pinned_objects: *mut VectorPinnedObjectEntry,
    ) -> Self {
        let mut this = Self { base: ObjectPinningVisitorBase::<Self>::new(heap, scavenger, pinned_objects) };
        this.base.base.vptr = &raw const CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        ObjectPinningVisitorBase::<Self>::handle_heap_object(
            this as *mut ObjectPinningVisitorBase<Self>,
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(p.deref()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitorVtable {
    pub destroy: unsafe fn(*mut ConservativeObjectPinningVisitor),
    pub delete: unsafe fn(*mut ConservativeObjectPinningVisitor),
    pub visit_root_pointers: unsafe fn(*mut ConservativeObjectPinningVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ConservativeObjectPinningVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ConservativeObjectPinningVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ConservativeObjectPinningVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut ConservativeObjectPinningVisitor, u32),
    pub collector: unsafe fn(*const ConservativeObjectPinningVisitor) -> i32,
}

pub static CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<
    (rt::VTable<ConservativeObjectPinningVisitorVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeObjectPinningVisitorVtable {
        destroy: ConservativeObjectPinningVisitor::destroy,
        delete: |p0| unsafe {
            ConservativeObjectPinningVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::visit_root_pointers(
                p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::visit_root_pointer(
                p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
                Root::root(p1),
                p2,
                rt::same_bytes(p3),
            )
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
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

pub trait HandlePointer: Sized {
    unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot);
}

impl HandlePointer for ConservativeObjectPinningVisitor {
    #[inline(always)]
    unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        ConservativeObjectPinningVisitor::handle_pointer(this, p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
}

impl PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectPinningVisitorBase::<Self>::destroy(this as *mut ObjectPinningVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(
        heap: *const Heap,
        scavenger: *mut Scavenger,
        pinned_objects: *mut VectorPinnedObjectEntry,
    ) -> Self {
        let mut this = Self { base: ObjectPinningVisitorBase::<Self>::new(heap, scavenger, pinned_objects) };
        this.base.base.vptr = &raw const PRECISE_OBJECT_PINNING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.deref();
        if !object.base.is_heap_object() {
            return;
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
        if !MemoryChunk::is_from_page(MemoryChunk::from_heap_object_heap_object(heap_object)) {
            return;
        }
        if HeapLayout::is_self_forwarded(heap_object) {
            return;
        }
        ObjectPinningVisitorBase::<Self>::handle_heap_object(this as *mut ObjectPinningVisitorBase<Self>, heap_object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitorVtable {
    pub destroy: unsafe fn(*mut PreciseObjectPinningVisitor),
    pub delete: unsafe fn(*mut PreciseObjectPinningVisitor),
    pub visit_root_pointers: unsafe fn(*mut PreciseObjectPinningVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut PreciseObjectPinningVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut PreciseObjectPinningVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut PreciseObjectPinningVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut PreciseObjectPinningVisitor, u32),
    pub collector: unsafe fn(*const PreciseObjectPinningVisitor) -> i32,
}

pub static PRECISE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<(rt::VTable<PreciseObjectPinningVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PreciseObjectPinningVisitorVtable {
            destroy: PreciseObjectPinningVisitor::destroy,
            delete: |p0| unsafe {
                PreciseObjectPinningVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::visit_root_pointers(
                    p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::visit_root_pointer(
                    p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                )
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
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl HandlePointer for PreciseObjectPinningVisitor {
    #[inline(always)]
    unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        PreciseObjectPinningVisitor::handle_pointer(this, p)
    }
}

/// A visitor for treating precise references conservatively (by passing them to
/// the conservative stack visitor). This visitor is used for streesing object
/// pinning in Scavenger.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitor {
    pub base: RootVisitor,
    pub stack_visitor: *mut YoungGenerationConservativeStackVisitor,
    pub rng: *mut RandomNumberGenerator,
    pub stressing_threshold: f64,
}

impl TreatConservativelyVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(v: *mut YoungGenerationConservativeStackVisitor, heap: *mut Heap) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            stack_visitor: v,
            rng: Isolate::fuzzer_rng(Heap::isolate(heap)),
            stressing_threshold: 0.0,
        };
        this.base.vptr = &raw const TREAT_CONSERVATIVELY_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this.stressing_threshold = if (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning_random.to_bool() {
            RandomNumberGenerator::next_double(this.rng)
        } else {
            0.0
        };
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::handle_pointer(this, p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            Self::handle_pointer(this, p);
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        if RandomNumberGenerator::next_double((*this).rng) < (*this).stressing_threshold {
            return;
        }
        let object = p.deref();
        ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::visit_pointer(
            (*this).stack_visitor as *mut ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>,
            object.base.ptr() as *mut rt::c_void,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitorVtable {
    pub destroy: unsafe fn(*mut TreatConservativelyVisitor),
    pub delete: unsafe fn(*mut TreatConservativelyVisitor),
    pub visit_root_pointers: unsafe fn(*mut TreatConservativelyVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut TreatConservativelyVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut TreatConservativelyVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut TreatConservativelyVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut TreatConservativelyVisitor, u32),
    pub collector: unsafe fn(*const TreatConservativelyVisitor) -> i32,
}

pub static TREAT_CONSERVATIVELY_VISITOR_VTABLE: rt::Const<(rt::VTable<TreatConservativelyVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TreatConservativelyVisitorVtable {
            destroy: TreatConservativelyVisitor::destroy,
            delete: |p0| unsafe {
                TreatConservativelyVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                TreatConservativelyVisitor::visit_root_pointers(
                    p0,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                TreatConservativelyVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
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
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

pub unsafe fn pin_objects_conservative(
    heap: *mut Heap,
    scavenger: *mut Scavenger,
    pinned_objects: *mut VectorPinnedObjectEntry,
    stack_scan_mode: StackScanMode,
) {
    let isolate = Heap::isolate(heap);
    let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
        Heap::tracer(heap),
        ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE,
        ThreadKind::Main,
    ));
    let mut conservative_pinning_visitor = ConservativeObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    // Scavenger reuses the page's marking bitmap as a temporary object
    // start bitmap. Stack scanning will incrementally build the map as it
    // searches through pages.
    rt::object!(
        stack_visitor = YoungGenerationConservativeStackVisitor::construct(
            isolate,
            &raw mut conservative_pinning_visitor.base.base
        )
    );
    // Marker was already set by Heap::collect_garbage.
    Heap::iterate_conservative_stack_roots_stack_visitor(heap, stack_visitor as *mut StackVisitor, stack_scan_mode);
    if (*V8_FLAGS.p()).stress_scavenger_conservative_object_pinning.to_bool() {
        let mut handles_visitor = TreatConservativelyVisitor::new(stack_visitor, heap);
        Heap::iterate_roots_for_precise_pinning(heap, &raw mut handles_visitor as *mut RootVisitor);
    }
}

pub unsafe fn pin_objects_precise(
    heap: *mut Heap,
    scavenger: *mut Scavenger,
    pinned_objects: *mut VectorPinnedObjectEntry,
) {
    let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
        Heap::tracer(heap),
        ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE,
        ThreadKind::Main,
    ));
    let mut precise_pinning_visitor = PreciseObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    rt::local!(
        left_trim_visitor =
            ClearStaleLeftTrimmedPointerVisitor::construct(heap, &raw mut precise_pinning_visitor.base.base)
    );
    Heap::iterate_roots_for_precise_pinning(heap, left_trim_visitor as *mut RootVisitor);
}

pub unsafe fn restore_pinned_objects(
    new_space: *mut SemiSpaceNewSpace,
    pinned_objects: *const VectorPinnedObjectEntry,
) {
    // Restore the maps of quarantined objects. We use the iteration over
    // quarantined objects to split them based on pages. This will be used below
    // for sweeping the quarantined pages (since there are no markbits).
    let mut quarantined_objects_size: usize = 0;
    let mut begin = VectorPinnedObjectEntry::begin_const(pinned_objects);
    let end = VectorPinnedObjectEntry::end_const(pinned_objects);
    while !eq_wrap_iter_wrap_iter::<PinnedObjectEntry>(begin, end) {
        let parts = begin.deref();
        let object = HeapObject::from_address((*parts).address);
        HeapObject::set_map_word(object.arrow(), (*parts).map_word.to_map(), RELAXED_STORE);
        if !BasePage::will_be_promoted((*parts).metadata as *const BasePage) {
            quarantined_objects_size = quarantined_objects_size
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const (*parts).size) as usize);
        }
        __wrap_iter::<*const PinnedObjectEntry>::inc(&raw mut begin);
    }
    SemiSpaceNewSpace::set_quarantined_size(new_space, quarantined_objects_size);
}

pub unsafe fn quarantine_pinned_pages(new_space: *mut SemiSpaceNewSpace) {
    let mut next_page = SemiSpace::first_page(SemiSpaceNewSpace::from_space(new_space));
    while !next_page.is_null() {
        let current_page = next_page;
        next_page = NormalPage::next_page(current_page);
        if !BasePage::is_quarantined(current_page as *const BasePage) {
            continue;
        }
        if BasePage::will_be_promoted(current_page as *const BasePage) {
            // free list categories will be relinked by the quarantined page sweeper
            // after sweeping is done.
            NewSpace::promote_page_to_old_space(new_space as *mut NewSpace, current_page, FreeMode::DoNotLinkCategory);
        } else {
            SemiSpaceNewSpace::move_quarantined_page(new_space, current_page);
        }
    }
}

impl QuarantinedPageSweeperJobTask {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, pinned_objects: *const VectorPinnedObjectEntry) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).trace_id = this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize;
        (*this).should_zap = should_zap_garbage();
        VectorPinnedObjectEntry::construct_copy(&raw mut (*this).pinned_objects, pinned_objects);
        (*this).is_done = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).pinned_object_per_page = UnorderedMapUsizePairVector::new();
        (*this).next_page_iterator = __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizePairVector>>::new();
    }

    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        let is_main_thread = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate)
            && Heap::is_main_thread((*this).heap);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        if UnorderedMapUsizePairVector::empty(&raw const (*this).pinned_object_per_page) {
            // Populate the per page map.
            for entry in rt::each(
                VectorPinnedObjectEntry::begin(&raw mut (*this).pinned_objects).__i,
                VectorPinnedObjectEntry::end(&raw mut (*this).pinned_objects).__i,
            ) {
                let chunk = MemoryChunk::from_address((*entry).address);
                let objects_for_page =
                    UnorderedMapUsizePairVector::index(&raw mut (*this).pinned_object_per_page, &raw const chunk);
                VectorUsizePairAllocatorUsize::emplace_back::<usize, u32, *const usize, *const u32>(
                    objects_for_page,
                    (*entry).address,
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const (*entry).size),
                );
            }
            // Initialize the iterator.
            (*this).next_page_iterator = UnorderedMapUsizePairVector::begin(&raw mut (*this).pinned_object_per_page);
        }
        // Sweep all quarantined pages.
        while !eq::<*mut MemoryChunk, VectorUsizePairAllocatorUsize>(
            (*this).next_page_iterator,
            UnorderedMapUsizePairVector::end(&raw mut (*this).pinned_object_per_page),
        ) {
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return;
            }
            let chunk = (*(*this).next_page_iterator.arrow()).first;
            let page = MemoryChunk::metadata_with_isolate(chunk, Heap::isolate((*this).heap)) as *mut NormalPage;
            if matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_SPACE) {
                {
                    rt::temp!(t, function_86);
                    function_86::construct(t.p(), Some(Self::create_filler_free_space_handler));
                    Self::sweep_page(
                        this,
                        t.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator.arrow()).second,
                    );
                }
            } else {
                let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(page as *mut MutablePage)));
                // If for some reason the page is swept twice, this DCHECK will fail.
                let filler_size_on_page: usize = {
                    rt::temp!(t, function_86);
                    function_86::construct(t.p(), Some(Self::add_to_free_list_free_space_handler));
                    Self::sweep_page(this, t.live(), chunk, page, &raw mut (*(*this).next_page_iterator.arrow()).second)
                };
                let old_space = MutablePage::owner(page as *const MutablePage) as *mut OldSpace;
                OldSpace::relink_quarantined_page_free_list(old_space, page, filler_size_on_page);
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizePairVector>>::post_inc(
                &raw mut (*this).next_page_iterator,
                0,
            );
        }
        AtomicBaseBool::store(&raw mut (*this).is_done.base, true, MEMORY_ORDER_RELAXED);
        UnorderedMapUsizePairVector::clear_memory_chunk(&raw mut (*this).pinned_object_per_page);
        VectorPinnedObjectEntry::clear(&raw mut (*this).pinned_objects);
    }

    pub unsafe fn create_filler_free_space_handler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            zap_block(address, size, zap_value());
        }
        Heap::create_filler_object_at(
            heap,
            address,
            size as i32,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            optional::<AllocationType>::new_allocation_type(),
        );
    }

    pub unsafe fn add_to_free_list_free_space_handler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            zap_block(address, size, zap_value());
        }
        let old_space = Heap::old_space(heap);
        PagedSpaceBase::free_during_sweep(old_space as *mut PagedSpaceBase, address, size);
    }

    pub unsafe fn sweep_page(
        this: *mut Self,
        free_space_handler: *mut function_86,
        chunk: *mut MemoryChunk,
        page: *mut NormalPage,
        pinned_objects_on_page: *mut VectorUsizePairAllocatorUsize,
    ) -> usize {
        let mut start = BasePage::area_start(page as *const BasePage);
        sort::<WrapIterUsizePairPtr_4, *mut pair<usize, usize>, __unwrap_iter_impl<WrapIterUsizePairPtr_4>>(
            VectorUsizePairAllocatorUsize::begin(pinned_objects_on_page),
            VectorUsizePairAllocatorUsize::end(pinned_objects_on_page),
        );
        let mut filler_size_on_page: usize = 0;
        let mut begin = VectorUsizePairAllocatorUsize::begin(pinned_objects_on_page);
        let end = VectorUsizePairAllocatorUsize::end(pinned_objects_on_page);
        while !eq_wrap_iter::<pair<usize, usize>>(begin, end) {
            let parts = begin.deref() as *const pair<usize, usize>;
            let object_adress = &raw const (*parts).first;
            let object_size = &raw const (*parts).second;
            if start != *object_adress {
                let filler_size = (*object_adress).wrapping_sub(start);
                function_86::call(free_space_handler, (*this).heap, start, filler_size, (*this).should_zap);
                filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
            }
            start = (*object_adress).wrapping_add(*object_size);
            WrapIterUsizePairPtr_4::inc_2(&raw mut begin);
        }
        let end = BasePage::area_end(page as *const BasePage);
        if start != end {
            let filler_size = end.wrapping_sub(start);
            function_86::call(free_space_handler, (*this).heap, start, filler_size, (*this).should_zap);
            filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
        }
        filler_size_on_page
    }
}

impl QuarantinedPageSweeper {
    pub unsafe fn start_sweeping(this: *mut Self, pinned_objects: *const VectorPinnedObjectEntry) {
        rt::scoped!(UniquePtrJobTask_3, job = make_unique_job_task((*this).heap, pinned_objects));
        UniquePtrJobHandle::assign_move::<(), ()>(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                UniquePtrJobTask::from_unique_ptr::<UniquePtrJobTask_3, QuarantinedPageSweeperJobTask>(&raw mut job),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_491_VALUE.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn finish_sweeping(this: *mut Self) {
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        UniquePtrJobHandle::reset_job_handle(&raw mut (*this).job_handle, std::ptr::null_mut::<JobHandle>());
    }
}

/// Helper class for turning the scavenger into an object visitor that is also
/// filtering out non-HeapObjects and objects which do not reside in new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitor {
    pub base: RootVisitor,
    pub scavenger: *mut Scavenger,
}

impl RootScavengeVisitor {
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { GarbageCollector::SCAVENGER }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitorVtable {
    pub destroy: unsafe fn(*mut RootScavengeVisitor),
    pub delete: unsafe fn(*mut RootScavengeVisitor),
    pub visit_root_pointers: unsafe fn(*mut RootScavengeVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RootScavengeVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RootScavengeVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RootScavengeVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut RootScavengeVisitor, u32),
    pub collector: unsafe fn(*const RootScavengeVisitor) -> i32,
}

impl rt::Destroy for RootScavengeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RootScavengeVisitor) { RootScavengeVisitor::destroy(this) }
}

pub static ROOT_SCAVENGE_VISITOR_VTABLE: rt::Const<(rt::VTable<RootScavengeVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootScavengeVisitorVtable {
            destroy: RootScavengeVisitor::destroy,
            delete: |p0| unsafe {
                RootScavengeVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootScavengeVisitor::visit_root_pointers(p0, Root::root(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootScavengeVisitor::visit_root_pointer(p0, Root::root(p1), p2, rt::same_bytes(p3))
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
            collector: |p0| unsafe { RootScavengeVisitor::collector(p0) as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerEphemeronProcessor {
    pub _empty: u8,
}

impl ScavengerEphemeronProcessor {
    #[inline]
    pub unsafe fn process(heap: *mut Heap, ephemeron_table_list: *mut WorklistEphemeronHashTable128) {
        Self::clear_young_ephemerons(ephemeron_table_list);
        Self::clear_old_ephemerons(heap);
    }

    /// Clear ephemeron entries from EphemeronHashTables in new-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn clear_young_ephemerons(ephemeron_table_list: *mut WorklistEphemeronHashTable128) {
        WorklistEphemeronHashTable128::iterate(ephemeron_table_list, ClearYoungEphemeronsClosure { _empty: 0 });
        WorklistEphemeronHashTable128::clear(ephemeron_table_list);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearYoungEphemeronsClosure {
    pub _empty: u8,
}

impl ClearYoungEphemeronsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, table: Tagged<EphemeronHashTable>) {
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                            { ENTRY_SIZE },
                            { ELEMENTS_START_INDEX },
                        >(i) as u32,
                    )
                    .base,
                );
                let key = key_slot.to_heap_object();
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::in_from_page_heap_object(key) {
                    break 'next;
                }
                // Checking whether an object is a hole without static roots requires a
                // valid MapWord which is not guaranteed here in case we are looking at
                // a forward pointer.
                let map_word = HeapObject::map_word(key.arrow(), RELAXED_LOAD);
                if !map_word.is_forwarding_address() {
                    // If the key is not forwarded, then it's dead.
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::remove_entry(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                } else {
                    // Otherwise, we need to update the key slot to the forwarded address.
                    key_slot.store_heap_object(map_word.to_forwarding_address(key));
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
    }
}

impl ScavengerEphemeronProcessor {
    /// Clear ephemeron entries from EphemeronHashTables in old-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn clear_old_ephemerons(heap: *mut Heap) {
        let table_map = EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set(heap));
        let mut it = UnorderedMapI32FlatHashSet::begin(table_map);
        while !eq::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>(it, UnorderedMapI32FlatHashSet::end(table_map))
        {
            let table = (*it.arrow()).first;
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
                // If the key is not young, we don't need it in the remembered set.
                if !HeapLayout::in_young_generation_heap_object(key) {
                    raw_hash_set::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
                        RawHashSetIteratorI32FlatHashSetPolicy::post_inc(&raw mut iti, 0),
                    );
                }
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::in_from_page_heap_object(key) {
                    continue;
                }
                // Checking whether an object is a hole without static roots requires a
                // valid MapWord which is not guaranteed here in case we are looking at
                // a forward pointer.
                let map_word = HeapObject::map_word(key.arrow(), RELAXED_LOAD);
                if !map_word.is_forwarding_address() {
                    // If the key is not forwarded, then it's dead.
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::remove_entry(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        InternalIndex::new(*RawHashSetIteratorI32FlatHashSetPolicy::deref(&raw const iti) as usize),
                    );
                    raw_hash_set::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
                        RawHashSetIteratorI32FlatHashSetPolicy::post_inc(&raw mut iti, 0),
                    );
                } else {
                    // Otherwise, we need to update the key slot to the forwarded address.
                    let forwarded = map_word.to_forwarding_address(key);
                    key_slot.store_heap_object(forwarded);
                    if !HeapLayout::in_young_generation_heap_object(forwarded) {
                        // If the key was promoted out of new space, we don't need to keep
                        // it in the remembered set.
                        raw_hash_set::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                            indices as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
                            RawHashSetIteratorI32FlatHashSetPolicy::post_inc(&raw mut iti, 0),
                        );
                    } else {
                        RawHashSetIteratorI32FlatHashSetPolicy::inc(&raw mut iti);
                    }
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

pub unsafe fn sweep_array_buffer_extensions(heap: *mut Heap) {
    ArrayBufferSweeper::request_sweep(
        Heap::array_buffer_sweeper(heap),
        ArrayBufferSweeperSweepingType::Young,
        if {
            let object = Heap::new_space(heap) as *const Space;
            ((**(object as *const *const SpaceVtable)).size_of_objects)(object)
        } == 0
        {
            TreatAllYoungAsPromoted::Yes
        } else {
            TreatAllYoungAsPromoted::No
        },
    );
}

/// Returns true if all surviving young objects should be promoted in this
/// scavenge. If most of the young generation survived the previous scavenge,
/// objects surviving this scavenge are likely to survive the next one too.
/// Promoting them right away avoids copying them first within the young
/// generation and later again into the old generation.
pub unsafe fn should_promote_all_young_objects(heap: *mut Heap) -> bool {
    if !(*V8_FLAGS.p()).scavenger_high_survival_promotion.to_bool() {
        return false;
    }
    if (*V8_FLAGS.p()).scavenger_chaos_mode.to_bool() {
        return false;
    }
    if !Heap::has_high_young_generation_survival_rate(heap) {
        return false;
    }
    if Heap::should_reduce_memory(heap) || Heap::should_optimize_for_memory_usage(heap) {
        return false;
    }
    Heap::can_promote_young_and_expand_old_generation(heap, 0)
}

pub unsafe fn number_of_scavenge_tasks(heap: *mut Heap) -> i32 {
    // The maximum number of scavenger tasks including the main thread. The actual
    // number of tasks is determined at runtime.
    if !(*V8_FLAGS.p()).parallel_scavenge.to_bool() {
        return 1;
    }
    let num_scavenge_tasks =
        SemiSpaceNewSpace::total_capacity(SemiSpaceNewSpace::from(Heap::new_space(heap))) as i32 / MB + 1;
    if NUM_CORES_GUARD.begin() {
        let object = V8::get_current_platform();
        *NUM_CORES.p() =
            ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    let mut tasks = num_scavenge_tasks.min(MAX_SCAVENGER_TASKS).min(*NUM_CORES.p()).max(1);
    if !Heap::can_promote_young_and_expand_old_generation(heap, tasks.wrapping_mul(NormalPage::PAGE_SIZE) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

/// The maximum number of scavenger tasks including the main thread. The actual
/// number of tasks is determined at runtime.
pub const MAX_SCAVENGER_TASKS: i32 = 8;

pub static NUM_CORES: rt::Global<i32> = rt::Global::zeroed();

pub static NUM_CORES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Returns the size of all surviving new large objects.
pub unsafe fn handle_surviving_new_large_objects(
    heap: *mut Heap,
    surviving_new_large_objects: *const VectorHeapObjectTaggedUnorderedMapAllocator,
) -> usize {
    let mut surviving_size: usize = 0;
    for surviving_object_map in rt::each(
        VectorHeapObjectTaggedUnorderedMapAllocator::begin_const(surviving_new_large_objects).__i,
        VectorHeapObjectTaggedUnorderedMapAllocator::end_const(surviving_new_large_objects).__i,
    ) {
        let mut begin = UnorderedMapMap::begin_const(surviving_object_map);
        let end = UnorderedMapMap::end_const(surviving_object_map);
        while !eq_hash_const_iterator::<TaggedHeapObject, Tagged<Map>>(begin, end) {
            let update_info = begin.deref();
            let object = (*update_info).first;
            let map = (*update_info).second;
            // Order is important here. We have to re-install the map to have access
            // to meta-data like size during page promotion.
            HeapObject::set_map_word(object.arrow(), map, RELAXED_STORE);
            surviving_size = surviving_size.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                &mut HeapObject::safe_size_from_map(object.arrow(), map),
            ) as usize);
            let page = LargePage::from_heap_object(Heap::isolate(heap), object);
            sbxcheck!(BasePage::is_large(page as *const BasePage), c"page->is_large()");
            let _cmp = cmp_eq_impl_allocation_space(
                BasePage::owner_identity(page as *const BasePage),
                AllocationSpace::NEW_LO_SPACE,
            );
            rt::check!(_cmp, v8_fatal, c"page->owner_identity() == NEW_LO_SPACE");
            OldLargeObjectSpace::promote_new_large_object(Heap::lo_space(heap), page);
            __hash_map_const_iterator::<HashConstIteratorHeapObjectTaggedHashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
    }
    LargeObjectSpace::set_objects_size(Heap::new_lo_space(heap) as *mut LargeObjectSpace, 0);
    surviving_size
}

impl ScavengerCollector {
    /// Performs synchronous parallel garbage collection based on semi-space
    /// copying algorithm.
    pub unsafe fn collect_garbage(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        rt::object!(collect_full_heap_dump_if_crash = ScopedFullHeapCrashKey::construct());
        let new_space = SemiSpaceNewSpace::from(Heap::new_space((*this).heap));
        SemiSpaceNewSpace::garbage_collection_prologue(new_space);
        SemiSpaceNewSpace::swap_semi_spaces(new_space);
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        NewLargeObjectSpace::flip(Heap::new_lo_space((*this).heap));
        rt::object!(empty_chunks = Worklist::<*mut MutablePage, 64>::construct());
        rt::object!(copied_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(promoted_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(ephemeron_table_list = WorklistEphemeronHashTable128::construct());
        rt::object!(js_weak_refs_list = WorklistJSWeakRef::construct());
        rt::object!(weak_cells_list = WorklistWeakCell::construct());
        rt::scoped!(VectorPinnedObjectEntry, pinned_objects = VectorPinnedObjectEntry::new());
        let stack_scan_mode = Heap::conservative_stack_scanning_mode_for_minor_gc((*this).heap);
        let is_using_conservative_stack_scanning =
            !matches!(stack_scan_mode, StackScanMode::None) && Heap::is_gc_with_stack((*this).heap);
        let is_using_precise_pinning = Heap::should_use_precise_pinning_for_minor_gc((*this).heap);
        let should_handle_weak_objects_weakly = (*V8_FLAGS.p()).handle_weak_ref_weakly_in_minor_gc.to_bool()
            && !is_using_conservative_stack_scanning
            && !is_using_precise_pinning;
        let num_scavenge_tasks = number_of_scavenge_tasks((*this).heap);
        let is_logging = Isolate::log_object_relocation(isolate);
        let promote_all_young_objects = should_promote_all_young_objects((*this).heap);
        // Create a separate scavenger for the main thread to use during root
        // iteration. This runs in parallel with background threads, so it needs
        // its own scavenger to avoid conflicts.
        rt::object!(
            main_thread_scavenger = Scavenger::construct(
                (*this).heap,
                is_logging,
                empty_chunks,
                copied_list,
                promoted_list,
                ephemeron_table_list,
                js_weak_refs_list,
                weak_cells_list,
                should_handle_weak_objects_weakly,
                promote_all_young_objects
            )
        );
        // Create scavengers for the parallel job (background threads + joining
        // thread).
        rt::scoped!(VectorScavenger, scavengers = VectorScavenger::new());
        VectorScavenger::reserve(&raw mut scavengers, num_scavenge_tasks as usize);
        for _ in 0..num_scavenge_tasks {
            VectorScavenger::emplace_back_13::<*mut UniquePtrScavenger>(
                &raw mut scavengers,
                &mut rt::scoped(make_unique_scavenger(
                    (*this).heap,
                    is_logging,
                    empty_chunks,
                    copied_list,
                    promoted_list,
                    ephemeron_table_list,
                    js_weak_refs_list,
                    weak_cells_list,
                    should_handle_weak_objects_weakly,
                    promote_all_young_objects,
                ))
                .0,
            );
        }
        {
            // Identify weak unmodified handles. Requires an unmodified graph.
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
                ThreadKind::Main,
            ));
            TracedHandles::compute_weakness_for_young_objects(Isolate::traced_handles(isolate));
        }
        rt::scoped!(VectorParallelWorkItem, old_to_new_chunks = VectorParallelWorkItem::new());
        {
            // We must collect old-to-new pages before starting Scavenge because
            // pages could be removed from the old generation for allocation which
            // hides them from the iteration.
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                ThreadKind::Main,
            ));
            OldGenerationMemoryChunkIterator::for_all::<ScavengerCollectorCollectGarbageClosure_2>(
                (*this).heap,
                ScavengerCollectorCollectGarbageClosure_2 { old_to_new_chunks: &raw mut old_to_new_chunks },
            );
        }
        // Pinning objects must be the first step and must happen before
        // scavenging any objects. If we scavenge some object X
        // and move it before all stack-reachable objects are pinned, and we
        // later find that we need to pin X, it will be too late to undo the
        // moving.

        if is_using_conservative_stack_scanning {
            pin_objects_conservative((*this).heap, main_thread_scavenger, &raw mut pinned_objects, stack_scan_mode);
        }
        if is_using_precise_pinning {
            pin_objects_precise((*this).heap, main_thread_scavenger, &raw mut pinned_objects);
        }
        {
            // Start the parallel scavenger job before iterating roots. This allows
            // background threads to start processing old_to_new pages while the main
            // thread iterates roots in parallel.
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                ThreadKind::Main,
            ));
            let mut estimate_concurrency = AtomicUsize::from_d(0);
            rt::scoped!(
                UniquePtrScavengerJobTask,
                job = make_unique_scavenger_job_task(
                    (*this).heap,
                    &raw mut scavengers,
                    &raw mut old_to_new_chunks,
                    copied_list,
                    promoted_list,
                    &raw mut estimate_concurrency
                )
            );
            rt::scoped!(
                UniquePtrJobHandle,
                job_handle = Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserBlocking,
                    UniquePtrJobTask::from_unique_ptr::<UniquePtrScavengerJobTask, ScavengerJobTask>(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_246_VALUE.p() })
                )
            );
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                // Copy roots.
                let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::SCAVENGER_SCAVENGE_ROOTS,
                    ThreadKind::Main,
                ));
                rt::object!(root_scavenge_visitor = RootScavengeVisitor::construct(main_thread_scavenger));
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let mut options = EnumSet::<SkipRoot, i32> { bits: 783, _of: std::marker::PhantomData };
                if is_using_precise_pinning {
                    <EnumSet<SkipRoot>>::add_2(
                        &raw mut options,
                        EnumSet::<SkipRoot, i32> { bits: 48, _of: std::marker::PhantomData },
                    );
                }
                Heap::iterate_roots(
                    (*this).heap,
                    root_scavenge_visitor as *mut RootVisitor,
                    options,
                    IterateRootsMode::MainIsolate,
                );
                GlobalHandles::iterate_young_strong_and_dependent_roots(
                    Isolate::global_handles(isolate),
                    root_scavenge_visitor as *mut RootVisitor,
                );
                TracedHandles::iterate_young_roots(
                    Isolate::traced_handles(isolate),
                    root_scavenge_visitor as *mut RootVisitor,
                );
            }
            // The destructor of RootScavengeVisitor calls publish(), which publishes
            // the main thread scavenger's local copied and promoted lists to the global
            // worklists, making them available for processing by any worker thread.
            // main_thread_scavenger is not used from this point forward anymore.

            // Notify the job system that more work is available now that root scanning
            // is finished.
            let object = job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            let object_2 = job_handle.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).join)(object_2);
            let estimated_concurrency =
                AtomicBaseUsize::load(&raw const estimate_concurrency.base.base, MEMORY_ORDER_RELAXED);
            GCTracer::sample_concurrency_esimate(
                Heap::tracer((*this).heap),
                if estimated_concurrency == 0 { 1 } else { estimated_concurrency },
            );
        }
        {
            // Scavenge weak global handles.
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
                ThreadKind::Main,
            ));
            let mut visitor = GlobalHandlesWeakRootsUpdatingVisitor::new();
            GlobalHandles::process_weak_young_objects(
                Isolate::global_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(is_unscavenged_heap_object_slot_plain),
            );
            TracedHandles::process_weak_young_objects(
                Isolate::traced_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(is_unscavenged_heap_object_slot_plain),
            );
        }
        let surviving_new_large_objects_size: usize = {
            // Finalize parallel scavenging.
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_FINALIZE,
                ThreadKind::Main,
            ));
            rt::scoped!(
                VectorHeapObjectTaggedUnorderedMapAllocator,
                surviving_new_large_objects = VectorHeapObjectTaggedUnorderedMapAllocator::new()
            );
            Scavenger::finalize(main_thread_scavenger, &raw mut surviving_new_large_objects);
            for scavenger in
                rt::each(VectorScavenger::begin(&raw mut scavengers).__i, VectorScavenger::end(&raw mut scavengers).__i)
            {
                Scavenger::finalize((*scavenger).arrow(), &raw mut surviving_new_large_objects);
            }
            VectorScavenger::clear_11(&raw mut scavengers);
            // Sweep the external pointer table.
            ExternalPointerTable::sweep(
                Isolate::external_pointer_table(isolate),
                Heap::young_external_pointer_space((*this).heap),
                Isolate::counters(isolate),
            );
            handle_surviving_new_large_objects((*this).heap, &raw const surviving_new_large_objects)
        };
        ScavengerEphemeronProcessor::process((*this).heap, ephemeron_table_list);
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::process((*this).heap, js_weak_refs_list, weak_cells_list);
        }
        {
            let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
                ThreadKind::Main,
            ));
            restore_pinned_objects(new_space, &raw const pinned_objects);
            quarantine_pinned_pages(new_space);
        }
        // Need to free new space LAB that was allocated during scavenge.
        MainAllocator::free_linear_allocation_area(HeapAllocator::new_space_allocator(Heap::allocator((*this).heap)));
        // Since we promote all surviving large objects immediately, all remaining
        // large objects must be dead.
        {
            rt::temp!(t, function_3<*mut TaggedHeapObject>);
            NewLargeObjectSpace::free_dead_objects(Heap::new_lo_space((*this).heap), {
                <function_3<*mut TaggedHeapObject>>::construct_2::<ScavengerCollectorCollectGarbageClosure>(
                    t.p(),
                    ScavengerCollectorCollectGarbageClosure { _empty: 0 },
                );
                t.live()
            });
        }
        SemiSpaceNewSpace::garbage_collection_epilogue(new_space);
        // Start sweeping quarantined pages.
        if !VectorPinnedObjectEntry::empty(&raw const pinned_objects) {
            QuarantinedPageSweeper::start_sweeping((*this).quarantined_page_sweeper.arrow(), &raw const pinned_objects);
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            GCTracer::notify_young_sweeping_completed(Heap::tracer((*this).heap));
        }
        {
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_FREE_REMEMBERED_SET,
                ThreadKind::Main,
            ));
            rt::scoped!(
                WorklistLocal<*mut MutablePage, 64>,
                empty_chunks_local = WorklistLocal::<*mut MutablePage, 64>::new(empty_chunks)
            );
            let mut chunk = std::ptr::null_mut::<MutablePage>();
            while WorklistLocal::<*mut MutablePage, 64>::pop(&raw mut empty_chunks_local, &raw mut chunk) {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::check_possibly_empty_buckets::<0>(chunk);
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::check_possibly_empty_buckets::<1>(
                    chunk,
                );
            }
        }
        sweep_array_buffer_extensions((*this).heap);
        GlobalHandles::update_list_of_young_nodes(Isolate::global_handles(isolate));
        TracedHandles::update_list_of_young_nodes(Isolate::traced_handles(isolate));
        // Update how much has survived scavenge.
        Heap::increment_young_survivors_counter((*this).heap, Heap::survived_young_object_size((*this).heap));
        // Large objects are not considered as they are not copied by the scavenger.
        Heap::update_high_young_generation_survival_rate(
            (*this).heap,
            Heap::survived_young_object_size((*this).heap).wrapping_sub(surviving_new_large_objects_size),
        );
        {
            let _gc_tracer_scope_9 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_RESIZE_NEW_SPACE,
                ThreadKind::Main,
            ));
            Heap::resize_new_space((*this).heap);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollectorCollectGarbageClosure_2 {
    pub old_to_new_chunks: *mut VectorParallelWorkItem,
}

impl ScavengerCollectorCollectGarbageClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, chunk: *mut MutablePage) {
        if !MutablePage::slot_set::<0>(chunk).is_null()
            || !MutablePage::typed_slot_set::<0>(chunk).is_null()
            || !MutablePage::slot_set::<1>(chunk).is_null()
        {
            VectorParallelWorkItem::emplace_back::<
                ParallelWorkItem,
                *mut MutablePage,
                ParallelWorkItem,
                *mut *mut MutablePage,
            >((*this).old_to_new_chunks, ParallelWorkItem::new(), chunk);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollectorCollectGarbageClosure {
    pub _empty: u8,
}

impl ScavengerCollectorCollectGarbageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: TaggedHeapObject) -> bool { true }
}

impl minor_mark_sweep::Call for ScavengerCollectorCollectGarbageClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, chunk: *mut MutablePage) {
        ScavengerCollectorCollectGarbageClosure_2::call(this, chunk)
    }
}

impl minimize_command::Call<TaggedHeapObject, bool, 0, (), 0> for ScavengerCollectorCollectGarbageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: TaggedHeapObject) -> bool {
        ScavengerCollectorCollectGarbageClosure::call(this, p1)
    }
}

impl ScavengerCollector {
    /// Pages may be left in a quarantined state after garbage collection. Objects
    /// on those pages are not actually moving and as such the page has to be
    /// swept which generally happens concurrently. The call here finishes
    /// sweeping, possibly synchronously sweeping such pages as well.
    pub unsafe fn complete_sweeping_quarantined_pages_if_needed(this: *mut Self) {
        if !QuarantinedPageSweeper::is_sweeping((*this).quarantined_page_sweeper.arrow()) {
            return;
        }
        QuarantinedPageSweeper::finish_sweeping((*this).quarantined_page_sweeper.arrow());
        GCTracer::notify_young_sweeping_completed_and_stop_cycle_if_finished(Heap::tracer((*this).heap));
    }
}

impl Scavenger {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        is_logging: bool,
        empty_chunks: *mut Worklist<*mut MutablePage, 64>,
        copied_list: *mut Worklist<ScavengedObjectListEntry, 256>,
        promoted_list: *mut Worklist<ScavengedObjectListEntry, 256>,
        ephemeron_table_list: *mut WorklistEphemeronHashTable128,
        js_weak_refs_list: *mut WorklistJSWeakRef,
        weak_cells_list: *mut WorklistWeakCell,
        should_handle_weak_objects_weakly: bool,
        promote_all_young_objects: bool,
    ) {
        (*this).heap = heap;
        (*this).local_empty_chunks = WorklistLocal::<*mut MutablePage, 64>::new(empty_chunks);
        (*this).local_copied_list = WorklistLocal::<ScavengedObjectListEntry, 256>::new(copied_list);
        (*this).local_promoted_list = WorklistLocal::<ScavengedObjectListEntry, 256>::new(promoted_list);
        (*this).local_ephemeron_table_list = WorklistLocalEphemeronHashTable128::new(ephemeron_table_list);
        (*this).local_js_weak_refs_list = WorklistLocalJSWeakRef::new(js_weak_refs_list);
        (*this).local_weak_cells_list = WorklistLocalWeakCell::new(weak_cells_list);
        (*this).local_ephemeron_remembered_set = UnorderedMapI32FlatHashSet::new();
        (*this).local_surviving_new_large_objects = UnorderedMapMap::new();
        (*this).copied_size = 0;
        (*this).promoted_size = 0;
        EvacuationAllocator::construct(
            &raw mut (*this).allocator,
            heap,
            CompactionSpaceKind::CompactionSpaceForScavenge,
        );
        (*this).rng = optional::<RandomNumberGenerator>::new();
        (*this).is_logging = is_logging;
        (*this).shared_string_table =
            FlagValues::SHARED_STRING_TABLE.to_bool() && Isolate::has_shared_space(Heap::isolate(heap));
        (*this).mark_shared_heap = Isolate::is_shared_space_isolate(Heap::isolate(heap));
        (*this).shortcut_strings = Heap::can_shortcut_strings_during_gc(heap, GarbageCollector::SCAVENGER);
        (*this).should_handle_weak_objects_weakly = should_handle_weak_objects_weakly;
        (*this).promote_all_young_objects = promote_all_young_objects;
        if (*V8_FLAGS.p()).scavenger_chaos_mode.to_bool() {
            optional::<RandomNumberGenerator>::emplace_isize(
                &raw mut (*this).rng,
                &mut RandomNumberGenerator::next_int64(Isolate::fuzzer_rng(Heap::isolate((*this).heap))),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn should_eagerly_process_promoted_list(this: *const Self) -> bool {
        // Threshold when to prioritize processing of the promoted list. Right
        // now we only look into the regular object list.
        WorklistLocal::<ScavengedObjectListEntry, 256>::push_segment_size(&raw const (*this).local_promoted_list)
            >= PROCESS_PROMOTED_LIST_THRESHOLD as usize
    }
}

/// Threshold when to prioritize processing of the promoted list. Right
/// now we only look into the regular object list.
pub const PROCESS_PROMOTED_LIST_THRESHOLD: i32 = Worklist::<ScavengedObjectListEntry, 256>::MIN_SEGMENT_SIZE / 2;

impl Scavenger {
    #[inline]
    pub unsafe fn synchronize_page_access(this: *const Self, object: TaggedMaybeObject) {}

    /// Tries to allocate a new target and migrate `object` over to it. Returns
    /// false if the space could not be allocated. Will return true if the object
    /// was migrated and the `slot` was updated, independent of whether this
    /// migrate operation copied the object or some other racing operation
    /// succeeded.
    #[inline(always)]
    pub unsafe fn try_migrate_object<OnSuccessCallback: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        source: TaggedHeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: OnSuccessCallback,
    ) -> bool
    where
        OnSuccessCallback: Call,
    {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        let mut target = TaggedHeapObject::new();
        if !EvacuationAllocator::allocate(
            &raw mut (*this).allocator,
            space,
            object_size,
            HeapObject::required_alignment(space, map),
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.arrow(), MapWord::from_map(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::free_last(&raw mut (*this).allocator, space, target, object_size);
            let map_word = HeapObject::map_word(source.arrow(), RELAXED_LOAD);
            update_heap_object_reference_slot_compressed_heap_object_slot(slot, map_word.to_forwarding_address(source));
            Self::synchronize_page_access(
                this,
                TaggedMaybeObject::from_tagged_union_3::<UnionHeapObjectWeakHeapObject>(slot.deref()),
            );
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.arrow(), map, RELAXED_STORE);
        Heap::copy_block(
            target.address().wrapping_add(TAGGED_SIZE as usize),
            source.address().wrapping_add(TAGGED_SIZE as usize),
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(
                (*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size)).wrapping_sub(TAGGED_SIZE as u32),
            ),
        );
        if (*this).is_logging {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::on_move_event(
                Self::heap(this),
                source,
                target,
                *StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size) as i32,
            );
        }
        update_heap_object_reference_slot_compressed_heap_object_slot(slot, target);
        <OnSuccessCallback as Call>::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn try_migrate_object_full_heap_object_slot<OnSuccessCallback: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: FullHeapObjectSlot,
        source: TaggedHeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: OnSuccessCallback,
    ) -> bool
    where
        OnSuccessCallback: Call,
    {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        let mut target = TaggedHeapObject::new();
        if !EvacuationAllocator::allocate(
            &raw mut (*this).allocator,
            space,
            object_size,
            HeapObject::required_alignment(space, map),
        )
        .to::<TaggedHeapObject, HeapObject>(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.arrow(), MapWord::from_map(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::free_last(&raw mut (*this).allocator, space, target, object_size);
            let map_word = HeapObject::map_word(source.arrow(), RELAXED_LOAD);
            update_heap_object_reference_slot_full_heap_object_slot(slot, map_word.to_forwarding_address(source));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.arrow(), map, RELAXED_STORE);
        Heap::copy_block(
            target.address().wrapping_add(TAGGED_SIZE as usize),
            source.address().wrapping_add(TAGGED_SIZE as usize),
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(
                (*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size)).wrapping_sub(TAGGED_SIZE as u32),
            ),
        );
        if (*this).is_logging {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::on_move_event(
                Self::heap(this),
                source,
                target,
                *StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size) as i32,
            );
        }
        update_heap_object_reference_slot_full_heap_object_slot(slot, target);
        <OnSuccessCallback as Call>::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn semi_space_copy_object<THeapObjectSlot: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: TaggedHeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool
    where
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>,
    {
        <Self as TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>>::try_migrate_object(
            this,
            map,
            slot,
            object,
            object_size,
            AllocationSpace::NEW_SPACE,
            SemiSpaceCopyObjectClosure::<THeapObjectSlot> {
                this_: this,
                map,
                object_fields,
                object_size,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline(always)]
    pub unsafe fn promote_object<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: TaggedHeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool
    where
        Self: TryMigrateObject<THeapObjectSlot, PromoteObjectClosure<THeapObjectSlot, PROMOTION_HEAP_CHOICE>>,
    {
        let target_space: AllocationSpace = if PROMOTION_HEAP_CHOICE == PromotionHeapChoice::PromoteIntoLocalHeap as u32
        {
            AllocationSpace::OLD_SPACE
        } else {
            AllocationSpace::SHARED_SPACE
        };
        <Self as TryMigrateObject<THeapObjectSlot, PromoteObjectClosure<THeapObjectSlot, PROMOTION_HEAP_CHOICE>>>::try_migrate_object(this, map, slot, object, object_size, target_space, PromoteObjectClosure::<THeapObjectSlot, PROMOTION_HEAP_CHOICE> { this_: this, map, object_fields, object_size, _of: std::marker::PhantomData })
    }

    /// Different cases for object evacuation.
    #[inline(always)]
    pub unsafe fn evacuate_object_default<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: TaggedHeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult
    where
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<THeapObjectSlot, PromoteObjectClosure<THeapObjectSlot, PROMOTION_HEAP_CHOICE>>,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        if Self::handle_large_object(this, map, object, object_size, object_fields) {
            return SlotCallbackResult::REMOVE_SLOT;
        }
        if !Self::should_be_promoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::semi_space_copy_object::<THeapObjectSlot>(this, map, slot, object, object_size, object_fields) {
                return <*mut Heap as RememberedSetEntryNeeded<THeapObjectSlot>>::remembered_set_entry_needed(
                    (*this).heap,
                    slot,
                );
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::promote_object::<THeapObjectSlot, PROMOTION_HEAP_CHOICE>(
            this,
            map,
            slot,
            object,
            object_size,
            object_fields,
        ) {
            return <*mut Heap as RememberedSetEntryNeeded<THeapObjectSlot>>::remembered_set_entry_needed(
                (*this).heap,
                slot,
            );
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::semi_space_copy_object::<THeapObjectSlot>(this, map, slot, object, object_size, object_fields) {
            return <*mut Heap as RememberedSetEntryNeeded<THeapObjectSlot>>::remembered_set_entry_needed(
                (*this).heap,
                slot,
            );
        }
        Heap::fatal_process_out_of_memory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline]
    pub unsafe fn evacuate_thin_string<THeapObjectSlot: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: Tagged<ThinString>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: UpdateHeapObjectReferenceSlot,
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>,
            >,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        if (*this).shortcut_strings {
            let actual = <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(object.arrow()));
            // ThinStrings always refer to internalized strings, which are always in old
            // space.
            <THeapObjectSlot as UpdateHeapObjectReferenceSlot>::update_heap_object_reference_slot(slot, actual.base);
            HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, actual.base, RELAXED_STORE);
            return SlotCallbackResult::REMOVE_SLOT;
        }
        Self::evacuate_object_default::<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            this,
            map,
            slot,
            object.base,
            object_size,
            ObjectFields::MaybePointers,
        )
    }

    #[inline]
    pub unsafe fn evacuate_in_place_internalizable_string<THeapObjectSlot: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: Tagged<String>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult
    where
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>,
            > + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>,
            >,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        if (*this).shared_string_table {
            return Self::evacuate_object_default::<
                THeapObjectSlot,
                { PromotionHeapChoice::PromoteIntoSharedHeap as u32 },
            >(this, map, slot, object.base, object_size, object_fields);
        }
        Self::evacuate_object_default::<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields,
        )
    }

    #[inline(always)]
    pub unsafe fn evacuate_object<THeapObjectSlot: Copy>(
        this: *mut Self,
        slot: THeapObjectSlot,
        map: Tagged<Map>,
        source: TaggedHeapObject,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: UpdateHeapObjectReferenceSlot,
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>,
            > + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>,
            >,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        let size = HeapObject::safe_size_from_map(source.arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.arrow());
        match visitor_id {
            VisitorId::VisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                Self::evacuate_thin_string::<THeapObjectSlot>(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object::<Tagged<ThinString>>(source),
                    size,
                )
            }
            VisitorId::VisitShortcutCandidate => Self::evacuate_object_default::<
                THeapObjectSlot,
                { PromotionHeapChoice::PromoteIntoLocalHeap as u32 },
            >(
                this, map, slot, source, size, Map::object_fields_from(visitor_id)
            ),
            VisitorId::VisitSeqOneByteString | VisitorId::VisitSeqTwoByteString => {
                Self::evacuate_in_place_internalizable_string::<THeapObjectSlot>(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object::<Tagged<String>>(source),
                    size,
                    Map::object_fields_from(VisitorId::VisitSeqOneByteString),
                )
            }
            _ => {
                Self::evacuate_object_default::<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
                    this,
                    map,
                    slot,
                    source,
                    size,
                    Map::object_fields_from(visitor_id),
                )
            }
        }
    }

    #[inline(always)]
    pub unsafe fn evacuate_object_yes<THeapObjectSlot: Copy>(
        this: *mut Self,
        slot: THeapObjectSlot,
        map: Tagged<Map>,
        source: TaggedHeapObject,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: UpdateHeapObjectReferenceSlot,
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>,
            > + EvacuateShortcutCandidate<THeapObjectSlot>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>,
            >,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        let size = HeapObject::safe_size_from_map(source.arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.arrow());
        match visitor_id {
            VisitorId::VisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                Self::evacuate_thin_string::<THeapObjectSlot>(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object::<Tagged<ThinString>>(source),
                    size,
                )
            }
            VisitorId::VisitShortcutCandidate => {
                // At the moment we don't allow weak pointers to cons strings.
                <Self as EvacuateShortcutCandidate<THeapObjectSlot>>::evacuate_shortcut_candidate(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object::<Tagged<ConsString>>(source),
                    size,
                )
            }
            VisitorId::VisitSeqOneByteString | VisitorId::VisitSeqTwoByteString => {
                Self::evacuate_in_place_internalizable_string::<THeapObjectSlot>(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object::<Tagged<String>>(source),
                    size,
                    Map::object_fields_from(VisitorId::VisitSeqOneByteString),
                )
            }
            _ => {
                Self::evacuate_object_default::<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
                    this,
                    map,
                    slot,
                    source,
                    size,
                    Map::object_fields_from(visitor_id),
                )
            }
        }
    }

    /// Scavenges an object |object| referenced from slot |p|. |object| is required
    /// to be in from space.
    #[inline]
    pub unsafe fn scavenge_object_no<THeapObjectSlot: Copy>(
        this: *mut Self,
        p: THeapObjectSlot,
        object: TaggedHeapObject,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: UpdateHeapObjectReferenceSlot,
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>,
            > + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>,
            >,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        // Check whether object was already successfully forwarded by the CAS in
        // migrate_object. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.is_forwarding_address() {
            let dest = first_word.to_forwarding_address(object);
            if dest.base.eq(object.base) {
                let metadata = MemoryChunk::metadata_with_isolate(
                    MemoryChunk::from_heap_object_heap_object(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    SlotCallbackResult::REMOVE_SLOT
                } else {
                    SlotCallbackResult::KEEP_SLOT
                };
            }
            <THeapObjectSlot as UpdateHeapObjectReferenceSlot>::update_heap_object_reference_slot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::from_heap_object_heap_object(dest);
            return if !(*chunk).in_young_generation() || MemoryChunk::is_large_page(chunk) {
                SlotCallbackResult::REMOVE_SLOT
            } else {
                SlotCallbackResult::KEEP_SLOT
            };
        }
        let map = first_word.to_map();
        // Call the slow part of scavenge object.
        Self::evacuate_object::<THeapObjectSlot>(this, p, map, object)
    }

    #[inline]
    pub unsafe fn scavenge_object<THeapObjectSlot: Copy>(
        this: *mut Self,
        p: THeapObjectSlot,
        object: TaggedHeapObject,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: UpdateHeapObjectReferenceSlot,
        Self: TryMigrateObject<THeapObjectSlot, SemiSpaceCopyObjectClosure<THeapObjectSlot>>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>,
            > + EvacuateShortcutCandidate<THeapObjectSlot>
            + TryMigrateObject<
                THeapObjectSlot,
                PromoteObjectClosure<THeapObjectSlot, { PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>,
            >,
        *mut Heap: RememberedSetEntryNeeded<THeapObjectSlot>,
    {
        // Check whether object was already successfully forwarded by the CAS in
        // migrate_object. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.is_forwarding_address() {
            let dest = first_word.to_forwarding_address(object);
            if dest.base.eq(object.base) {
                let metadata = MemoryChunk::metadata_with_isolate(
                    MemoryChunk::from_heap_object_heap_object(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    SlotCallbackResult::REMOVE_SLOT
                } else {
                    SlotCallbackResult::KEEP_SLOT
                };
            }
            <THeapObjectSlot as UpdateHeapObjectReferenceSlot>::update_heap_object_reference_slot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::from_heap_object_heap_object(dest);
            return if !(*chunk).in_young_generation() || MemoryChunk::is_large_page(chunk) {
                SlotCallbackResult::REMOVE_SLOT
            } else {
                SlotCallbackResult::KEEP_SLOT
            };
        }
        let map = first_word.to_map();
        // Call the slow part of scavenge object.
        Self::evacuate_object_yes::<THeapObjectSlot>(this, p, map, object)
    }

    pub unsafe fn record_js_weak_ref_if_needed<const A0: i32>(this: *mut Self, js_weak_ref: Tagged<JSWeakRef>)
    where
        Self: ShouldRecordWeakObject<A0>,
    {
        if !Self::should_handle_weak_objects_weakly(this) {
            return;
        }
        if <Self as ShouldRecordWeakObject<A0>>::should_record_weak_object(
            this,
            js_weak_ref.base,
            CompressedObjectSlot::from_tagged_impl(
                &raw mut (*js_weak_ref.arrow()).target
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
        ) {
            WorklistLocalJSWeakRef::push(&raw mut (*this).local_js_weak_refs_list, js_weak_ref);
        }
    }

    pub unsafe fn record_weak_cell_if_needed<const A0: i32>(this: *mut Self, weak_cell: Tagged<WeakCell>)
    where
        Self: ShouldRecordWeakObject<A0>,
    {
        if !Self::should_handle_weak_objects_weakly(this) {
            return;
        }
        let should_record_for_target = <Self as ShouldRecordWeakObject<A0>>::should_record_weak_object(
            this,
            weak_cell.base,
            CompressedObjectSlot::from_tagged_impl(
                &raw mut (*weak_cell.arrow()).target
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
        );
        let should_record_for_unregister_token_ = <Self as ShouldRecordWeakObject<A0>>::should_record_weak_object(
            this,
            weak_cell.base,
            CompressedObjectSlot::from_tagged_impl(
                &raw mut (*weak_cell.arrow()).unregister_token
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
        );
        if should_record_for_target || should_record_for_unregister_token_ {
            WorklistLocalWeakCell::push(&raw mut (*this).local_weak_cells_list, weak_cell);
        }
    }
}

pub trait TryMigrateObject<THeapObjectSlot, OnSuccessCallback>: Sized {
    unsafe fn try_migrate_object(
        this: *mut Scavenger,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        source: TaggedHeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: OnSuccessCallback,
    ) -> bool;
}

impl<OnSuccessCallback: Copy> TryMigrateObject<CompressedHeapObjectSlot, OnSuccessCallback> for Scavenger
where
    OnSuccessCallback: Call,
{
    #[inline(always)]
    unsafe fn try_migrate_object(
        this: *mut Self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        source: TaggedHeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: OnSuccessCallback,
    ) -> bool {
        Scavenger::try_migrate_object::<OnSuccessCallback>(this, map, slot, source, object_size, space, on_success)
    }
}

impl<OnSuccessCallback: Copy> TryMigrateObject<FullHeapObjectSlot, OnSuccessCallback> for Scavenger
where
    OnSuccessCallback: Call,
{
    #[inline(always)]
    unsafe fn try_migrate_object(
        this: *mut Self,
        map: Tagged<Map>,
        slot: FullHeapObjectSlot,
        source: TaggedHeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: OnSuccessCallback,
    ) -> bool {
        Scavenger::try_migrate_object_full_heap_object_slot::<OnSuccessCallback>(
            this,
            map,
            slot,
            source,
            object_size,
            space,
            on_success,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceCopyObjectClosure<THeapObjectSlot> {
    pub this_: *mut Scavenger,
    pub map: Tagged<Map>,
    pub object_fields: ObjectFields,
    pub object_size: StrongAlias<HeapObjectSizeTag, u32>,
    pub _of: std::marker::PhantomData<THeapObjectSlot>,
}

impl<THeapObjectSlot: Copy> SemiSpaceCopyObjectClosure<THeapObjectSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, target: TaggedHeapObject) {
        (*(*this).this_).copied_size = (*(*this).this_)
            .copied_size
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const (*this).object_size) as usize);
        if matches!((*this).object_fields, ObjectFields::MaybePointers) {
            WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
                &raw mut (*(*this).this_).local_copied_list,
                ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, target: TaggedHeapObject);
}

impl<THeapObjectSlot: Copy> Call for SemiSpaceCopyObjectClosure<THeapObjectSlot> {
    #[inline(always)]
    unsafe fn call(this: *const Self, target: TaggedHeapObject) {
        SemiSpaceCopyObjectClosure::<THeapObjectSlot>::call(this, target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromoteObjectClosure<THeapObjectSlot, const PROMOTION_HEAP_CHOICE: u32> {
    pub this_: *mut Scavenger,
    pub map: Tagged<Map>,
    pub object_fields: ObjectFields,
    pub object_size: StrongAlias<HeapObjectSizeTag, u32>,
    pub _of: std::marker::PhantomData<THeapObjectSlot>,
}

impl<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32>
    PromoteObjectClosure<THeapObjectSlot, PROMOTION_HEAP_CHOICE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, target: TaggedHeapObject) {
        (*(*this).this_).promoted_size =
            (*(*this).this_).promoted_size.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_const(
                &raw const (*this).object_size,
            ) as usize);
        if matches!((*this).object_fields, ObjectFields::MaybePointers) {
            WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
                &raw mut (*(*this).this_).local_promoted_list,
                ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32> Call
    for PromoteObjectClosure<THeapObjectSlot, PROMOTION_HEAP_CHOICE>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, target: TaggedHeapObject) {
        PromoteObjectClosure::<THeapObjectSlot, PROMOTION_HEAP_CHOICE>::call(this, target)
    }
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn handle_large_object(
        this: *mut Self,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool {
        // Quick check first: A large object is the first (and only) object on a data
        // page (code pages have a different offset but are never young). This check
        // avoids the page flag access.
        if MemoryChunk::address_to_offset(object.address()) as usize
            != MemoryChunkLayout::object_start_offset_in_data_page()
        {
            return false;
        }
        // Most objects are already filtered out. Use page flags to filter out regular
        // objects at the beginning of a page.
        if !MemoryChunk::in_new_large_object_space(MemoryChunk::from_heap_object_heap_object(object)) {
            return false;
        }
        if HeapObject::relaxed_compare_and_swap_map_word_forwarded(object.arrow(), MapWord::from_map(map), object) {
            UnorderedMapMap::insert_move(
                &raw mut (*this).local_surviving_new_large_objects,
                &mut PairHeapObjectTaggedConstMap::with_u1(object, map),
            );
            (*this).promoted_size = (*this)
                .promoted_size
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size) as usize);
            if matches!(object_fields, ObjectFields::MaybePointers) {
                WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
                    &raw mut (*this).local_promoted_list,
                    ScavengedObjectListEntry { heap_object: object, map, size: object_size },
                );
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn should_be_promoted(this: *mut Self, object_address: usize) -> bool {
        if (*this).promote_all_young_objects {
            return true;
        }
        if (*V8_FLAGS.p()).scavenger_chaos_mode.to_bool() {
            return (*V8_FLAGS.p()).scavenger_chaos_mode_threshold.to_u32()
                > RandomNumberGenerator::next_int_with_max(
                    optional::<RandomNumberGenerator>::arrow_mut(&raw mut (*this).rng),
                    100,
                ) as u32;
        }
        SemiSpaceNewSpace::should_be_promoted(Heap::semi_space_new_space((*this).heap), object_address)
    }
}

pub trait RememberedSetEntryNeeded<THeapObjectSlot>: Sized {
    unsafe fn remembered_set_entry_needed(heap: *mut Heap, slot: THeapObjectSlot) -> SlotCallbackResult;
}

pub unsafe fn remembered_set_entry_needed_compressed_heap_object_slot(
    heap: *mut Heap,
    slot: CompressedHeapObjectSlot,
) -> SlotCallbackResult {
    let mut heap_object = TaggedHeapObject::new();
    slot.deref().base.get_heap_object_with_result(&raw mut heap_object);
    let should_keep_slot = Heap::in_to_page_heap_object(heap_object)
        || (Heap::in_from_page_heap_object(heap_object)
            && !BasePage::will_be_promoted(BasePage::from_heap_object_isolate(Heap::isolate(heap), heap_object)));
    if should_keep_slot { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
}

pub unsafe fn remembered_set_entry_needed_full_heap_object_slot(
    heap: *mut Heap,
    slot: FullHeapObjectSlot,
) -> SlotCallbackResult {
    let mut heap_object = TaggedHeapObject::new();
    slot.deref().base.get_heap_object_with_result(&raw mut heap_object);
    let should_keep_slot = Heap::in_to_page_heap_object(heap_object)
        || (Heap::in_from_page_heap_object(heap_object)
            && !BasePage::will_be_promoted(BasePage::from_heap_object_isolate(Heap::isolate(heap), heap_object)));
    if should_keep_slot { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
}

impl RememberedSetEntryNeeded<CompressedHeapObjectSlot> for *mut Heap {
    #[inline(always)]
    unsafe fn remembered_set_entry_needed(heap: Self, slot: CompressedHeapObjectSlot) -> SlotCallbackResult {
        remembered_set_entry_needed_compressed_heap_object_slot(heap, slot)
    }
}

impl RememberedSetEntryNeeded<FullHeapObjectSlot> for *mut Heap {
    #[inline(always)]
    unsafe fn remembered_set_entry_needed(heap: Self, slot: FullHeapObjectSlot) -> SlotCallbackResult {
        remembered_set_entry_needed_full_heap_object_slot(heap, slot)
    }
}

pub trait EvacuateShortcutCandidate<THeapObjectSlot>: Sized {
    unsafe fn evacuate_shortcut_candidate(
        this: *mut Scavenger,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: Tagged<ConsString>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult;
}

impl Scavenger {
    #[inline]
    pub unsafe fn evacuate_shortcut_candidate_compressed_heap_object_slot(
        this: *mut Self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: Tagged<ConsString>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings
            && ConsString::unchecked_second(object.arrow()).base.eq(ReadOnlyRoots::from_heap(Self::heap(this))
                .empty_string()
                .base
                .base
                .base)
        {
            let first =
                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(ConsString::unchecked_first(object.arrow()));
            update_heap_object_reference_slot_compressed_heap_object_slot(slot, first);
            if !HeapLayout::in_young_generation_heap_object(first) {
                HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, first, RELAXED_STORE);
                return SlotCallbackResult::REMOVE_SLOT;
            }
            // Use scavenge_object to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::scavenge_object_no::<CompressedHeapObjectSlot>(this, slot, first);
            HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, slot.to_heap_object(), RELAXED_STORE);
            return result;
        }
        Self::evacuate_object_default::<CompressedHeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            this,
            map,
            slot,
            object.base,
            object_size,
            ObjectFields::MaybePointers,
        )
    }

    #[inline]
    pub unsafe fn evacuate_shortcut_candidate_full_heap_object_slot(
        this: *mut Self,
        map: Tagged<Map>,
        slot: FullHeapObjectSlot,
        object: Tagged<ConsString>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings
            && ConsString::unchecked_second(object.arrow()).base.eq(ReadOnlyRoots::from_heap(Self::heap(this))
                .empty_string()
                .base
                .base
                .base)
        {
            let first =
                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(ConsString::unchecked_first(object.arrow()));
            update_heap_object_reference_slot_full_heap_object_slot(slot, first);
            if !HeapLayout::in_young_generation_heap_object(first) {
                HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, first, RELAXED_STORE);
                return SlotCallbackResult::REMOVE_SLOT;
            }
            // Use scavenge_object to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::scavenge_object_no::<FullHeapObjectSlot>(this, slot, first);
            HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, slot.to_heap_object(), RELAXED_STORE);
            return result;
        }
        Self::evacuate_object_default::<FullHeapObjectSlot, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            this,
            map,
            slot,
            object.base,
            object_size,
            ObjectFields::MaybePointers,
        )
    }
}

impl EvacuateShortcutCandidate<CompressedHeapObjectSlot> for Scavenger {
    #[inline(always)]
    unsafe fn evacuate_shortcut_candidate(
        this: *mut Self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: Tagged<ConsString>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        Scavenger::evacuate_shortcut_candidate_compressed_heap_object_slot(this, map, slot, object, object_size)
    }
}

impl EvacuateShortcutCandidate<FullHeapObjectSlot> for Scavenger {
    #[inline(always)]
    unsafe fn evacuate_shortcut_candidate(
        this: *mut Self,
        map: Tagged<Map>,
        slot: FullHeapObjectSlot,
        object: Tagged<ConsString>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        Scavenger::evacuate_shortcut_candidate_full_heap_object_slot(this, map, slot, object, object_size)
    }
}

impl Scavenger {
    /// Potentially scavenges an object referenced from |slot| if it is
    /// indeed a HeapObject and resides in from space.
    #[inline]
    pub unsafe fn check_and_scavenge_object_compressed_maybe_object_slot(
        this: *mut Self,
        heap: *mut Heap,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object = slot.deref();
        if Heap::in_from_page_maybe_object(object) {
            let heap_object = object.base.get_heap_object();
            let result = Self::scavenge_object::<CompressedHeapObjectSlot>(
                this,
                CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
                heap_object,
            );
            return result;
        } else if Heap::in_to_page(object) {
            // Already updated slot. This can happen e.g. when a slot is found in both
            // the OLD_TO_NEW and OLD_TO_NEW_BACKGROUND remembered sets.
            return SlotCallbackResult::KEEP_SLOT;
        }
        // Slots can point to old space if the slot has been updated since it was
        // recorded. We remove the redundant slot now.
        SlotCallbackResult::REMOVE_SLOT
    }

    #[inline]
    pub unsafe fn check_and_scavenge_object_full_maybe_object_slot(
        this: *mut Self,
        heap: *mut Heap,
        slot: FullMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object = slot.deref();
        if Heap::in_from_page_maybe_object(object) {
            let heap_object = object.base.get_heap_object();
            let result = Self::scavenge_object::<FullHeapObjectSlot>(
                this,
                FullHeapObjectSlot::from_slot_base::<FullMaybeObjectSlot>(slot.base),
                heap_object,
            );
            return result;
        } else if Heap::in_to_page(object) {
            // Already updated slot. This can happen e.g. when a slot is found in both
            // the OLD_TO_NEW and OLD_TO_NEW_BACKGROUND remembered sets.
            return SlotCallbackResult::KEEP_SLOT;
        }
        // Slots can point to old space if the slot has been updated since it was
        // recorded. We remove the redundant slot now.
        SlotCallbackResult::REMOVE_SLOT
    }
}

pub trait ShouldRecordWeakObject<const AGE: i32>: Sized {
    unsafe fn should_record_weak_object(
        this: *mut Scavenger,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
    ) -> bool;
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn should_record_weak_object_old(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(slot.load());
        if !HeapLayout::in_young_generation_heap_object(object) {
            return false;
        }
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        if !map_word.is_forwarding_address() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object = map_word.to_forwarding_address(object);
        slot.store(TaggedObject::from_tagged_impl(new_object.base));
        if HeapLayout::in_young_generation_heap_object(new_object) {
            // `host` is younger than `object`, but in rare cases `host`
            // could be promoted to old gen while `object` remains in young gen.
            // For such cases it is needed to update the old-to-new remembered set.
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }, 0>(
                (*this).heap,
                host,
                slot.base.address(),
            );
        }
        false
    }

    #[inline(always)]
    pub unsafe fn should_record_weak_object_young(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(slot.load());
        if !HeapLayout::in_young_generation_heap_object(object) {
            return false;
        }
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        if !map_word.is_forwarding_address() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object = map_word.to_forwarding_address(object);
        slot.store(TaggedObject::from_tagged_impl(new_object.base));
        false
    }
}

impl ShouldRecordWeakObject<{ ObjectAge::Old as i32 }> for Scavenger {
    #[inline(always)]
    unsafe fn should_record_weak_object(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool {
        Scavenger::should_record_weak_object_old(this, host, slot)
    }
}

impl ShouldRecordWeakObject<{ ObjectAge::Young as i32 }> for Scavenger {
    #[inline(always)]
    unsafe fn should_record_weak_object(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool {
        Scavenger::should_record_weak_object_young(this, host, slot)
    }
}

impl Scavenger {
    pub unsafe fn remember_promoted_ephemeron(this: *mut Self, mut table: Tagged<EphemeronHashTable>, index: i32) {
        let indices = UnorderedMapI32FlatHashSet::emplace::<
            *mut Tagged<EphemeronHashTable>,
            *mut FlatHashSetI32Allocator,
            *mut Tagged<EphemeronHashTable>,
            FlatHashSetI32Allocator,
        >(
            &raw mut (*this).local_ephemeron_remembered_set,
            &raw mut table,
            &mut rt::scoped(FlatHashSetI32Allocator::new()).0,
        );
        raw_hash_set::<FlatHashSetPolicy<i32>>::insert_2(
            &raw mut (*indices.first.arrow()).second as *mut raw_hash_set<FlatHashSetPolicy<i32>>,
            index,
        );
    }

    /// Entry point for scavenging an old generation page. For scavenging single
    /// objects see RootScavengingVisitor and ScavengerCopiedObjectVisitor below.
    pub unsafe fn scavenge_page(this: *mut Self, page: *mut MutablePage) {
        let record_old_to_shared_slots = Isolate::has_shared_space(Heap::isolate((*this).heap));
        let chunk = BasePage::chunk(page as *mut BasePage);
        if !MutablePage::slot_set::<0>(page).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_and_track_empty_buckets::<
                ScavengerScavengePageClosure,
                0,
            >(
                page,
                ScavengerScavengePageClosure { this_: this, chunk, page, record_old_to_shared_slots },
                &raw mut (*this).local_empty_chunks,
            );
        }
        if BasePage::is_executable(page as *const BasePage) {
            rt::scoped!(
                VectorHeapObjectTaggedTupleAllocator,
                slot_updates = VectorHeapObjectTaggedTupleAllocator::new()
            );
            // The code running write access to executable memory poses CFI attack
            // surface and needs to be kept to a minimum. So we do the iteration in
            // two rounds. First we iterate the slots and scavenge objects and in the
            // second round with write access, we only perform the pointer updates.
            let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed::<
                ScavengerScavengePageClosure_2,
                0,
            >(
                page,
                ScavengerScavengePageClosure_2 {
                    this_: this,
                    chunk,
                    page,
                    record_old_to_shared_slots,
                    slot_updates: &raw mut slot_updates,
                },
            );
            // Typed slots only exist in code objects. Since code is never young, it is
            // safe to release an empty typed slot set as no other scavenge thread will
            // attempt to promote to the page and write to the slot set.
            if typed_slot_count == 0 {
                MutablePage::release_typed_slot_set(page, RememberedSetType::OLD_TO_NEW);
            }
            rt::object!(
                WritableJitPage,
                jit_page = ThreadIsolation::lookup_writable_jit_page(
                    BasePage::area_start(page as *const BasePage),
                    BasePage::area_size(page as *const BasePage)
                )
            );
            for slot_update in rt::each(
                VectorHeapObjectTaggedTupleAllocator::begin(&raw mut slot_updates).__i,
                VectorHeapObjectTaggedTupleAllocator::end(&raw mut slot_updates).__i,
            ) {
                let new_target = *get_0_3::<TaggedHeapObject, SlotType, usize>(slot_update);
                let slot_type = *get_1_2::<TaggedHeapObject, SlotType, usize>(slot_update);
                let slot_address = *get_2_2::<TaggedHeapObject, SlotType, usize>(slot_update);
                let mut jit_allocation = rt::room!(WritableJitAllocation);
                WritableJitPage::lookup_allocation_containing(&raw mut jit_allocation, jit_page, slot_address);
                let _jit_allocation = rt::guard(&raw mut jit_allocation);
                UpdateTypedSlotHelper::update_typed_slot::<ScavengerScavengePageClosure_3>(
                    &raw mut jit_allocation,
                    (*this).heap,
                    slot_type,
                    slot_address,
                    ScavengerScavengePageClosure_3 { new_target },
                );
            }
        }
        if !MutablePage::slot_set::<1>(page).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::iterate_and_track_empty_buckets::<
                ScavengerScavengePageClosure_4,
                1,
            >(
                page,
                ScavengerScavengePageClosure_4 { this_: this, chunk, page, record_old_to_shared_slots },
                &raw mut (*this).local_empty_chunks,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerScavengePageClosure {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl ScavengerScavengePageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let result = Scavenger::check_and_scavenge_object_compressed_maybe_object_slot(
            (*this).this_,
            (*(*this).this_).heap,
            slot,
        );
        // A new space string might have been promoted into the shared heap
        // during GC.
        if matches!(result, SlotCallbackResult::REMOVE_SLOT) && (*this).record_old_to_shared_slots {
            Scavenger::check_old_to_new_slot_for_shared_untyped((*this).this_, (*this).chunk, (*this).page, slot);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerScavengePageClosure_2 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
    pub slot_updates: *mut VectorHeapObjectTaggedTupleAllocator,
}

impl ScavengerScavengePageClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_address: usize) -> SlotCallbackResult {
        let old_target = UpdateTypedSlotHelper::get_target_object((*(*this).this_).heap, slot_type, slot_address);
        let mut new_target = old_target;
        let slot = FullMaybeObjectSlot::from_tagged_impl(
            &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
        );
        let result = Scavenger::check_and_scavenge_object_full_maybe_object_slot(
            (*this).this_,
            Scavenger::heap((*this).this_),
            slot,
        );
        if matches!(result, SlotCallbackResult::REMOVE_SLOT) && (*this).record_old_to_shared_slots {
            Scavenger::check_old_to_new_slot_for_shared_typed(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot_type,
                slot_address,
                slot.deref(),
            );
        }
        if new_target.base.ne(old_target.base) {
            VectorHeapObjectTaggedTupleAllocator::emplace_back_22::<
                TaggedHeapObject,
                SlotType,
                usize,
                *mut TaggedHeapObject,
                *mut SlotType,
                *mut usize,
            >((*this).slot_updates, new_target, slot_type, slot_address);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerScavengePageClosure_3 {
    pub new_target: TaggedHeapObject,
}

impl ScavengerScavengePageClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        slot.store(TaggedMaybeObject::from_tagged_heap_object((*this).new_target));
        SlotCallbackResult::KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerScavengePageClosure_4 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl ScavengerScavengePageClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let result = Scavenger::check_and_scavenge_object_compressed_maybe_object_slot(
            (*this).this_,
            (*(*this).this_).heap,
            slot,
        );
        // A new space string might have been promoted into the shared heap
        // during GC.
        if matches!(result, SlotCallbackResult::REMOVE_SLOT) && (*this).record_old_to_shared_slots {
            Scavenger::check_old_to_new_slot_for_shared_untyped((*this).this_, (*this).chunk, (*this).page, slot);
        }
        result
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult;
}

impl Call_2 for ScavengerScavengePageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        ScavengerScavengePageClosure::call(this, slot)
    }
}

impl mark_compact::Call_2 for ScavengerScavengePageClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot_type: SlotType, slot_address: usize) -> SlotCallbackResult {
        ScavengerScavengePageClosure_2::call(this, slot_type, slot_address)
    }
}

impl mark_compact::Call_3 for ScavengerScavengePageClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        ScavengerScavengePageClosure_3::call(this, slot)
    }
}

impl Call_2 for ScavengerScavengePageClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        ScavengerScavengePageClosure_4::call(this, slot)
    }
}

impl Scavenger {
    /// Processes remaining work (=objects) after single objects have been
    /// manually scavenged using scavenge_object or check_and_scavenge_object.
    pub unsafe fn process(this: *mut Self, delegate: *mut JobDelegate) {
        let mut copied_object_visitor = ScavengerCopiedObjectVisitor::new(this);
        let mut promoted_object_visitor = ScavengerPromotedObjectVisitor::new(this);
        let mut done = false;
        let mut objects: usize = 0;
        loop {
            done = true;
            let mut entry = ScavengedObjectListEntry::new();
            while !Self::should_eagerly_process_promoted_list(this)
                && WorklistLocal::<ScavengedObjectListEntry, 256>::pop_scavenged_object_list_entry(
                    &raw mut (*this).local_copied_list,
                    &raw mut entry,
                )
            {
                HeapVisitorVtable::<ScavengerCopiedObjectVisitor>::visit_map_with_object_size_safe_heap_object_size(
                    &raw mut copied_object_visitor.base.base.base.base,
                    entry.map,
                    entry.heap_object,
                    entry.size,
                );
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::INTERRUPT_THRESHOLD as usize
                    == 0
                {
                    if !WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty(
                        &raw const (*this).local_copied_list,
                    ) {
                        ((**(delegate as *const *const JobDelegateVtable)).notify_concurrency_increase)(delegate);
                    }
                }
            }
            while WorklistLocal::<ScavengedObjectListEntry, 256>::pop_scavenged_object_list_entry(
                &raw mut (*this).local_promoted_list,
                &raw mut entry,
            ) {
                HeapVisitorVtable::<ScavengerPromotedObjectVisitor>::visit_map_with_object_size_safe_heap_object_size(
                    &raw mut promoted_object_visitor.base.base.base.base,
                    entry.map,
                    entry.heap_object,
                    entry.size,
                );
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::INTERRUPT_THRESHOLD as usize
                    == 0
                {
                    if !WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty(
                        &raw const (*this).local_promoted_list,
                    ) {
                        ((**(delegate as *const *const JobDelegateVtable)).notify_concurrency_increase)(delegate);
                    }
                }
            }
            if done {
                break;
            }
        }
    }

    /// Finalize the Scavenger. Needs to be called from the main thread.
    pub unsafe fn finalize(
        this: *mut Self,
        surviving_new_large_objects: *mut VectorHeapObjectTaggedUnorderedMapAllocator,
    ) {
        let mut begin = UnorderedMapI32FlatHashSet::begin(&raw mut (*this).local_ephemeron_remembered_set);
        let end = UnorderedMapI32FlatHashSet::end(&raw mut (*this).local_ephemeron_remembered_set);
        while !eq::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>(begin, end) {
            let it = begin.deref() as *const PairEphemeronHashTableTaggedConst;
            {
                rt::temp!(t, FlatHashSetI32Allocator);
                EphemeronRememberedSet::record_ephemeron_key_writes(
                    Heap::ephemeron_remembered_set(Self::heap(this)),
                    (*it).first,
                    {
                        FlatHashSetI32Allocator::construct_copy(t.p(), &raw const (*it).second);
                        t.live()
                    },
                );
            }
            __hash_map_iterator::<HashIteratorEphemeronHashTable>::inc(&raw mut begin);
        }
        Heap::increment_new_space_surviving_object_size(Self::heap(this), (*this).copied_size);
        Heap::increment_promoted_objects_size(Self::heap(this), (*this).promoted_size);
        VectorHeapObjectTaggedUnorderedMapAllocator::emplace_back_heap_object_tagged_unordered_map(
            surviving_new_large_objects,
            &raw mut (*this).local_surviving_new_large_objects,
        );
        EvacuationAllocator::finalize(&raw mut (*this).allocator);
        WorklistLocal::<*mut MutablePage, 64>::publish(&raw mut (*this).local_empty_chunks);
        WorklistLocalEphemeronHashTable128::publish(&raw mut (*this).local_ephemeron_table_list);
        WorklistLocalJSWeakRef::publish(&raw mut (*this).local_js_weak_refs_list);
        WorklistLocalWeakCell::publish(&raw mut (*this).local_weak_cells_list);
    }

    pub unsafe fn publish(this: *mut Self) {
        WorklistLocal::<ScavengedObjectListEntry, 256>::publish(&raw mut (*this).local_copied_list);
        WorklistLocal::<ScavengedObjectListEntry, 256>::publish(&raw mut (*this).local_promoted_list);
    }

    pub unsafe fn add_ephemeron_hash_table(this: *mut Self, table: Tagged<EphemeronHashTable>) {
        WorklistLocalEphemeronHashTable128::push(&raw mut (*this).local_ephemeron_table_list, table);
    }

    #[inline]
    pub unsafe fn check_old_to_new_slot_for_shared_untyped(
        this: *mut Self,
        chunk: *mut MemoryChunk,
        page: *mut MutablePage,
        slot: CompressedMaybeObjectSlot,
    ) {
        let object = slot.deref();
        let mut heap_object = TaggedHeapObject::new();
        if object.base.get_heap_object_with_result(&raw mut heap_object)
            && HeapLayout::in_writable_shared_space(heap_object)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                3,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(page, MemoryChunk::offset(chunk, slot.base.address()));
        }
    }

    #[inline]
    pub unsafe fn check_old_to_new_slot_for_shared_typed(
        this: *mut Self,
        chunk: *mut MemoryChunk,
        page: *mut MutablePage,
        slot_type: SlotType,
        slot_address: usize,
        new_target: TaggedMaybeObject,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if new_target.base.get_heap_object_with_result(&raw mut heap_object)
            && HeapLayout::in_writable_shared_space(heap_object)
        {
            let offset = MemoryChunk::offset(chunk, slot_address);
            let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(page)));
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed::<3>(
                page,
                slot_type,
                offset as u32,
            );
        }
    }

    /// Returns true if the object is a large young object, and false otherwise.
    pub unsafe fn promote_if_large_object(this: *mut Self, object: TaggedHeapObject) -> bool {
        let map = HeapObject::map(object.arrow());
        Self::handle_large_object(
            this,
            map,
            object,
            HeapObject::safe_size_from_map(object.arrow(), map),
            Map::object_fields_from(Map::visitor_id(map.arrow())),
        )
    }

    pub unsafe fn pin_and_push_object(
        this: *mut Self,
        metadata: *mut MutablePage,
        object: TaggedHeapObject,
        map_word: MapWord,
    ) {
        let map = map_word.to_map();
        let object_size = HeapObject::safe_size_from_map(object.arrow(), map);
        HeapObject::set_map_word_forwarded(object.arrow(), object, RELAXED_STORE);
        if BasePage::will_be_promoted(metadata as *const BasePage) {
            Self::push_pinned_promoted_object(this, object, map, object_size);
        } else {
            Self::push_pinned_object(this, object, map, object_size);
        }
    }

    pub unsafe fn push_pinned_object(
        this: *mut Self,
        object: TaggedHeapObject,
        map: Tagged<Map>,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) {
        WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
            &raw mut (*this).local_copied_list,
            ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).copied_size = (*this)
            .copied_size
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size) as usize);
    }

    pub unsafe fn push_pinned_promoted_object(
        this: *mut Self,
        object: TaggedHeapObject,
        map: Tagged<Map>,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) {
        WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
            &raw mut (*this).local_promoted_list,
            ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).promoted_size = (*this)
            .promoted_size
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value(&raw mut object_size) as usize);
    }
}

impl RootScavengeVisitor {
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::scavenge_pointer(this, p);
    }

    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Copy all HeapObject pointers in [start, end)
        let mut p = start;
        while p.base.lt(end.base) {
            Self::scavenge_pointer(this, p);
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    pub unsafe fn scavenge_pointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.deref();
        if HeapLayout::in_young_generation(object) {
            Scavenger::scavenge_object::<FullHeapObjectSlot>(
                (*this).scavenger,
                FullHeapObjectSlot::from_slot_base::<FullObjectSlot>(p.base),
                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object),
            );
        }
    }

    pub unsafe fn construct(this: *mut Self, scavenger: *mut Scavenger) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const ROOT_SCAVENGE_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).scavenger = scavenger;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Scavenger::publish((*this).scavenger);
        RootVisitor::destroy(this as *mut RootVisitor);
    }
}
