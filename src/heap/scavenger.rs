// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/scavenger.cc, src/heap/scavenger.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_internal::{ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, MB};
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicMainThreadState, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl,
    atomic,
};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::{function_2, function_7, function_9};
use crate::lib::hash_table::{HashNodeUsizePair, __hash_iterator};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_50_VALUE, SOURCE_LOCATION_IMPL_535_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::unordered_map::{
    UnorderedMapI32FlatHashSet, UnorderedMapMap, UnorderedMapUsizePair, __hash_map_iterator, eq, eq_hash_const_iterator,
};
use crate::lib::utility::pair;
use crate::lib::vector::{
    PinnedObjects, VectorHeapObjectTagged, VectorParallelWorkItem, VectorScavenger, VectorUsizePairUsize, vector,
};
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    AccessMode, AllocationSpace, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, CompactionSpaceKind, GarbageCollector,
    HeapObjectReferenceType, INT64_SIZE, RELAXED_LOAD, RELAXED_STORE, TAGGED_SIZE, ThreadKind, TrustedPointerMode,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::lib::memory::{
    make_unique_job_task, make_unique_scavenger, make_unique_with_args_scavenger_job_task,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, SlotCallbackResult};
use crate::src::heap::base::worklist::{SegmentBase, Worklist, WorklistLocal, WorklistSegment};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitorBase;
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::FreeMode;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{
    ClearStaleLeftTrimmedPointerVisitor, Heap, IterateRootsMode, SkipRoot, StackScanMode, WeakObjectRetainer,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    HeapVisitor, IterateBody, IterateBodyExternalPointerSlotInvalidator, MaybeObjectSize, NewSpaceVisitor,
    UsePrecomputedObjectSize, VisitMapPointerIfNeeded,
};
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::SemiSpaceNewSpace;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldSpace, PagedSpaceBase};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::{PossiblyEmptyBuckets, RemovedBuckets, SlotType};
use crate::src::heap::zapping::{should_zap_garbage, zap_block, zap_value};
use crate::src::init::v8::V8;
use crate::src::objects::casting::{cast, gc_safe_cast, sbx_cast_ptr, unchecked_cast_heap_object};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, RemoveUnregisterTokenMode, WeakCell};
use crate::src::objects::map::{Map, ObjectFields, VisitorId};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{
    update_heap_object_reference_slot_compressed_heap_object_slot,
    update_heap_object_reference_slot_full_heap_object_slot,
};
use crate::src::objects::objects::{Object, VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::objects_body_descriptors::{JSWeakRefBodyDescriptor, VisitExternalPointer, WeakCellBodyDescriptor};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullHeapObjectSlot, FullMaybeObjectSlot, FullObjectSlot, SLOT_DATA_SIZE_U32,
    SLOT_DATA_SIZE_USIZE, TrustedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, String, ThinString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{HeapObjectReference, MaybeObject};
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::compactible_external_entity_table::EvacuateMarkMode;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::{TimedScope, print_isolate};
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::value_type::ValueTypeBase;
use crate::src::wasm::wasm_objects::{WasmArray, WasmStruct};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_2};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::base_space::BaseSpace, src::heap::slot_set::TypedSlots,
    src::objects::heap_object::is_ephemeron_hash_table,
    src::objects::heap_object::is_js_finalization_registry_heap_object,
};

/// Remove this crashkey after chromium:1010312 is fixed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFullHeapCrashKey {
    pub active: bool,
}

impl rt::Destroy for ScopedFullHeapCrashKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedFullHeapCrashKey) { ScopedFullHeapCrashKey::destroy(&*this) }
}

/// A semi-space copying garbage collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector {
    pub heap: Ptr<Heap>,
    pub quarantined_page_sweeper: unique_ptr<QuarantinedPageSweeper, default_delete<QuarantinedPageSweeper>>,
    /// Size of the objects that survived the last scavenge without large objects.
    pub last_survived_size: usize,
    /// How evenly the tasks have shared the objects of the last large scavenges.
    pub task_balance: f64,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectAge {
    Old,
    Young,
}

pub unsafe fn add_to_remembered_set<const TYPE: u32>(heap: Ptr<Heap>, host: TaggedHeapObject, slot: usize) {
    let chunk = MemoryChunk::from_heap_object_heap_object(host);
    let page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(chunk.metadata_with_isolate_mut(heap.isolate()));
    RememberedSet::<TYPE>::insert::<
        { AccessMode::ATOMIC as i32 },
        { BasicSlotSetAccessMode::ATOMIC as u8 },
        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
    >(page, (*chunk).offset(slot));
}

pub unsafe fn add_to_remembered_set_raw<const TYPE: u32>(p0: *const Heap, p1: TaggedHeapObject, p2: usize) {
    add_to_remembered_set::<TYPE>(Ptr::new(p0), p1, p2)
}

pub unsafe fn heap_object_will_be_old(heap: Ptr<Heap>, object: TaggedHeapObject) -> bool {
    if !HeapLayout::in_young_generation_heap_object(object) {
        return true;
    }
    if HeapLayout::in_any_large_space(object) {
        return true;
    }
    if HeapLayout::is_self_forwarded(object)
        && BasePage::from_heap_object_isolate(heap.isolate(), object).will_be_promoted()
    {
        rt::dcheck!(Heap::in_from_page_heap_object(object));
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn is_unscavenged_heap_object(object: TaggedObject) -> bool {
    Heap::in_from_page(object)
        && !cast::<HeapObject, Object, _, TaggedHeapObject>(object).map_word(RELAXED_LOAD).is_forwarding_address()
}

pub unsafe fn is_unscavenged_heap_object_slot(heap: Ptr<Heap>, p: FullObjectSlot) -> bool {
    is_unscavenged_heap_object(p.deref())
}

pub unsafe fn is_unscavenged_heap_object_slot_plain(p0: *mut Heap, p1: usize) -> bool {
    is_unscavenged_heap_object_slot(Ptr::new(p0), rt::same_bytes(p1))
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
    pub heap: Ptr<Heap>,
}

rt::derives!(ScavengerWeakObjectsProcessorRetainer, base: WeakObjectRetainer);

impl ScavengerWeakObjectsProcessorRetainer {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        let mut this = Self { base: WeakObjectRetainer::new(), heap };
        this.vptr = Ptr::new(rt::table!(SCAVENGER_WEAK_OBJECTS_PROCESSOR_RETAINER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn retain_as(&self, object: TaggedObject) -> TaggedObject {
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        if is_unscavenged_heap_object(TaggedObject::from_tagged_impl(heap_object.base)) {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        if !Heap::in_from_page_heap_object(heap_object) {
            rt::dcheck!(!heap_object.arrow().map_word(RELAXED_LOAD).is_forwarding_address());
            return object;
        }
        let map_word = heap_object.map_word(RELAXED_LOAD);
        rt::dcheck!(map_word.is_forwarding_address());
        let retained_as = map_word.to_forwarding_address(heap_object);
        rt::dcheck!(is_js_finalization_registry_heap_object(retained_as));
        TaggedObject::from_tagged_impl(retained_as.base)
    }

    #[inline]
    pub unsafe fn should_record_slots(&self) -> bool { true }

    #[inline]
    pub unsafe fn record_slot(&self, host: TaggedHeapObject, slot: CompressedObjectSlot, object: TaggedHeapObject) {
        rt::dcheck!(is_js_finalization_registry_heap_object(host));
        rt::dcheck!(is_js_finalization_registry_heap_object(object));
        // `JSFinalizationRegistry` objects are generally long living and thus are
        // unlikely to be young.
        if heap_object_will_be_old(self.heap, host) && !heap_object_will_be_old(self.heap, object) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(self.heap, host, slot.address());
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
    pub unsafe fn process(
        heap: Ptr<Heap>,
        js_weak_refs: Ptr<Worklist<Tagged<JSWeakRef>, 64>>,
        weak_cells: Ptr<Worklist<Tagged<WeakCell>, 64>>,
    ) {
        let mut weak_object_retainer = ScavengerWeakObjectsProcessorRetainer::new(heap);
        // Iterate the weak list of dirty finalization registries. Dead registries
        // are dropped from the list, and addresses of live scavenged registries are
        // updated.
        heap.process_dirty_js_finalization_registries(weak_object_retainer.p().cast());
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
    pub unsafe fn destroy(&self) { WeakObjectRetainer::destroy(self); }
}

pub static SCAVENGER_WEAK_OBJECTS_PROCESSOR_RETAINER_VTABLE: rt::Const<(
    rt::VTable<ScavengerWeakObjectsProcessorRetainerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScavengerWeakObjectsProcessorRetainerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        retain_as: |p0, p1| unsafe { (*p0).retain_as(rt::same_bytes(p1)) },
        should_record_slots: |p0| unsafe { (*p0).should_record_slots() },
        record_slot: |p0, p1, p2, p3| unsafe {
            (*p0).record_slot(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
    },
},));

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn process_field(
        heap: Ptr<Heap>,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        dead_callback: impl Fn(TaggedHeapObject, TaggedHeapObject) + Copy,
    ) {
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(slot.load());
        // DCHECK(!Heap::in_from_page(host));
        if Heap::in_from_page_heap_object(object) {
            // DCHECK(!IsUndefined(object));
            if is_unscavenged_heap_object(TaggedObject::from_tagged_impl(object.base)) {
                // DCHECK(Object::can_be_held_weakly(object));
                // The object is dead.
                dead_callback(host, object);
            } else {
                // The object is alive.
                let map_word = object.map_word(RELAXED_LOAD);
                // DCHECK(map_word.is_forwarding_address());
                let new_object = map_word.to_forwarding_address(object);
                // DCHECK(!Heap::in_from_page(new_object));
                // `host` is younger than `object`, but in rare cases
                // `host` could be promoted to old gen while `object` remains in
                // young gen. For such cases a write barrier is needed to update the
                // old-to-new remembered set.
                // DCHECK(!HeapLayout::in_writable_shared_space(new_object));
                slot.store(TaggedObject::from_tagged_impl(new_object.base));
                if heap_object_will_be_old(heap, host) {
                    if !heap_object_will_be_old(heap, new_object) {
                        add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(heap, host, slot.address());
                    } else if HeapLayout::in_writable_shared_space(new_object) {
                        add_to_remembered_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(
                            heap,
                            host,
                            slot.address(),
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn process_js_weak_refs(heap: Ptr<Heap>, js_weak_refs: Ptr<Worklist<Tagged<JSWeakRef>, 64>>) {
        let on_dead_target_callback = move |host: TaggedHeapObject, _: TaggedHeapObject| {
            cast::<JSWeakRef, HeapObject, _, Tagged<JSWeakRef>>(host).set_target(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(heap.isolate()).undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        };
        rt::scoped!(WorklistLocal<Tagged<JSWeakRef>, 64>, local_js_weak_refs = WorklistLocal::new(js_weak_refs));
        let mut js_weak_ref = <Tagged<JSWeakRef>>::new();
        while local_js_weak_refs.pop(js_weak_ref.p()) {
            Self::process_field(
                heap,
                js_weak_ref.base,
                CompressedObjectSlot::from_tagged_impl(js_weak_ref.target.p().cast()),
                on_dead_target_callback,
            );
        }
    }

    #[inline]
    pub unsafe fn process_weak_cells(heap: Ptr<Heap>, weak_cells: Ptr<Worklist<Tagged<WeakCell>, 64>>) {
        let on_slot_updated_callback = ProcessWeakCellsClosure { heap };
        let on_dead_target_callback = move |host: TaggedHeapObject, _: TaggedHeapObject| {
            let mut weak_cell = cast::<WeakCell, HeapObject, _, Tagged<WeakCell>>(host);
            // The WeakCell is liove but its value is dead. WeakCell retains the
            // JSFinalizationRegistry, so it's also guaranteed to be live.
            let finalization_registry =
                cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
                    weak_cell.finalization_registry(),
                );
            if !finalization_registry.scheduled_for_cleanup() {
                rt::object!(function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>, t = function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct::<ProcessWeakCellsClosure>(on_slot_updated_callback));
                heap.enqueue_dirty_js_finalization_registry(
                    finalization_registry,
                    t,
                    WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                );
            }
            // We're modifying the pointers in WeakCell and JSFinalizationRegistry
            // during GC; thus we need to record the slots it writes. The normal
            // write barrier is not enough, since it's disabled before GC.
            weak_cell.nullify_process_weak_cells_closure(heap.isolate(), on_slot_updated_callback);
            // DCHECK(finalization_registry->needs_cleanup());
            // DCHECK(finalization_registry->scheduled_for_cleanup());
        };
        let on_dead_unregister_token_callback =
            move |host: TaggedHeapObject, dead_unregister_token: TaggedHeapObject| {
                let mut weak_cell = cast::<WeakCell, HeapObject, _, Tagged<WeakCell>>(host);
                // The unregister token is dead. Remove any corresponding entries in
                // the key map. Multiple WeakCell with the same token will have all
                // their unregister_token field set to undefined when processing the
                // first WeakCell. Like above, we're modifying pointers during GC, so
                // record the slots.
                let finalization_registry =
                    cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
                        weak_cell.finalization_registry(),
                    );
                finalization_registry.remove_unregister_token_process_weak_cells_closure(
                    dead_unregister_token,
                    heap.isolate(),
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
                    on_slot_updated_callback,
                    WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                );
            };
        rt::scoped!(WorklistLocal<Tagged<WeakCell>, 64>, local_weak_cells = WorklistLocal::new(weak_cells));
        let mut weak_cell = <Tagged<WeakCell>>::new();
        while local_weak_cells.pop(weak_cell.p()) {
            Self::process_field(
                heap,
                weak_cell.base,
                CompressedObjectSlot::from_tagged_impl(weak_cell.target.p().cast()),
                on_dead_target_callback,
            );
            Self::process_field(
                heap,
                weak_cell.base,
                CompressedObjectSlot::from_tagged_impl(weak_cell.unregister_token.p().cast()),
                on_dead_unregister_token_callback,
            );
        }
        heap.post_finalization_registry_cleanup_task_if_needed();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessWeakCellsClosure {
    pub heap: Ptr<Heap>,
}

impl ProcessWeakCellsClosure {
    #[inline]
    pub unsafe fn call(&self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) {
        rt::dcheck!(!is_unscavenged_heap_object(TaggedObject::from_tagged_impl(target.base)));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(target));
        if heap_object_will_be_old(self.heap, object) && !heap_object_will_be_old(self.heap, target) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(self.heap, object, slot.address());
        }
    }
}

/// Knows whether any of the parallel tasks of a scavenge lacks work. All of this
/// is only a hint: the job makes sure that no work is left behind.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerTasks {
    pub max_tasks: usize,
    pub running: atomic<usize, __atomic_base<usize>>,
    pub waiting: atomic<usize, __atomic_base<usize>>,
}

impl ScavengerTasks {
    #[inline]
    pub unsafe fn new(max_tasks: usize) -> Self {
        Self { max_tasks, running: atomic::from_value(0), waiting: atomic::from_value(0) }
    }

    #[inline]
    pub unsafe fn max_tasks(&self) -> usize { self.max_tasks }

    #[inline]
    pub unsafe fn enter(&self) { self.running.fetch_add(1, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn leave(&self) { self.running.fetch_sub(1, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn all_entered(&self) -> bool { self.running.load(MEMORY_ORDER_RELAXED) >= self.max_tasks }

    #[inline]
    pub unsafe fn anyone_needs_work(&self) -> bool {
        self.waiting.load(MEMORY_ORDER_RELAXED) > 0 || !self.all_entered()
    }

    pub unsafe fn anyone_needs_work_raw(p0: *const Self) -> bool { (*p0).anyone_needs_work() }

    /// Waits for a short time until `has_work` returns true. Returns false if there
    /// is probably no work to come.
    #[inline]
    pub unsafe fn wait_for_work(&self, has_work: impl Fn() -> bool + Copy) -> bool {
        self.waiting.fetch_add(1, MEMORY_ORDER_RELAXED);
        let found = self.spin_until(has_work);
        self.waiting.fetch_sub(1, MEMORY_ORDER_RELAXED);
        found
    }

    /// As long as other tasks are busy, they find new objects all the time. Leaving
    /// the job and waking a thread again takes about this long, too.
    pub const MAX_WAIT: TimeDelta = TimeDelta { delta: 50 };

    #[inline]
    pub unsafe fn spin_until(&self, has_work: impl Fn() -> bool + Copy) -> bool {
        let end = TimeTicks::now().add(Self::MAX_WAIT);
        loop {
            for _ in 0..ROUNDS_PER_LOOK_AT_CLOCK {
                if has_work() {
                    return true;
                }
                if self.waiting.load(MEMORY_ORDER_RELAXED) >= self.running.load(MEMORY_ORDER_RELAXED) {
                    // Nobody is left who could find new objects.
                    return false;
                }
                rt::pause();
            }
            if !lt_strong_ordering_2(TimeTicks::now().cmp(end.base), CmpUnspecifiedParam { _empty: 0 }) {
                break;
            }
        }
        false
    }
}

pub const ROUNDS_PER_LOOK_AT_CLOCK: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger {
    pub heap: Ptr<Heap>,
    pub local_empty_chunks: WorklistLocal<Ptr<MutablePage>, 64>,
    pub local_copied_list: WorklistLocal<ScavengedObjectListEntry, 256>,
    pub local_promoted_list: WorklistLocal<ScavengedObjectListEntry, 256>,
    pub local_ephemeron_table_list: WorklistLocal<Tagged<EphemeronHashTable>, 128>,
    pub local_js_weak_refs_list: WorklistLocal<Tagged<JSWeakRef>, 64>,
    pub local_weak_cells_list: WorklistLocal<Tagged<WeakCell>, 64>,
    pub local_ephemeron_remembered_set: UnorderedMapI32FlatHashSet,
    pub local_surviving_new_large_objects: UnorderedMapMap,
    /// The object that was copied or promoted last if it has not been visited yet,
    /// and the list that it belongs to. Without such an object, the list is null.
    pub last_object: ScavengedObjectListEntry,
    pub last_object_list: Ptr<WorklistLocal<ScavengedObjectListEntry, 256>>,
    /// The number of visits that wait on the stack, and how many may do so. Without
    /// start_processing(), all objects go to the lists.
    pub nesting: i32,
    pub max_nesting: i32,
    pub objects_since_interrupt: usize,
    pub delegate: Ptr<JobDelegate>,
    pub tasks: Ptr<ScavengerTasks>,
    pub copied_size: usize,
    pub promoted_size: usize,
    pub allocator: EvacuationAllocator,
    pub rng: optional_3<RandomNumberGenerator>,
    /// For port/src/heap/scavenger.rs.
    pub state: [usize; 96],
    pub is_logging: bool,
    pub shared_string_table: bool,
    pub mark_shared_heap: bool,
    pub shortcut_strings: bool,
    pub should_handle_weak_objects_weakly: bool,
    pub promote_all_young_objects: bool,
}

impl Scavenger {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.allocator.destroy();
        self.local_surviving_new_large_objects.destroy_2();
        self.local_ephemeron_remembered_set.destroy();
        self.local_weak_cells_list.destroy();
        self.local_js_weak_refs_list.destroy();
        self.local_ephemeron_table_list.destroy();
        self.local_promoted_list.destroy();
        self.local_copied_list.destroy();
        self.local_empty_chunks.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengedObjectListEntry {
    pub heap_object: TaggedHeapObject,
    pub map: Tagged<Map>,
    pub size: SafeHeapObjectSize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromotionHeapChoice {
    PromoteIntoLocalHeap,
    PromoteIntoSharedHeap,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllowShortcutCandidate {
    Yes,
    No,
}

impl ScavengedObjectListEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { heap_object: TaggedHeapObject::new(), map: Tagged::new(), size: rt::zeroed!(SafeHeapObjectSize) }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().heap_object = other.heap_object;
        self.m().map = other.map;
        self.m().size = other.size;
        self.p()
    }
}

impl Scavenger {
    #[inline]
    pub unsafe fn bytes_copied(&self) -> usize { self.copied_size }

    #[inline]
    pub unsafe fn bytes_promoted(&self) -> usize { self.promoted_size }

    #[inline]
    pub unsafe fn promote_all_young_objects(&self) -> bool { self.promote_all_young_objects }
}

impl PromotionHeapChoice {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::PromoteIntoSharedHeap as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Scavenger {
    /// Number of objects to process before interrupting for potentially sharing
    /// work with other tasks.
    pub const INTERRUPT_THRESHOLD: usize = 128;

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    /// Objects are visited depth first: before another object with pointers is
    /// copied, everything behind the last one is. So objects lie in memory in the
    /// order in which programs walk through them, from the first to the last slot.
    /// Often that is also the order in which they were allocated, and then the
    /// scavenger itself reads from space in order.
    ///
    /// While the objects behind a slot are visited, the visit of the object with
    /// this slot waits on the stack. If more than MAX_NESTING visits wait, objects
    /// go to the lists. The object behind the last slot is visited in a loop, so
    /// long linked lists don't need any stack.
    pub const MAX_NESTING: i32 = 16;

    /// Called for each object with pointers when it was copied or promoted, after
    /// finish_last_object().
    #[inline(always)]
    pub unsafe fn set_last_object(
        &self,
        entry: Ptr<ScavengedObjectListEntry>,
        list: Ptr<WorklistLocal<ScavengedObjectListEntry, 256>>,
    ) {
        rt::dcheck!(self.last_object_list.is_null());
        self.m().last_object = *entry;
        self.m().last_object_list = list;
    }

    /// Called before the next object with pointers is copied.
    #[inline(always)]
    pub unsafe fn finish_last_object(&self) {
        if self.last_object_list.is_null() {
            return;
        }
        if self.nesting < self.max_nesting {
            self.visit_last_object();
        } else {
            self.push_last_object();
        }
    }

    #[inline(always)]
    pub unsafe fn should_handle_weak_objects_weakly(&self) -> bool { self.should_handle_weak_objects_weakly }
}

impl rt::Destroy for Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scavenger) { Scavenger::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase<ConcreteVisitor, const EXPECTED_OBJECT_AGE: i32> {
    pub base: NewSpaceVisitor<ConcreteVisitor>,
    pub scavenger: Ptr<Scavenger>,
    pub _of: PhantomData<ConcreteVisitor>,
}

rt::derives!([ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32] ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>, base: NewSpaceVisitor<ConcreteVisitor>);

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32>
    ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>
{
    #[inline]
    pub unsafe fn destroy(&self) { NewSpaceVisitor::<ConcreteVisitor>::destroy(self); }

    #[inline(always)]
    pub unsafe fn use_precomputed_object_size() -> bool { true }

    #[inline(always)]
    pub unsafe fn visit_pointers(&self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot)
    where
        Self: VisitPointersImpl,
    {
        <Self as VisitPointersImpl>::visit_pointers_impl(self, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        Self: VisitPointersImplCompressedMaybeObjectSlot,
    {
        <Self as VisitPointersImplCompressedMaybeObjectSlot>::visit_pointers_impl(self, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_custom_weak_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        Self: VisitPointersImpl,
    {
        if self.scavenger.should_handle_weak_objects_weakly() {
            // DCHECK(is_js_weak_ref(host) || is_weak_cell(host) || is_js_finalization_registry(host));
            return;
        }
        // Strongify the weak pointers.
        <Self as VisitPointersImpl>::visit_pointers_impl(self, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_js_weak_ref(
        &self,
        map: Tagged<Map>,
        object: Tagged<JSWeakRef>,
        maybe_size: MaybeObjectSize,
    ) -> usize
    where
        Scavenger: ShouldRecordWeakObject<EXPECTED_OBJECT_AGE>,
        HeapVisitor<ConcreteVisitor>: VisitMapPointerIfNeeded<{ VisitorId::VisitJSObject as u32 }>,
        JSWeakRefBodyDescriptor: IterateBodyExternalPointerSlotInvalidator<ConcreteVisitor>,
    {
        self.scavenger.record_js_weak_ref_if_needed::<EXPECTED_OBJECT_AGE>(object);
        HeapVisitor::<ConcreteVisitor>::visit_js_weak_ref_2::<
            ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>,
        >(self, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn visit_weak_cell(
        &self,
        map: Tagged<Map>,
        object: Tagged<WeakCell>,
        maybe_size: MaybeObjectSize,
    ) -> usize
    where
        Scavenger: ShouldRecordWeakObject<EXPECTED_OBJECT_AGE>,
        HeapVisitor<ConcreteVisitor>: VisitMapPointerIfNeeded<{ VisitorId::VisitWeakCell as u32 }>,
        WeakCellBodyDescriptor: IterateBody<ConcreteVisitor, 0, 0>,
    {
        self.scavenger.record_weak_cell_if_needed::<EXPECTED_OBJECT_AGE>(object);
        HeapVisitor::<ConcreteVisitor>::visit_weak_cell_2::<
            ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>,
        >(self, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn cast<T: Copy>(object: TaggedHeapObject, heap: Ptr<Heap>) -> Tagged<T> {
        gc_safe_cast(TaggedObject::from_tagged_impl(object.base), heap)
    }
}

impl ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> {
    #[inline]
    pub unsafe fn new(scavenger: Ptr<Scavenger>) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::from_scavenger_copied_object_visitor(
                scavenger.heap().isolate(),
            ),
            scavenger,
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().is_empty());
        // DCHECK(!is_shared_external_pointer_type(slot.tag_range()));
        // DCHECK_IMPLIES(kExpectedObjectAge == ObjectAge::Young, HeapLayout::in_young_generation(host));
        let handle = slot.relaxed_load_handle();
        let heap = self.scavenger.heap();
        let table = heap.isolate().external_pointer_table();
        // For survivor objects, mark their EPT entries when they are
        // copied. Scavenger then sweeps the young EPT space at the end of
        // collection, reclaiming unmarked EPT entries.
        table.mark(heap.young_external_pointer_space(), handle, slot.address(), slot.tag_range());
        let array_buffer_extension: Ptr<ArrayBufferExtension> =
            if slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                Ptr::new(table.get(handle, CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
                    as *mut ArrayBufferExtension)
            } else {
                Ptr::null()
            };
        if !array_buffer_extension.is_null() {
            array_buffer_extension.young_mark();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            'next: {
                let optional_object = self.get_object_filter_read_only_and_smi_fast(slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(*optional_object.deref());
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.get_heap_object_with_result_weak(heap_object.p()) {
                    self.p().cast::<ScavengerCopiedObjectVisitor>().handle_slot(
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            'next: {
                let optional_object = self.get_object_filter_read_only_and_smi_fast_compressed_object_slot(slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional_object.deref();
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.get_heap_object_with_result_strong(heap_object.p()) {
                    self.p().cast::<ScavengerCopiedObjectVisitor>().handle_slot(
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }
}

impl ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> {
    #[inline]
    pub unsafe fn new(scavenger: Ptr<Scavenger>) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::from_scavenger_promoted_object_visitor(
                scavenger.heap().isolate(),
            ),
            scavenger,
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().is_empty());
        // DCHECK(!is_shared_external_pointer_type(slot.tag_range()));
        // DCHECK_IMPLIES(kExpectedObjectAge == ObjectAge::Young, HeapLayout::in_young_generation(host));
        let mut handle = slot.relaxed_load_handle();
        let heap = self.scavenger.heap();
        let table = heap.isolate().external_pointer_table();
        // When promoting, we evacuate the entry from new to old space.
        // Entries in the young EPT space are allocated unmarked and Scavenger
        // never runs during incremental marking, so the entry must be unmarked.
        handle = table.evacuate(
            heap.young_external_pointer_space(),
            heap.old_external_pointer_space(),
            handle,
            slot.address(),
            EvacuateMarkMode::LeaveUnmarked,
            slot.tag_range(),
        );
        let array_buffer_extension: Ptr<ArrayBufferExtension> =
            if slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                Ptr::new(table.get(handle, CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
                    as *mut ArrayBufferExtension)
            } else {
                Ptr::null()
            };
        if !array_buffer_extension.is_null() {
            array_buffer_extension.young_mark_promoted();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            'next: {
                let optional_object = self.get_object_filter_read_only_and_smi_fast(slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(*optional_object.deref());
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.get_heap_object_with_result_weak(heap_object.p()) {
                    self.p().cast::<ScavengerPromotedObjectVisitor>().handle_slot(
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.lt(end.base) {
            'next: {
                let optional_object = self.get_object_filter_read_only_and_smi_fast_compressed_object_slot(slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional_object.deref();
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.get_heap_object_with_result_strong(heap_object.p()) {
                    self.p().cast::<ScavengerPromotedObjectVisitor>().handle_slot(
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBaseVtable<ConcreteVisitor, const EXPECTED_OBJECT_AGE: i32> {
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
    pub _of: PhantomData<ConcreteVisitor>,
}

pub static SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBaseVtable<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScavengerObjectVisitorBaseVtable::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)
                .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)
                .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)
                .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>).visit_map_pointer(rt::same_bytes(p1))
        },
        _of: PhantomData,
    },
},));

pub static SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBaseVtable<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScavengerObjectVisitorBaseVtable::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe {
            Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>).visit_map_pointer(rt::same_bytes(p1))
        },
        _of: PhantomData,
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

pub trait VisitPointersImpl: Sized {
    unsafe fn visit_pointers_impl(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    );
}

pub trait VisitPointersImplCompressedMaybeObjectSlot: Sized {
    unsafe fn visit_pointers_impl(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    );
}

rt::forward!(ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> as VisitExternalPointer: visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) = Self::visit_external_pointer);
rt::forward!(ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> as VisitExternalPointer: visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) = Self::visit_external_pointer);
rt::forward!(ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> as VisitPointersImplCompressedMaybeObjectSlot: visit_pointers_impl(&self, host: TaggedHeapObject, start: CompressedMaybeObjectSlot, end: CompressedMaybeObjectSlot) = Self::visit_pointers_impl_compressed_maybe_object_slot);
rt::forward!(ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> as VisitPointersImpl: visit_pointers_impl(&self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot) = Self::visit_pointers_impl_compressed_object_slot);
rt::forward!(ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> as VisitPointersImplCompressedMaybeObjectSlot: visit_pointers_impl(&self, host: TaggedHeapObject, start: CompressedMaybeObjectSlot, end: CompressedMaybeObjectSlot) = Self::visit_pointers_impl_compressed_maybe_object_slot);
rt::forward!(ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> as VisitPointersImpl: visit_pointers_impl(&self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot) = Self::visit_pointers_impl_compressed_object_slot);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitor {
    pub base: ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
}

rt::derives!(ScavengerCopiedObjectVisitor, base: ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);

impl ScavengerCopiedObjectVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ScavengerObjectVisitorBase::<Self, { ObjectAge::Young as i32 }>::destroy(self); }

    #[inline]
    pub unsafe fn new(scavenger: Ptr<Scavenger>) -> Self {
        let mut this = Self { base: ScavengerObjectVisitorBase::<Self, { ObjectAge::Young as i32 }>::new(scavenger) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE));
        this
    }

    pub unsafe fn new_raw(p0: *mut Scavenger) -> Self { Self::new(Ptr::new(p0)) }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        &self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with the scavenger, so it can take care of the weak keys
        // later. This allows to only iterate the tables' values, which are treated
        // as strong independently of whether the key is live.
        self.scavenger.add_ephemeron_hash_table(table);
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let value_slot = table
                .raw_field_of_element_at(
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i) as u32,
                );
            self.visit_pointer(table.base, value_slot);
            begin.inc();
        }
        *Ptr::to(&mut table.safe_size_from_map(map)).value_move() as usize
    }

    #[inline(always)]
    pub unsafe fn handle_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // DCHECK(!heap_object_will_be_old(scavenger->heap, host));
        if HeapLayout::in_young_generation_heap_object(heap_object) {
            Scavenger::scavenge_object_compressed_heap_object_slot(self.scavenger.raw(), slot, heap_object);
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

impl rt::Destroy for ScavengerCopiedObjectVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScavengerCopiedObjectVisitor) { ScavengerCopiedObjectVisitor::destroy(&*this) }
}

pub static SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<ScavengerCopiedObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScavengerCopiedObjectVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                )
                .visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                )
                .visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)
                    .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                )
                .visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)
                    .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)
                    .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                )
                .visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>).visit_map_pointer(rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitor {
    pub base: ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
}

rt::derives!(ScavengerPromotedObjectVisitor, base: ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl ScavengerPromotedObjectVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ScavengerObjectVisitorBase::<Self, { ObjectAge::Old as i32 }>::destroy(self); }

    #[inline]
    pub unsafe fn new(scavenger: Ptr<Scavenger>) -> Self {
        let mut this = Self { base: ScavengerObjectVisitorBase::<Self, { ObjectAge::Old as i32 }>::new(scavenger) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE));
        this
    }

    pub unsafe fn new_raw(p0: *mut Scavenger) -> Self { Self::new(Ptr::new(p0)) }

    #[inline(always)]
    pub unsafe fn visit_ephemeron(
        &self,
        obj: TaggedHeapObject,
        entry: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        rt::dcheck!(HeapLayout::is_self_forwarded(obj) || is_ephemeron_hash_table(obj));
        self.visit_pointer(obj, value);
        if HeapLayout::in_young_generation(key.deref()) {
            // We cannot check the map here, as it might be a large object.
            self.scavenger.remember_promoted_ephemeron(unchecked_cast_heap_object(obj), entry);
        } else {
            self.visit_pointer(obj, key);
        }
    }

    #[inline(always)]
    pub unsafe fn handle_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        mut target: TaggedHeapObject,
    ) {
        // DCHECK(heap_object_will_be_old(scavenger->heap, host));
        if Heap::in_from_page_heap_object(target) {
            let result = Scavenger::scavenge_object_compressed_heap_object_slot(self.scavenger.raw(), slot, target);
            slot.deref().get_heap_object_with_result_weak(target.p());
            // DCHECK(success);
            // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
            if matches!(result, SlotCallbackResult::KEEP_SLOT) {
                // DCHECK(!HeapLayout::in_writable_shared_space(target));
                // Sweeper is stopped during scavenge, so we can directly
                // insert into its remembered set here.
                add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(self.heap, host, slot.address());
                return;
            }
        }
        if HeapLayout::in_writable_shared_space(target) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(self.heap, host, slot.address());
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

impl rt::Destroy for ScavengerPromotedObjectVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScavengerPromotedObjectVisitor) { ScavengerPromotedObjectVisitor::destroy(&*this) }
}

pub static SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE: rt::Const<(rt::VTable<ScavengerPromotedObjectVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ScavengerPromotedObjectVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                )
                .visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                )
                .visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                    .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                )
                .visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_ephemeron(rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                    .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                    .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                )
                .visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)
                    .visit_map_pointer(rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask {
    pub base: JobTask,
    pub heap: Ptr<Heap>,
    pub scavengers: Ptr<VectorScavenger>,
    pub old_to_new_chunks: VectorParallelWorkItem,
    pub remaining_memory_chunks: atomic<usize, __atomic_base<usize>>,
    pub main_thread_state: AtomicMainThreadState,
    pub generator: IndexGenerator,
    pub tasks: ScavengerTasks,
    pub copied_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
    pub promoted_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
    pub trace_id: usize,
    pub estimate_concurrency: Ptr<atomic<usize, __atomic_base<usize>>>,
}

rt::derives!(ScavengerJobTask, base: JobTask);

impl ScavengerJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScavengerJobTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SCAVENGER_JOB_TASK_VTABLE));
        self.generator.destroy();
        self.old_to_new_chunks.destroy();
        JobTask::destroy(self);
    }
}

/// The workers start while the main thread still visits the roots.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MainThreadState {
    VisitsRoots,
    Joins,
    Joined,
}

impl ScavengerJobTask {
    /// Has to be called right before the main thread joins the job.
    #[inline]
    pub unsafe fn main_thread_joins(&self) {
        AtomicBaseFalse::<MainThreadState, __cxx_atomic_base_impl<MainThreadState>>::store(
            &self.main_thread_state,
            MainThreadState::Joins,
            MEMORY_ORDER_RELAXED,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTaskVtable {
    pub destroy: unsafe fn(*mut ScavengerJobTask),
    pub delete: unsafe fn(*mut ScavengerJobTask),
    pub run: unsafe fn(*mut ScavengerJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ScavengerJobTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static SCAVENGER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<ScavengerJobTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScavengerJobTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl ScavengerJobTask {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        scavengers: Ptr<VectorScavenger>,
        old_to_new_chunks: Ptr<VectorParallelWorkItem>,
        copied_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
        promoted_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
        estimate_concurrency: Ptr<atomic<usize, __atomic_base<usize>>>,
    ) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(SCAVENGER_JOB_TASK_VTABLE));
        self.m().heap = heap;
        self.m().scavengers = scavengers;
        self.m().old_to_new_chunks = VectorParallelWorkItem::new_move(old_to_new_chunks);
        self.m().remaining_memory_chunks =
            atomic::<usize, __atomic_base<usize>>::from_value(self.old_to_new_chunks.size());
        self.m().main_thread_state = AtomicMainThreadState::from_value(MainThreadState::VisitsRoots);
        self.generator.construct(self.old_to_new_chunks.size());
        self.m().tasks = ScavengerTasks::new(self.scavengers.size());
        self.m().copied_list = copied_list;
        self.m().promoted_list = promoted_list;
        self.m().trace_id = self.p().raw() as usize ^ self.heap.tracer().current_epoch() as usize;
        self.m().estimate_concurrency = estimate_concurrency;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // DCHECK_LT(delegate->get_task_id(), scavengers->size());
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        self.estimate_concurrency.fetch_add(1, MEMORY_ORDER_RELAXED);
        let scavenger = self.scavengers.index_mut(delegate.get_task_id() as usize).get();
        if delegate.is_joining_thread() {
            AtomicBaseFalse::<MainThreadState, __cxx_atomic_base_impl<MainThreadState>>::store(
                &self.main_thread_state,
                MainThreadState::Joined,
                MEMORY_ORDER_RELAXED,
            );
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PARALLEL);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL,
                ThreadKind::Main,
            ));
            self.process_items(delegate, scavenger);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
                ThreadKind::Background,
            ));
            self.process_items(delegate, scavenger);
        }
    }

    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        // We need to account for local segments held by worker_count in addition to
        // GlobalPoolSize() of copied_list, pinned_list and promoted_list.
        let mut wanted_num_workers = self
            .remaining_memory_chunks
            .load(MEMORY_ORDER_RELAXED)
            .max(worker_count.wrapping_add(self.copied_list.size()).wrapping_add(self.promoted_list.size()));
        let mut max_num_workers = self.scavengers.size();
        if !self.heap.should_use_background_threads() || self.heap.should_optimize_for_battery() {
            max_num_workers = 1;
        }
        match AtomicBaseFalse::<MainThreadState, __cxx_atomic_base_impl<MainThreadState>>::load(
            &self.main_thread_state,
            MEMORY_ORDER_RELAXED,
        ) {
            MainThreadState::VisitsRoots => {
                // One place is kept for the main thread. It would have to wait until a
                // worker is done if the workers had taken all of them.
                max_num_workers = max_num_workers.wrapping_sub(1);
            }
            MainThreadState::Joins => {
                // `worker_count` is without the main thread. It takes part even if the
                // lists are empty at the moment, as the workers are about to fill them.
                wanted_num_workers = wanted_num_workers.wrapping_add(1);
            }
            MainThreadState::Joined => {}
        }
        max_num_workers.min(wanted_num_workers)
    }

    pub unsafe fn process_items(&self, delegate: Ptr<JobDelegate>, scavenger: Ptr<Scavenger>) {
        let mut scavenging_time: f64 = 0.0;
        {
            let _scope = rt::scoped(TimedScope::new(scavenging_time.p()));
            let tasks: Ptr<ScavengerTasks> = if self.tasks.max_tasks() > 1 { self.tasks.p() } else { Ptr::null() };
            self.tasks.enter();
            scavenger.start_processing(delegate, tasks);
            self.concurrent_scavenge_pages(scavenger);
            loop {
                Scavenger::process(scavenger.raw());
                if !(!tasks.is_null()
                    && tasks.wait_for_work(move || !self.copied_list.is_empty() || !self.promoted_list.is_empty()))
                {
                    break;
                }
            }
            self.tasks.leave();
        }
        if V8_FLAGS.trace_parallel_scavenge.to_value() {
            print_isolate(
                self.heap.isolate().cast(),
                c"scavenge[%p]: time=%.2f copied=%zu promoted=%zu\n".p(),
                rt::va!(
                    self.p().cast::<rt::c_void>(),
                    scavenging_time,
                    scavenger.bytes_copied(),
                    scavenger.bytes_promoted()
                ),
            );
        }
    }

    pub unsafe fn concurrent_scavenge_pages(&self, scavenger: Ptr<Scavenger>) {
        while self.remaining_memory_chunks.load(MEMORY_ORDER_RELAXED) > 0 {
            let index = self.generator.get_next();
            if !index.to_bool() {
                return;
            }
            let mut i = *index.deref_mut();
            while i < self.old_to_new_chunks.size() {
                let work_item = self.old_to_new_chunks.index_mut(i);
                if !work_item.first.try_acquire() {
                    break;
                }
                Scavenger::scavenge_page(scavenger.raw(), work_item.second.raw());
                // Goes on with the objects that were found, while they are in the cache.
                // There are other pages for other tasks.
                Scavenger::process(scavenger.raw());
                if self.remaining_memory_chunks.fetch_sub(1, MEMORY_ORDER_RELAXED) <= 1 {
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
    pub size: SafeHeapObjectSize,
    pub metadata: Ptr<MutablePage>,
}

/// Quarantined pages must be swept before the next GC. If the next GC uses
/// conservative scanning and encounters a stale object left over from a
/// previous GC, this can result in memory corruptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeper {
    pub heap: Ptr<Heap>,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeperJobTask {
    pub base: JobTask,
    pub heap: Ptr<Heap>,
    pub trace_id: usize,
    pub should_zap: bool,
    pub pinned_objects: PinnedObjects,
    pub is_done: AtomicBool,
    pub pinned_object_per_page: UnorderedMapUsizePair,
    pub next_page_iterator: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizePair>>>,
}

rt::derives!(QuarantinedPageSweeperJobTask, base: JobTask);

impl QuarantinedPageSweeperJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<QuarantinedPageSweeperJobTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE));
        // DCHECK(is_done.load(std::memory_order_relaxed));
        // DCHECK(pinned_object_per_page.empty());
        // DCHECK(pinned_objects.empty());
        self.pinned_object_per_page.destroy();
        self.pinned_objects.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        (if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_done, MEMORY_ORDER_RELAXED) {
            0i32
        } else {
            1i32
        }) as usize
    }

    pub unsafe fn create_filler_free_space_handler_plain(p0: *mut Heap, p1: usize, p2: usize, p3: bool) {
        Self::create_filler_free_space_handler(Ptr::new(p0), p1, p2, p3)
    }

    pub unsafe fn add_to_free_list_free_space_handler_plain(p0: *mut Heap, p1: usize, p2: usize, p3: bool) {
        Self::add_to_free_list_free_space_handler(Ptr::new(p0), p1, p2, p3)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub unsafe fn new(heap: Ptr<Heap>) -> Self { Self { heap, job_handle: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.is_sweeping() {
            self.finish_sweeping();
        }
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[inline]
    // DCHECK_IMPLIES(job_handle, job_handle->is_valid());
    pub unsafe fn is_sweeping(&self) -> bool { !self.job_handle.get().is_null() }
}

#[cfg(not(feature = "libv8.so"))]
pub static QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<QuarantinedPageSweeperJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: QuarantinedPageSweeperJobTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

impl ScavengerCollector {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().quarantined_page_sweeper = make_unique::<
            _,
            unique_ptr<QuarantinedPageSweeper, default_delete<QuarantinedPageSweeper>>,
        >(QuarantinedPageSweeper::new(heap));
        self.m().last_survived_size = 0;
        self.m().task_balance = 1.0;
    }

    pub unsafe fn destroy(&self) { self.quarantined_page_sweeper.destroy::<(), (), (), ()>(); }
}

/// Helper class for updating weak global handles. There's no additional scavenge
/// processing required here as this phase runs after actual scavenge.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitor {
    pub base: RootVisitor,
}

rt::derives!(GlobalHandlesWeakRootsUpdatingVisitor, base: RootVisitor);

impl GlobalHandlesWeakRootsUpdatingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new() };
        this.vptr = Ptr::new(rt::table!(GLOBAL_HANDLES_WEAK_ROOTS_UPDATING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        self.update_pointer(p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            self.update_pointer(p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn update_pointer(&self, p: FullObjectSlot) {
        let object = p.deref();
        // DCHECK(!HasWeakHeapObjectTag(object));
        // The object may be in the old generation as global handles over
        // approximates the list of young nodes. This checks also bails out for
        // Smis.
        if !HeapLayout::in_young_generation(object) {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        // TODO(chromium:1336158): Turn the following CHECKs into DCHECKs after
        // flushing out potential issues.
        check!(Heap::in_from_page_heap_object(heap_object), c"Heap::InFromPage(heap_object)");
        let first_word = heap_object.map_word(RELAXED_LOAD);
        check!(first_word.is_forwarding_address(), c"first_word.IsForwardingAddress()");
        let dest = first_word.to_forwarding_address(heap_object);
        if heap_object.base.eq(dest.base) {
            rt::dcheck!(
                HeapLayout::in_any_large_space(heap_object)
                    || BasePage::from_heap_object_isolate(Isolate::Current(), heap_object).is_quarantined()
            );
            return;
        }
        update_heap_object_reference_slot_full_heap_object_slot(FullHeapObjectSlot::from_slot_base(p.base), dest);
        // The destination object should be in the "to" space. However, it could
        // also be a large string if the original object was a shortcut candidate.
        rt::dcheck!(
            !HeapLayout::in_young_generation_heap_object(dest)
                || (Heap::in_to_page_heap_object(dest)
                    || (HeapLayout::in_any_large_space(dest)
                        && Heap::in_from_page_heap_object(dest)
                        && dest.arrow().map_word(RELAXED_LOAD).is_forwarding_address()))
        );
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
    type_info: ptr::null(),
    slots: GlobalHandlesWeakRootsUpdatingVisitorVtable {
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
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
    },
},));

/// Remove this crashkey after chromium:1010312 is fixed.
pub static G_DUMP_TYPE_CRASH_KEY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static G_ACTIVE_HEAP_DUMPS: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn get_dump_type_crash_key() -> Ptr<rt::c_void> {
    if GET_DUMP_TYPE_CRASH_KEY_KEY_GUARD.begin() {
        *GET_DUMP_TYPE_CRASH_KEY_KEY.p().m() = V8::allocate_crash_key(c"dump-type".p(), CrashKeySize::Size32);
        GET_DUMP_TYPE_CRASH_KEY_KEY_GUARD.end();
    }
    *GET_DUMP_TYPE_CRASH_KEY_KEY.p()
}

pub static GET_DUMP_TYPE_CRASH_KEY_KEY: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

pub static GET_DUMP_TYPE_CRASH_KEY_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ScopedFullHeapCrashKey {
    pub unsafe fn construct(&self) {
        self.m().active = V8::has_crash_key_callbacks();
        if !self.active {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(G_DUMP_TYPE_CRASH_KEY_MUTEX.p().pointer::<8>()));
        let v = *G_ACTIVE_HEAP_DUMPS.p();
        *G_ACTIVE_HEAP_DUMPS.p().m() = v.wrapping_add(1);
        if v == 0 {
            V8::set_crash_key(get_dump_type_crash_key(), string_view::of(c"heap"));
        }
    }

    pub unsafe fn destroy(&self) {
        if !self.active {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(G_DUMP_TYPE_CRASH_KEY_MUTEX.p().pointer::<8>()));
        rt::dcheck!(*G_ACTIVE_HEAP_DUMPS.p() > 0);
        *G_ACTIVE_HEAP_DUMPS.p().m() = (*G_ACTIVE_HEAP_DUMPS.p()).wrapping_sub(1);
        if *G_ACTIVE_HEAP_DUMPS.p() == 0 {
            V8::set_crash_key(
                get_dump_type_crash_key(),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            );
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
    pub isolate: Ptr<Isolate>,
}

rt::derives!(YoungGenerationConservativeStackVisitor, base: ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>);

impl YoungGenerationConservativeStackVisitor {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, root_visitor: Ptr<RootVisitor>) {
        *self.p().cast::<ConservativeStackVisitorBase<Self>>().m() =
            ConservativeStackVisitorBase::<Self>::new(isolate, root_visitor);
        self.m().vptr = Ptr::new(rt::table!(YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE));
        self.m().isolate = isolate;
        rt::dcheck!(!matches!(isolate.heap_mut().conservative_stack_scanning_mode_for_minor_gc(), StackScanMode::None));
        // DCHECK(!v8_flags.minor_ms);
        // DCHECK(!v8_flags.sticky_mark_bits);
        // DCHECK(std::all_of(isolate->heap()->semi_space_new_space()->to_space().begin(),
        //     isolate->heap()->semi_space_new_space()->to_space().end(), [](const NormalPage* page) { return
        //     page->marking_bitmap()->is_clean(); }));
        // DCHECK(std::all_of(isolate->heap()->semi_space_new_space()->from_space().begin(),
        //     isolate->heap()->semi_space_new_space()->from_space().end(), [](const NormalPage* page) { return
        //     page->marking_bitmap()->is_clean(); }));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE));
        // DCHECK(std::all_of(isolate->heap()->semi_space_new_space()->to_space().begin(),
        //     isolate->heap()->semi_space_new_space()->to_space().end(), [](const NormalPage* page) { return
        //     page->marking_bitmap()->is_clean(); }));
        let range = self.isolate.heap_mut().semi_space_new_space().from_space_mut();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            page.marking_bitmap_mut().clear_non_atomic();
            begin.inc_normal_page();
        }
        ConservativeStackVisitorBase::<Self>::destroy(self);
    }

    #[inline]
    pub unsafe fn filter_page(chunk: Ptr<MemoryChunk>) -> bool { chunk.is_from_page() }

    #[inline]
    // DCHECK_EQ(map_word, object->map_word(RELAXED_LOAD));
    pub unsafe fn filter_large_object(object: TaggedHeapObject, map_word: MapWord) -> bool {
        !HeapLayout::is_self_forwarded_with_map_word(object, map_word)
    }

    #[inline]
    pub unsafe fn filter_normal_object(
        object: TaggedHeapObject,
        map_word: MapWord,
        bitmap: Ptr<MarkingBitmap>,
    ) -> bool {
        rt::dcheck!(map_word.eq(object.arrow().map_word(RELAXED_LOAD)));
        if map_word.is_forwarding_address() {
            rt::dcheck!(HeapLayout::is_self_forwarded(object));
            rt::dcheck!(MarkingBitmap::mark_bit_from_address(bitmap, object.arrow().address()).get());
            return false;
        }
        MarkBit::set(Ptr::to(&mut MarkingBitmap::mark_bit_from_address(bitmap, object.arrow().address())).raw());
        true
    }

    #[inline]
    pub unsafe fn handle_object_found(object: TaggedHeapObject, object_size: usize, bitmap: Ptr<MarkingBitmap>) {
        rt::dcheck!(object_size as i128 == object.arrow().size() as i128);
        let object_address = object.arrow().address();
        if object_address.wrapping_add(object_size) < NormalPage::from_heap_object(object).area_end() {
            MarkBit::set(
                Ptr::to(&mut MarkingBitmap::mark_bit_from_address(bitmap, object_address.wrapping_add(object_size)))
                    .raw(),
            );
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
        YoungGenerationConservativeStackVisitor::destroy(&*this)
    }
}

pub static YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationConservativeStackVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: YoungGenerationConservativeStackVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>)
                .visit_pointer(Ptr::new(p1))
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase<ConcreteVisitor> {
    pub base: RootVisitor,
    pub heap: Ptr<Heap>,
    pub scavenger: Ptr<Scavenger>,
    pub pinned_objects: Ptr<PinnedObjects>,
    pub _of: PhantomData<ConcreteVisitor>,
}

rt::derives!([ConcreteVisitor: Copy] ObjectPinningVisitorBase<ConcreteVisitor>, base: RootVisitor);

impl<ConcreteVisitor: Copy> ObjectPinningVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn handle_heap_object(&self, object: TaggedHeapObject) {
        // DCHECK(!HasWeakHeapObjectTag(object));
        // DCHECK(!MapWord::IsPacked(object.ptr()));
        // DCHECK(!HeapLayout::is_self_forwarded(object));
        if self.scavenger.promote_if_large_object(object) {
            // Large objects are not moved and thus don't require pinning. Instead,
            // we scavenge large pages eagerly to keep them from being reclaimed (if
            // the page is only reachable from stack).
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        let metadata =
            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(chunk.metadata_with_isolate_mut(self.heap.isolate()));
        // DCHECK(!metadata->is_large());
        // DCHECK(HeapLayout::in_young_generation(object));
        // DCHECK(Heap::in_from_page(object));
        let object_address = object.address();
        let map_word = object.map_word(RELAXED_LOAD);
        // DCHECK(!map_word.is_forwarding_address());
        // DCHECK(std::all_of(pinned_objects.begin(), pinned_objects.end(), [object_address](PinnedObjectEntry&
        //     entry) { return entry.address != object_address; }));
        let object_size = object.safe_size_from_map(map_word.to_map());
        // DCHECK_LT(0, object_size.value());
        self.pinned_objects.push_back(Ptr::to(&mut PinnedObjectEntry {
            address: object_address,
            map_word,
            size: object_size,
            metadata,
        }));
        if !metadata.is_quarantined() {
            metadata.set_is_quarantined(true);
            if V8_FLAGS.scavenger_promote_quarantined_pages.to_value()
                && (self.scavenger.promote_all_young_objects()
                    || self.heap.semi_space_new_space().should_page_be_promoted(chunk))
            {
                metadata.set_will_be_promoted(true);
            }
        }
        self.scavenger.pin_and_push_object(metadata, object, map_word);
    }
}

impl ObjectPinningVisitorBase<ConservativeObjectPinningVisitor> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, scavenger: Ptr<Scavenger>, pinned_objects: Ptr<PinnedObjects>) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap, scavenger, pinned_objects, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(OBJECT_PINNING_VISITOR_BASE_CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        // DCHECK(root == Root::StackRoots || root == Root::HandleScope);
        self.p().cast::<ConservativeObjectPinningVisitor>().handle_pointer(p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // DCHECK(root == Root::StackRoots || root == Root::HandleScope);
        let p = start;
        while p.lt(end.base) {
            self.p().cast::<ConservativeObjectPinningVisitor>().handle_pointer(p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }
}

impl ObjectPinningVisitorBase<PreciseObjectPinningVisitor> {
    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, scavenger: Ptr<Scavenger>, pinned_objects: Ptr<PinnedObjects>) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap, scavenger, pinned_objects, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(OBJECT_PINNING_VISITOR_BASE_PRECISE_OBJECT_PINNING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        // DCHECK(root == Root::StackRoots || root == Root::HandleScope);
        self.p().cast::<PreciseObjectPinningVisitor>().handle_pointer(p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // DCHECK(root == Root::StackRoots || root == Root::HandleScope);
        let p = start;
        while p.lt(end.base) {
            self.p().cast::<PreciseObjectPinningVisitor>().handle_pointer(p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBaseVtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>),
    pub visit_root_pointers: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, i32, *const i8, usize),
    pub visit_compressed_root_pointers:
        unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, usize, usize),
    pub synchronize: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, u32),
    pub collector: unsafe fn(*const ObjectPinningVisitorBase<ConcreteVisitor>) -> i32,
    pub _of: PhantomData<ConcreteVisitor>,
}

pub static OBJECT_PINNING_VISITOR_BASE_CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBaseVtable<ConservativeObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectPinningVisitorBaseVtable::<ConservativeObjectPinningVisitor> {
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
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        _of: PhantomData,
    },
},));

pub static OBJECT_PINNING_VISITOR_BASE_PRECISE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBaseVtable<PreciseObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectPinningVisitorBaseVtable::<PreciseObjectPinningVisitor> {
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
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
}

rt::derives!(ConservativeObjectPinningVisitor, base: ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>);

impl ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectPinningVisitorBase::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, scavenger: Ptr<Scavenger>, pinned_objects: Ptr<PinnedObjects>) -> Self {
        let mut this = Self { base: ObjectPinningVisitorBase::<Self>::new(heap, scavenger, pinned_objects) };
        this.vptr = Ptr::new(rt::table!(CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn handle_pointer(&self, p: FullObjectSlot) {
        self.handle_heap_object(cast::<HeapObject, Object, _, _>(p.deref()));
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
    type_info: ptr::null(),
    slots: ConservativeObjectPinningVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>).visit_root_pointers(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>).visit_root_pointer(
                Root::from_raw(p1),
                Ptr::new(p2),
                rt::same_bytes(p3),
            )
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
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
}

rt::derives!(PreciseObjectPinningVisitor, base: ObjectPinningVisitorBase<PreciseObjectPinningVisitor>);

impl PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectPinningVisitorBase::<Self>::destroy(self); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>, scavenger: Ptr<Scavenger>, pinned_objects: Ptr<PinnedObjects>) -> Self {
        let mut this = Self { base: ObjectPinningVisitorBase::<Self>::new(heap, scavenger, pinned_objects) };
        this.vptr = Ptr::new(rt::table!(PRECISE_OBJECT_PINNING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn handle_pointer(&self, p: FullObjectSlot) {
        let object = p.deref();
        if !object.is_heap_object_strong() {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_from_page() {
            return;
        }
        if HeapLayout::is_self_forwarded(heap_object) {
            return;
        }
        self.handle_heap_object(heap_object);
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
        type_info: ptr::null(),
        slots: PreciseObjectPinningVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>).visit_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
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
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

/// A visitor for treating precise references conservatively (by passing them to
/// the conservative stack visitor). This visitor is used for streesing object
/// pinning in Scavenger.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitor {
    pub base: RootVisitor,
    pub stack_visitor: Ptr<YoungGenerationConservativeStackVisitor>,
    pub rng: Ptr<RandomNumberGenerator>,
    pub stressing_threshold: f64,
}

rt::derives!(TreatConservativelyVisitor, base: RootVisitor);

impl TreatConservativelyVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(v: Ptr<YoungGenerationConservativeStackVisitor>, heap: Ptr<Heap>) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            stack_visitor: v,
            rng: heap.isolate().fuzzer_rng(),
            stressing_threshold: 0.0,
        };
        this.vptr = Ptr::new(rt::table!(TREAT_CONSERVATIVELY_VISITOR_VTABLE));
        this.stressing_threshold = if V8_FLAGS.stress_scavenger_conservative_object_pinning_random.to_value() {
            this.rng.next_double()
        } else {
            0.0
        };
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        self.handle_pointer(p);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let p = start;
        while p.lt(end.base) {
            self.handle_pointer(p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    #[inline]
    pub unsafe fn handle_pointer(&self, p: FullObjectSlot) {
        if self.rng.next_double() < self.stressing_threshold {
            return;
        }
        let object = p.deref();
        self.stack_visitor.visit_pointer(Ptr::new(object.ptr() as *mut rt::c_void));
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
        type_info: ptr::null(),
        slots: TreatConservativelyVisitorVtable {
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
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

pub unsafe fn pin_objects_conservative(
    heap: Ptr<Heap>,
    scavenger: Ptr<Scavenger>,
    pinned_objects: Ptr<PinnedObjects>,
    stack_scan_mode: StackScanMode,
) {
    let isolate = heap.isolate();
    rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE);
    rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE);
    let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
        heap.tracer(),
        ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE,
        ThreadKind::Main,
    ));
    let mut conservative_pinning_visitor = ConservativeObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    // Scavenger reuses the page's marking bitmap as a temporary object
    // start bitmap. Stack scanning will incrementally build the map as it
    // searches through pages.
    rt::object!(
        stack_visitor =
            YoungGenerationConservativeStackVisitor::construct(isolate, conservative_pinning_visitor.base.base.p())
    );
    // Marker was already set by Heap::collect_garbage.
    heap.iterate_conservative_stack_roots_stack_visitor(stack_visitor.cast(), stack_scan_mode);
    if V8_FLAGS.stress_scavenger_conservative_object_pinning.to_value() {
        let mut handles_visitor = TreatConservativelyVisitor::new(stack_visitor, heap);
        heap.iterate_roots_for_precise_pinning(handles_visitor.p().cast());
    }
}

pub unsafe fn pin_objects_precise(heap: Ptr<Heap>, scavenger: Ptr<Scavenger>, pinned_objects: Ptr<PinnedObjects>) {
    rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE);
    rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE);
    let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
        heap.tracer(),
        ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE,
        ThreadKind::Main,
    ));
    let mut precise_pinning_visitor = PreciseObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    rt::local!(
        left_trim_visitor = ClearStaleLeftTrimmedPointerVisitor::construct(heap, precise_pinning_visitor.base.base.p())
    );
    heap.iterate_roots_for_precise_pinning(left_trim_visitor.cast());
}

pub unsafe fn restore_pinned_objects(new_space: Ptr<SemiSpaceNewSpace>, pinned_objects: Ptr<PinnedObjects>) {
    // Restore the maps of quarantined objects. We use the iteration over
    // quarantined objects to split them based on pages. This will be used below
    // for sweeping the quarantined pages (since there are no markbits).
    rt::dcheck!(0 == new_space.quarantined_page_count());
    let mut quarantined_objects_size: usize = 0;
    let begin = pinned_objects.begin();
    let end = pinned_objects.end();
    while !eq_wrap_iter(begin, end) {
        let parts = begin.deref();
        rt::dcheck!(BasePage::contains(&*parts.metadata, parts.address));
        rt::dcheck!(!parts.map_word.is_forwarding_address());
        let object = HeapObject::from_address(parts.address);
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
        object.set_map_word(parts.map_word.to_map(), RELAXED_STORE);
        rt::dcheck!(!HeapLayout::is_self_forwarded(object));
        rt::dcheck!(BasePage::is_quarantined(&*parts.metadata));
        if !parts.metadata.will_be_promoted() {
            quarantined_objects_size = quarantined_objects_size.wrapping_add(*parts.size.value() as usize);
        }
        begin.inc();
    }
    new_space.set_quarantined_size(quarantined_objects_size);
}

pub unsafe fn quarantine_pinned_pages(new_space: Ptr<SemiSpaceNewSpace>) {
    let mut next_page = new_space.from_space_mut().first_page_mut();
    while !next_page.is_null() {
        let current_page = next_page;
        next_page = current_page.next_page_mut();
        // DCHECK(chunk->is_from_page());
        if !current_page.is_quarantined() {
            continue;
        }
        if current_page.will_be_promoted() {
            // free list categories will be relinked by the quarantined page sweeper
            // after sweeping is done.
            new_space.promote_page_to_old_space(current_page, FreeMode::DoNotLinkCategory);
        // DCHECK(!chunk->in_young_generation());
        } else {
            new_space.move_quarantined_page(current_page);
            // DCHECK(!chunk->is_from_page());
            // DCHECK(chunk->is_to_page());
        }
        rt::dcheck!(MutablePage::marking_bitmap_mut(&*current_page).is_clean());
        // DCHECK(!chunk->is_from_page());
        rt::dcheck!(!BasePage::is_quarantined(&*current_page));
        rt::dcheck!(!BasePage::will_be_promoted(&*current_page));
    }
}

impl QuarantinedPageSweeperJobTask {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, pinned_objects: Ptr<PinnedObjects>) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE));
        self.m().heap = heap;
        self.m().trace_id = self.p().raw() as usize ^ self.heap.tracer().current_epoch() as usize;
        self.m().should_zap = should_zap_garbage();
        self.m().pinned_objects = PinnedObjects::new_copy(pinned_objects);
        self.m().is_done = AtomicBool::from_value(false);
        self.m().pinned_object_per_page = UnorderedMapUsizePair::new();
        self.m().next_page_iterator = __hash_map_iterator::<__hash_iterator<Ptr<HashNodeUsizePair>>>::new();
        // DCHECK(!pinned_objects.empty());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        rt::dcheck!(
            !delegate.is_joining_thread()
                || (self.heap.is_main_thread()
                    || (!self.heap.isolate().is_shared_space_isolate()
                        && self.heap.isolate().shared_space_isolate().heap_mut().is_main_thread()))
        );
        let is_main_thread = delegate.is_joining_thread() && self.heap.is_main_thread();
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // DCHECK(!is_done.load(std::memory_order_relaxed));
        // DCHECK(!pinned_objects.empty());
        if self.pinned_object_per_page.empty() {
            // Populate the per page map.
            for entry in rt::each(self.pinned_objects.begin_mut().__i, self.pinned_objects.end_mut().__i) {
                rt::dcheck!(!HeapLayout::is_self_forwarded(HeapObject::from_address(entry.address)));
                let chunk = MemoryChunk::from_address(entry.address);
                rt::dcheck!(!chunk.metadata_with_isolate_mut(self.heap.isolate()).is_quarantined());
                let objects_for_page = self.pinned_object_per_page.index_copy(chunk.p());
                // DCHECK(!std::any_of(objects_for_page.begin(), objects_for_page.end(), [entry](auto& object_and_size) {
                //     return object_and_size.first == entry.address; }));
                objects_for_page
                    .emplace_back_with_2_args::<Ptr<usize>, Ptr<u32>, _, _>(entry.address, *entry.size.value());
            }
            // Initialize the iterator.
            self.m().next_page_iterator = self.pinned_object_per_page.begin_mut();
            // DCHECK_NE(next_page_iterator, pinned_object_per_page.end());
        }
        // Sweep all quarantined pages.
        while !eq(self.next_page_iterator, self.pinned_object_per_page.end_mut()) {
            if delegate.should_yield() {
                return;
            }
            let chunk = self.next_page_iterator.first;
            let page = chunk.metadata_with_isolate_mut(self.heap.isolate()).cast::<NormalPage>();
            // DCHECK(!chunk->is_from_page());
            if matches!(page.owner_identity(), AllocationSpace::NEW_SPACE) {
                // DCHECK(chunk->is_to_page());
                rt::object!(
                    t = function_9::<*mut Heap, usize, usize, bool>::construct(Some(
                        Self::create_filler_free_space_handler_plain
                    ))
                );
                self.sweep_page(t, chunk, page, self.next_page_iterator.second.p());
            } else {
                rt::dcheck!(matches!(BasePage::owner_identity(&*page), AllocationSpace::OLD_SPACE));
                let _guard = rt::scoped(MutexGuard::from_mutex(page.mutex()));
                // If for some reason the page is swept twice, this DCHECK will fail.
                rt::dcheck!(BasePage::area_size(&*page) == BasePage::allocated_bytes(&*page));
                let filler_size_on_page: usize = {
                    rt::object!(
                        t = function_9::<*mut Heap, usize, usize, bool>::construct(Some(
                            Self::add_to_free_list_free_space_handler_plain
                        ))
                    );
                    self.sweep_page(t, chunk, page, self.next_page_iterator.second.p())
                };
                rt::dcheck!(matches!(BaseSpace::identity(&*MutablePage::owner(&*page)), AllocationSpace::OLD_SPACE));
                let old_space = page.owner().cast::<OldSpace>();
                old_space.relink_quarantined_page_free_list(page, filler_size_on_page);
            }
            self.next_page_iterator.post_inc(0);
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_done, true, MEMORY_ORDER_RELAXED);
        self.pinned_object_per_page.clear();
        self.pinned_objects.clear();
    }

    pub unsafe fn create_filler_free_space_handler(heap: Ptr<Heap>, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            zap_block(address, size, zap_value());
        }
        heap.create_filler_object_at(address, size as i32, ClearFreedMemoryMode::new(false), optional_2::new());
    }

    pub unsafe fn add_to_free_list_free_space_handler(heap: Ptr<Heap>, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            zap_block(address, size, zap_value());
        }
        rt::dcheck!(matches!(
            BaseSpace::identity(&*MutablePage::owner(&*NormalPage::from_address_isolate(heap.isolate(), address))),
            AllocationSpace::OLD_SPACE
        ));
        rt::dcheck!(MutablePage::sweeping_done(&*NormalPage::from_address_isolate(heap.isolate(), address)));
        let old_space = heap.old_space();
        old_space.free_during_sweep(address, size);
    }

    pub unsafe fn sweep_page(
        &self,
        free_space_handler: Ptr<function_9<*mut Heap, usize, usize, bool>>,
        chunk: Ptr<MemoryChunk>,
        page: Ptr<NormalPage>,
        pinned_objects_on_page: Ptr<VectorUsizePairUsize>,
    ) -> usize {
        rt::dcheck!(page.cast() == chunk.metadata_with_isolate_mut(self.heap.isolate()));
        // DCHECK(!pinned_objects_on_page.empty());
        let mut start = page.area_start();
        sort::<_, Ptr<pair<usize, usize>>, _, __unwrap_iter_impl<__wrap_iter<Ptr<pair<usize, usize>>>>>(
            pinned_objects_on_page.begin_mut(),
            pinned_objects_on_page.end_mut(),
        );
        let mut filler_size_on_page: usize = 0;
        let begin = pinned_objects_on_page.begin_mut();
        let end_2 = pinned_objects_on_page.end_mut();
        while !eq_wrap_iter(begin, end_2) {
            let parts = begin.deref();
            let object_adress = parts.first.p();
            let object_size = parts.second.p();
            rt::dcheck!(start <= *object_adress);
            if start != *object_adress {
                let filler_size = (*object_adress).wrapping_sub(start);
                free_space_handler.call(self.heap, start, filler_size, self.should_zap);
                filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
            }
            start = (*object_adress).wrapping_add(*object_size);
            begin.inc();
        }
        let end = page.area_end();
        if start != end {
            let filler_size = end.wrapping_sub(start);
            free_space_handler.call(self.heap, start, filler_size, self.should_zap);
            filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
        }
        filler_size_on_page
    }
}

impl QuarantinedPageSweeper {
    pub unsafe fn start_sweeping(&self, pinned_objects: Ptr<PinnedObjects>) {
        // DCHECK_NULL(job_handle);
        // DCHECK(!pinned_objects.empty());
        rt::scoped!(unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>, job = make_unique_job_task(self.heap, pinned_objects));
        self.job_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(V8::get_current_platform().post_job(
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_535_VALUE.p() }),
            ))
            .0,
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn finish_sweeping(&self) {
        self.job_handle.join();
        self.job_handle.reset::<(), (), (), ()>(Ptr::null());
    }
}

/// Helper class for turning the scavenger into an object visitor that is also
/// filtering out non-HeapObjects and objects which do not reside in new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitor {
    pub base: RootVisitor,
    pub scavenger: Ptr<Scavenger>,
}

rt::derives!(RootScavengeVisitor, base: RootVisitor);

impl RootScavengeVisitor {
    #[inline]
    pub unsafe fn collector(&self) -> GarbageCollector { GarbageCollector::SCAVENGER }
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
    unsafe fn destroy(this: *mut RootScavengeVisitor) { RootScavengeVisitor::destroy(&*this) }
}

pub static ROOT_SCAVENGE_VISITOR_VTABLE: rt::Const<(rt::VTable<RootScavengeVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RootScavengeVisitorVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerEphemeronProcessor {
    pub _empty: u8,
}

impl ScavengerEphemeronProcessor {
    #[inline]
    pub unsafe fn process(heap: Ptr<Heap>, ephemeron_table_list: Ptr<Worklist<Tagged<EphemeronHashTable>, 128>>) {
        Self::clear_young_ephemerons(ephemeron_table_list);
        Self::clear_old_ephemerons(heap);
    }

    /// Clear ephemeron entries from EphemeronHashTables in new-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn clear_young_ephemerons(ephemeron_table_list: Ptr<Worklist<Tagged<EphemeronHashTable>, 128>>) {
        ephemeron_table_list.iterate(|table: Tagged<EphemeronHashTable>| {
            let range = table.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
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
                    // If the key is not in the from page, it's not being scavenged.
                    if !Heap::in_from_page_heap_object(key) {
                        break 'next;
                    }
                    // Checking whether an object is a hole without static roots requires a
                    // valid MapWord which is not guaranteed here in case we are looking at
                    // a forward pointer.
                    // DCHECK_IMPLIES(V8_STATIC_ROOTS_BOOL && v8_flags.unmap_holes, !is_any_hole(key));
                    let map_word = key.map_word(RELAXED_LOAD);
                    if !map_word.is_forwarding_address() {
                        // If the key is not forwarded, then it's dead.
                        rt::dcheck!(is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                        table.remove_entry(i);
                    } else {
                        // Otherwise, we need to update the key slot to the forwarded address.
                        rt::dcheck!(!is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                        key_slot.store_heap_object(map_word.to_forwarding_address(key));
                    }
                }
                begin.inc();
            }
        });
        ephemeron_table_list.clear();
    }

    /// Clear ephemeron entries from EphemeronHashTables in old-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn clear_old_ephemerons(heap: Ptr<Heap>) {
        let table_map = heap.ephemeron_remembered_set().tables();
        let mut it = table_map.begin_mut();
        while !eq(it, table_map.end_mut()) {
            let table = it.first;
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
                // If the key is not young, we don't need it in the remembered set.
                if !HeapLayout::in_young_generation_heap_object(key) {
                    raw_hash_set_2::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        &*indices,
                        iti.post_inc(0),
                    );
                }
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::in_from_page_heap_object(key) {
                    continue;
                }
                // Checking whether an object is a hole without static roots requires a
                // valid MapWord which is not guaranteed here in case we are looking at
                // a forward pointer.
                // DCHECK_IMPLIES(V8_STATIC_ROOTS_BOOL && v8_flags.unmap_holes, !is_any_hole(key));
                let map_word = key.map_word(RELAXED_LOAD);
                rt::dcheck!(!Heap::in_to_page_heap_object(key) || !map_word.is_forwarding_address());
                if !map_word.is_forwarding_address() {
                    // If the key is not forwarded, then it's dead.
                    rt::dcheck!(is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                    table.remove_entry(InternalIndex::new(*iti.deref::<i32>() as usize));
                    raw_hash_set_2::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                        &*indices,
                        iti.post_inc(0),
                    );
                } else {
                    // Otherwise, we need to update the key slot to the forwarded address.
                    rt::dcheck!(!is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                    let forwarded = map_word.to_forwarding_address(key);
                    key_slot.store_heap_object(forwarded);
                    if !HeapLayout::in_young_generation_heap_object(forwarded) {
                        // If the key was promoted out of new space, we don't need to keep
                        // it in the remembered set.
                        raw_hash_set_2::<FlatHashSetPolicy<i32>>::erase_raw_hash_set_iterator::<i32>(
                            &*indices,
                            iti.post_inc(0),
                        );
                    } else {
                        iti.inc();
                    }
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

pub unsafe fn sweep_array_buffer_extensions(heap: Ptr<Heap>) {
    rt::dcheck!(0 == heap.new_lo_space().size());
    heap.array_buffer_sweeper().request_sweep(
        ArrayBufferSweeperSweepingType::Young,
        if heap.new_space().dyn_size_of_objects() == 0 {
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
pub unsafe fn should_promote_all_young_objects(heap: Ptr<Heap>) -> bool {
    if !V8_FLAGS.scavenger_high_survival_promotion.to_value() {
        return false;
    }
    if V8_FLAGS.scavenger_chaos_mode.to_value() {
        return false;
    }
    if !heap.has_high_young_generation_survival_rate() {
        return false;
    }
    if heap.should_reduce_memory() || heap.should_optimize_for_memory_usage() {
        return false;
    }
    heap.can_promote_young_and_expand_old_generation(0)
}

/// The maximum number of scavenger tasks including the main thread. The actual
/// number of tasks is determined at runtime.
pub const MAX_SCAVENGER_TASKS: i32 = 16;

/// Waking more tasks than this takes longer than they save, unless each of them
/// has a lot to copy.
pub const MAX_SCAVENGER_TASKS_FOR_SMALL_SCAVENGES: i32 = 8;

pub const MIN_SIZE_PER_TASK: usize = MB as usize;

/// How evenly the tasks have shared the objects: 1 if each task has copied the
/// same size, 1 / n if one of n tasks has copied everything. A task can have a
/// long piece of work that nobody can share, such as a large array of strings.
/// Then the pause takes as long as this task, and more tasks only look for work.
pub unsafe fn task_balance(scavengers: Ptr<VectorScavenger>) -> optional_2<f64> {
    let mut copied: usize = 0;
    let mut largest: usize = 0;
    for scavenger in rt::each(scavengers.begin().__i, scavengers.end().__i) {
        let size = scavenger.bytes_copied().wrapping_add(scavenger.bytes_promoted());
        copied = copied.wrapping_add(size);
        largest = largest.max(size);
    }
    // A small scavenge says nothing, it is over before all tasks have started.
    if copied < MAX_SCAVENGER_TASKS_FOR_SMALL_SCAVENGES as usize * MIN_SIZE_PER_TASK {
        return optional_2::new();
    }
    optional_2::from_value(copied as f64 / largest.wrapping_mul(scavengers.size()) as f64)
}

#[cfg(not(feature = "libv8.so"))]
/// `expected_size` is the size of the objects that are likely to be copied.
pub unsafe fn number_of_scavenge_tasks(heap: Ptr<Heap>, expected_size: usize, task_balance: f64) -> i32 {
    // From here on, more than 8 tasks have made the pauses shorter.
    if !V8_FLAGS.parallel_scavenge.to_value() {
        return 1;
    }
    let num_scavenge_tasks = SemiSpaceNewSpace::from(heap.new_space()).total_capacity() as i32 / MB + 1;
    let max_tasks: i32 = if task_balance < MIN_TASK_BALANCE {
        MAX_SCAVENGER_TASKS_FOR_SMALL_SCAVENGES
    } else {
        rt::clamp(
            (expected_size / MIN_SIZE_PER_TASK) as i32,
            MAX_SCAVENGER_TASKS_FOR_SMALL_SCAVENGES,
            MAX_SCAVENGER_TASKS,
        )
    };
    if NUM_CORES_GUARD.begin() {
        *NUM_CORES.p().m() = V8::get_current_platform().number_of_worker_threads().wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    let mut tasks = num_scavenge_tasks.min(max_tasks).min(*NUM_CORES.p()).max(1);
    if !heap.can_promote_young_and_expand_old_generation(tasks.wrapping_mul(NormalPage::PAGE_SIZE) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

/// From here on, more than 8 tasks have made the pauses shorter.
pub const MIN_TASK_BALANCE: f64 = 0.7;

pub static NUM_CORES: rt::Global<i32> = rt::Global::zeroed();

pub static NUM_CORES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Returns the size of all surviving new large objects.
pub unsafe fn handle_surviving_new_large_objects(
    heap: Ptr<Heap>,
    surviving_new_large_objects: Ptr<vector<UnorderedMapMap, allocator<UnorderedMapMap>>>,
) -> usize {
    rt::dcheck!(!heap.incremental_marking().is_marking());
    let mut surviving_size: usize = 0;
    for surviving_object_map in rt::each(surviving_new_large_objects.begin().__i, surviving_new_large_objects.end().__i)
    {
        let begin = surviving_object_map.begin();
        let end = surviving_object_map.end();
        while !eq_hash_const_iterator(begin, end) {
            let update_info = begin.deref();
            let object = update_info.first;
            let map = update_info.second;
            rt::dcheck!(HeapLayout::is_self_forwarded(object));
            // Order is important here. We have to re-install the map to have access
            // to meta-data like size during page promotion.
            object.set_map_word(map, RELAXED_STORE);
            surviving_size =
                surviving_size.wrapping_add(*Ptr::to(&mut object.safe_size_from_map(map)).value_move() as usize);
            let page = LargePage::from_heap_object(heap.isolate(), object);
            sbxcheck!(page.is_large(), c"page->is_large()");
            let _cmp = matches!(page.owner_identity(), AllocationSpace::NEW_LO_SPACE);
            rt::check!(_cmp, v8_fatal, c"page->owner_identity() == NEW_LO_SPACE");
            heap.lo_space().promote_new_large_object(page);
            begin.inc();
        }
    }
    heap.new_lo_space().set_objects_size(0);
    surviving_size
}

impl ScavengerCollector {
    #[cfg(not(feature = "libv8.so"))]
    /// Performs synchronous parallel garbage collection based on semi-space
    /// copying algorithm.
    pub unsafe fn collect_garbage(&self) {
        let isolate = self.heap.isolate();
        rt::object!(collect_full_heap_dump_if_crash = ScopedFullHeapCrashKey::construct());
        // DCHECK(!quarantined_page_sweeper->is_sweeping());
        rt::dcheck!(!self.heap.array_buffer_sweeper().sweeping_in_progress());
        let new_space = SemiSpaceNewSpace::from(self.heap.new_space());
        new_space.garbage_collection_prologue();
        new_space.swap_semi_spaces();
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        self.heap.new_lo_space().flip();
        rt::dcheck!(!self.heap.allocator().new_space_allocator().is_lab_valid());
        rt::object!(empty_chunks = Worklist::<Ptr<MutablePage>, 64>::construct());
        rt::object!(copied_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(promoted_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(ephemeron_table_list = Worklist::<Tagged<EphemeronHashTable>, 128>::construct());
        rt::object!(js_weak_refs_list = Worklist::<Tagged<JSWeakRef>, 64>::construct());
        rt::object!(weak_cells_list = Worklist::<Tagged<WeakCell>, 64>::construct());
        rt::scoped!(PinnedObjects, pinned_objects = PinnedObjects::new());
        let stack_scan_mode = self.heap.conservative_stack_scanning_mode_for_minor_gc();
        let is_using_conservative_stack_scanning =
            !matches!(stack_scan_mode, StackScanMode::None) && self.heap.is_gc_with_stack();
        let is_using_precise_pinning = self.heap.should_use_precise_pinning_for_minor_gc();
        let should_handle_weak_objects_weakly = V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_value()
            && !is_using_conservative_stack_scanning
            && !is_using_precise_pinning;
        // What survived the last scavenge is a good estimate for this one.
        let num_scavenge_tasks = number_of_scavenge_tasks(self.heap, self.last_survived_size, self.task_balance);
        let is_logging = isolate.log_object_relocation();
        let promote_all_young_objects = should_promote_all_young_objects(self.heap);
        // Create a separate scavenger for the main thread to use during root
        // iteration. This runs in parallel with background threads, so it needs
        // its own scavenger to avoid conflicts.
        rt::object!(
            main_thread_scavenger = Scavenger::construct(
                self.heap,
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
        scavengers.reserve(num_scavenge_tasks as usize);
        for _ in 0..num_scavenge_tasks {
            scavengers.emplace_back_with_arg::<unique_ptr<Scavenger, default_delete<Scavenger>>, Ptr<unique_ptr<Scavenger, default_delete<Scavenger>>>>(Ptr::to(&mut rt::scoped(make_unique_scavenger(self.heap, is_logging, empty_chunks, copied_list, promoted_list, ephemeron_table_list, js_weak_refs_list, weak_cells_list, should_handle_weak_objects_weakly, promote_all_young_objects)).0));
        }
        {
            // Identify weak unmodified handles. Requires an unmodified graph.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
                ThreadKind::Main,
            ));
            isolate.traced_handles().compute_weakness_for_young_objects();
        }
        rt::scoped!(VectorParallelWorkItem, old_to_new_chunks = VectorParallelWorkItem::new());
        {
            // We must collect old-to-new pages before starting Scavenge because
            // promoted objects may add further pages.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                ThreadKind::Main,
            ));
            rt::object!(
                vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>,
                pages = self.heap.get_old_to_new_pages()
            );
            old_to_new_chunks.reserve(pages.size());
            for page in rt::values(pages.begin().__i, pages.end().__i) {
                old_to_new_chunks.emplace_back_with_2_args::<ParallelWorkItem, Ptr<Ptr<MutablePage>>, _, _>(
                    ParallelWorkItem::new(),
                    page,
                );
            }
        }
        // Pinning objects must be the first step and must happen before
        // scavenging any objects. If we scavenge some object X
        // and move it before all stack-reachable objects are pinned, and we
        // later find that we need to pin X, it will be too late to undo the
        // moving.

        if is_using_conservative_stack_scanning {
            pin_objects_conservative(self.heap, main_thread_scavenger, pinned_objects.p(), stack_scan_mode);
        }
        if is_using_precise_pinning {
            pin_objects_precise(self.heap, main_thread_scavenger, pinned_objects.p());
        }
        {
            // Start the parallel scavenger job before iterating roots. This allows
            // background threads to start processing old_to_new pages while the main
            // thread iterates roots in parallel.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                ThreadKind::Main,
            ));
            let mut estimate_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(0);
            rt::scoped!(unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>, job = make_unique_with_args_scavenger_job_task(self.heap, scavengers.p(), old_to_new_chunks.p(), copied_list, promoted_list, estimate_concurrency.p()));
            let job_task = job.get();
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = V8::get_current_platform().post_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() })));
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                // Copy roots.
                rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_ROOTS);
                rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_ROOTS);
                let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::SCAVENGER_SCAVENGE_ROOTS,
                    ThreadKind::Main,
                ));
                rt::object!(root_scavenge_visitor = RootScavengeVisitor::construct(main_thread_scavenger));
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let options = EnumSet::<SkipRoot, i32> { bits: 783, _of: PhantomData };
                if is_using_precise_pinning {
                    options.add_2(EnumSet::<SkipRoot, i32> { bits: 48, _of: PhantomData });
                }
                self.heap.iterate_roots(root_scavenge_visitor.cast(), options, IterateRootsMode::MainIsolate);
                isolate.global_handles().iterate_young_strong_and_dependent_roots(root_scavenge_visitor.cast());
                isolate.traced_handles().iterate_young_roots(root_scavenge_visitor.cast());
            }
            // The destructor of RootScavengeVisitor calls publish(), which publishes
            // the main thread scavenger's local copied and promoted lists to the global
            // worklists, making them available for processing by any worker thread.
            // main_thread_scavenger is not used from this point forward anymore.

            // Notify the job system that more work is available now that root scanning
            // is finished.
            job_handle.notify_concurrency_increase();
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            job_task.main_thread_joins();
            job_handle.join();
            // DCHECK(copied_list.is_empty());
            // DCHECK(promoted_list.is_empty());
            let estimated_concurrency = estimate_concurrency.load(MEMORY_ORDER_RELAXED);
            self.heap.tracer().sample_concurrency_esimate(if estimated_concurrency == 0 {
                1
            } else {
                estimated_concurrency
            });
        }
        {
            // Scavenge weak global handles.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS);
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
                ThreadKind::Main,
            ));
            let mut visitor = GlobalHandlesWeakRootsUpdatingVisitor::new();
            isolate
                .global_handles()
                .process_weak_young_objects(visitor.p().cast(), Some(is_unscavenged_heap_object_slot_plain));
            isolate
                .traced_handles()
                .process_weak_young_objects(visitor.p().cast(), Some(is_unscavenged_heap_object_slot_plain));
        }
        let surviving_new_large_objects_size: usize = {
            // Finalize parallel scavenging.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_FINALIZE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_FINALIZE);
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_FINALIZE,
                ThreadKind::Main,
            ));
            let balance = task_balance(scavengers.p());
            if balance.to_bool() {
                self.m().task_balance = (self.task_balance + *balance.deref()) / 2.0;
            }
            rt::scoped!(vector<UnorderedMapMap, allocator<UnorderedMapMap>>, surviving_new_large_objects = vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::new());
            main_thread_scavenger.finalize(surviving_new_large_objects.p());
            for scavenger in rt::each(scavengers.begin_mut().__i, scavengers.end_mut().__i) {
                scavenger.finalize(surviving_new_large_objects.p());
            }
            scavengers.clear_2();
            // Sweep the external pointer table.
            rt::dcheck!(self.heap.concurrent_marking().is_stopped());
            rt::dcheck!(!self.heap.incremental_marking().is_major_marking());
            isolate.external_pointer_table().sweep(self.heap.young_external_pointer_space(), isolate.counters());
            handle_surviving_new_large_objects(self.heap, surviving_new_large_objects.p())
        };
        ScavengerEphemeronProcessor::process(self.heap, ephemeron_table_list);
        // DCHECK_IMPLIES(!should_handle_weak_objects_weakly, js_weak_refs_list.is_empty());
        // DCHECK_IMPLIES(!should_handle_weak_objects_weakly, weak_cells_list.is_empty());
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::process(self.heap, js_weak_refs_list, weak_cells_list);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED);
            let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
                ThreadKind::Main,
            ));
            restore_pinned_objects(new_space, pinned_objects.p());
            quarantine_pinned_pages(new_space);
        }
        // Need to free new space LAB that was allocated during scavenge.
        self.heap.allocator().new_space_allocator().free_linear_allocation_area();
        // Since we promote all surviving large objects immediately, all remaining
        // large objects must be dead.
        self.heap.new_lo_space().free_dead_objects(Ptr::to(
            &mut rt::scoped::<function_2<*mut TaggedHeapObject>>(rt::function!(|_: *mut TaggedHeapObject| -> bool {
                true
            }))
            .0,
        ));
        new_space.garbage_collection_epilogue();
        // Start sweeping quarantined pages.
        if !pinned_objects.empty() {
            self.quarantined_page_sweeper.start_sweeping(pinned_objects.p());
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            self.heap.tracer().notify_young_sweeping_completed();
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_FREE_REMEMBERED_SET);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_FREE_REMEMBERED_SET);
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_FREE_REMEMBERED_SET,
                ThreadKind::Main,
            ));
            rt::scoped!(WorklistLocal<Ptr<MutablePage>, 64>, empty_chunks_local = WorklistLocal::new(empty_chunks));
            let mut chunk = Ptr::<MutablePage>::null();
            while empty_chunks_local.pop(chunk.p()) {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::check_possibly_empty_buckets(chunk);
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::check_possibly_empty_buckets(
                    chunk,
                );
            }
        }
        sweep_array_buffer_extensions(self.heap);
        isolate.global_handles().update_list_of_young_nodes();
        isolate.traced_handles().update_list_of_young_nodes();
        // Update how much has survived scavenge.
        self.heap.increment_young_survivors_counter(self.heap.survived_young_object_size());
        // Large objects are not considered as they are not copied by the scavenger.
        rt::dcheck!(surviving_new_large_objects_size <= self.heap.survived_young_object_size());
        self.m().last_survived_size =
            self.heap.survived_young_object_size().wrapping_sub(surviving_new_large_objects_size);
        self.heap.update_high_young_generation_survival_rate(self.last_survived_size);
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_RESIZE_NEW_SPACE);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_RESIZE_NEW_SPACE);
        let _gc_tracer_scope_9 = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::SCAVENGER_RESIZE_NEW_SPACE,
            ThreadKind::Main,
        ));
        self.heap.resize_new_space();
    }

    /// Pages may be left in a quarantined state after garbage collection. Objects
    /// on those pages are not actually moving and as such the page has to be
    /// swept which generally happens concurrently. The call here finishes
    /// sweeping, possibly synchronously sweeping such pages as well.
    pub unsafe fn complete_sweeping_quarantined_pages_if_needed(&self) {
        if !self.quarantined_page_sweeper.is_sweeping() {
            return;
        }
        self.quarantined_page_sweeper.finish_sweeping();
        self.heap.tracer().notify_young_sweeping_completed_and_stop_cycle_if_finished();
    }
}

impl Scavenger {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        is_logging: bool,
        empty_chunks: Ptr<Worklist<Ptr<MutablePage>, 64>>,
        copied_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
        promoted_list: Ptr<Worklist<ScavengedObjectListEntry, 256>>,
        ephemeron_table_list: Ptr<Worklist<Tagged<EphemeronHashTable>, 128>>,
        js_weak_refs_list: Ptr<Worklist<Tagged<JSWeakRef>, 64>>,
        weak_cells_list: Ptr<Worklist<Tagged<WeakCell>, 64>>,
        should_handle_weak_objects_weakly: bool,
        promote_all_young_objects: bool,
    ) {
        self.m().heap = heap;
        self.m().local_empty_chunks = WorklistLocal::new(empty_chunks);
        self.m().local_copied_list = WorklistLocal::new(copied_list);
        self.m().local_promoted_list = WorklistLocal::new(promoted_list);
        self.m().local_ephemeron_table_list = WorklistLocal::new(ephemeron_table_list);
        self.m().local_js_weak_refs_list = WorklistLocal::new(js_weak_refs_list);
        self.m().local_weak_cells_list = WorklistLocal::new(weak_cells_list);
        self.m().local_ephemeron_remembered_set = UnorderedMapI32FlatHashSet::new();
        self.m().local_surviving_new_large_objects = UnorderedMapMap::new();
        self.m().last_object = ScavengedObjectListEntry::new();
        self.m().last_object_list = Ptr::null();
        self.m().nesting = 0;
        self.m().max_nesting = 0;
        self.m().objects_since_interrupt = 0;
        self.m().delegate = Ptr::null();
        self.m().tasks = Ptr::null();
        self.m().copied_size = 0;
        self.m().promoted_size = 0;
        self.allocator.construct(heap, CompactionSpaceKind::CompactionSpaceForScavenge);
        self.m().rng = optional_3::<RandomNumberGenerator>::new();
        self.m().state = [0; 96];
        self.m().is_logging = is_logging;
        self.m().shared_string_table = FlagValues::SHARED_STRING_TABLE.to_value() && heap.isolate().has_shared_space();
        self.m().mark_shared_heap = heap.isolate().is_shared_space_isolate();
        self.m().shortcut_strings = heap.can_shortcut_strings_during_gc(GarbageCollector::SCAVENGER);
        self.m().should_handle_weak_objects_weakly = should_handle_weak_objects_weakly;
        self.m().promote_all_young_objects = promote_all_young_objects;
        rt::dcheck!(!heap.incremental_marking().is_marking());
        if V8_FLAGS.scavenger_chaos_mode.to_value() {
            self.rng.emplace::<isize, _>(Ptr::to(&mut self.heap.isolate().fuzzer_rng().next_int64()));
        }
    }

    #[inline]
    pub unsafe fn synchronize_page_access(
        &self,
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
    }
}

pub unsafe fn remembered_set_entry_needed(heap: Ptr<Heap>, slot: CompressedHeapObjectSlot) -> SlotCallbackResult {
    let mut heap_object = TaggedHeapObject::new();
    slot.deref().get_heap_object_with_result_weak(heap_object.p());
    // DCHECK(is_heap_object);
    // DCHECK(!HeapLayout::in_any_large_space(heap_object));
    let should_keep_slot = Heap::in_to_page_heap_object(heap_object)
        || (Heap::in_from_page_heap_object(heap_object)
            && !BasePage::from_heap_object_isolate(heap.isolate(), heap_object).will_be_promoted());
    if should_keep_slot { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
}

/// Saves the call for the many objects whose map knows the size.
#[inline(always)]
pub unsafe fn size_from_map(object: TaggedHeapObject, map: Tagged<Map>) -> SafeHeapObjectSize {
    let instance_size = map.instance_size();
    if instance_size != VARIABLE_SIZE_SENTINEL {
        return SafeHeapObjectSize::new(instance_size as u32);
    }
    object.safe_size_from_map(map)
}

#[inline(always)]
pub unsafe fn copy_fixed_size<const SIZE: usize>(dst: usize, src: usize) {
    mem_copy(Ptr::new(dst as *mut rt::c_void), Ptr::new(src as *mut rt::c_void), SIZE);
}

/// Copies everything but the map. Nearly all objects are small, and then a call
/// to memcpy takes longer than the copy itself.
#[inline(always)]
pub unsafe fn copy_object_body(target: TaggedHeapObject, source: TaggedHeapObject, object_size: SafeHeapObjectSize) {
    let dst = target.address().wrapping_add(TAGGED_SIZE as usize);
    let src = source.address().wrapping_add(TAGGED_SIZE as usize);
    let size = (*object_size.value_mut()).wrapping_sub(TAGGED_SIZE as u32);
    if size > MAX_INLINED_SIZE {
        Heap::copy_block(dst, src, SafeHeapObjectSize::from_copy(size));
    } else if size >= BLOCK_SIZE {
        // The last block may overlap the one before.
        let last = size.wrapping_sub(BLOCK_SIZE);
        let mut offset: u32 = 0;
        while offset < last {
            copy_fixed_size::<16>(dst.wrapping_add(offset as usize), src.wrapping_add(offset as usize));
            offset = offset.wrapping_add(BLOCK_SIZE);
        }
        copy_fixed_size::<16>(dst.wrapping_add(last as usize), src.wrapping_add(last as usize));
    } else if size >= INT64_SIZE as u32 {
        let last = size.wrapping_sub(INT64_SIZE as u32);
        copy_fixed_size::<8>(dst, src);
        copy_fixed_size::<8>(dst.wrapping_add(last as usize), src.wrapping_add(last as usize));
    } else {
        rt::dcheck!(TAGGED_SIZE as u32 == size);
        copy_fixed_size::<4>(dst, src);
    }
}

pub const MAX_INLINED_SIZE: u32 = 128;

pub const BLOCK_SIZE: u32 = (2 * INT64_SIZE) as u32;

impl Scavenger {
    /// Tries to allocate a new target and migrate `object` over to it. Returns
    /// nothing if the space could not be allocated. Otherwise the object was
    /// migrated and the `slot` was updated, independent of whether this migrate
    /// operation copied the object or some other racing operation succeeded. The
    /// result tells whether a remembered set still needs `slot`.
    #[inline(always)]
    pub unsafe fn try_migrate_object(
        &self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        source: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: impl Fn(TaggedHeapObject) + Copy,
    ) -> optional_2<SlotCallbackResult> {
        // GCMole suppression: try_migrate_object runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        // DCHECK_LE(static_cast<size_t>(object_size.value()), MemoryChunkLayout::allocatable_memory_in_data_page());
        let mut target = TaggedHeapObject::new();
        if !self
            .allocator
            .allocate(space, object_size, HeapObject::required_alignment(space, map))
            .to::<HeapObject, _>(target.p())
        {
            return optional_2::new();
        }
        // DCHECK(heap()->marking_state()->is_unmarked(target));
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !source.relaxed_compare_and_swap_map_word_forwarded(MapWord::from_map(map), target) {
            // Other task migrated the object.
            self.allocator.free_last(space, target, object_size);
            let map_word = source.map_word(RELAXED_LOAD);
            update_heap_object_reference_slot_compressed_heap_object_slot(slot, map_word.to_forwarding_address(source));
            self.synchronize_page_access(TaggedUnion::from_tagged_union_2::<HeapObjectReference>(slot.deref()));
            // DCHECK(!Heap::in_from_page(*slot));
            return optional_2::from_value(remembered_set_entry_needed(self.heap, slot));
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        target.set_map_word(map, RELAXED_STORE);
        copy_object_body(target, source, object_size);
        if self.is_logging {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            self.heap().on_move_event(source, target, *object_size.value_mut() as i32);
        }
        update_heap_object_reference_slot_compressed_heap_object_slot(slot, target);
        on_success(target);
        let result: SlotCallbackResult = if matches!(space, AllocationSpace::NEW_SPACE) {
            SlotCallbackResult::KEEP_SLOT
        } else {
            SlotCallbackResult::REMOVE_SLOT
        };
        // DCHECK_EQ(result, remembered_set_entry_needed(heap, slot));
        optional_2::from_value(result)
    }

    #[inline(always)]
    pub unsafe fn promote_object<const PROMOTION_HEAP_CHOICE: u32>(
        &self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> optional_2<SlotCallbackResult> {
        // DCHECK_GE(object_size.value(), Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE);
        let target_space: AllocationSpace = if PROMOTION_HEAP_CHOICE == PromotionHeapChoice::PromoteIntoLocalHeap as u32
        {
            AllocationSpace::OLD_SPACE
        } else {
            AllocationSpace::SHARED_SPACE
        };
        self.try_migrate_object(map, slot, object, object_size, target_space, move |target: TaggedHeapObject| {
            self.m().promoted_size = self.promoted_size.wrapping_add(*object_size.value() as usize);
            if matches!(object_fields, ObjectFields::MaybePointers) {
                self.set_last_object(
                    Ptr::to(&mut ScavengedObjectListEntry { heap_object: target, map, size: object_size }),
                    self.local_promoted_list.p(),
                );
            }
        })
    }

    /// Different cases for object evacuation.
    #[inline(always)]
    pub unsafe fn evacuate_object_default<const PROMOTION_HEAP_CHOICE: u32>(
        &self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        // Objects without pointers don't have to wait. They stay close to the object
        // that refers to them.
        if matches!(object_fields, ObjectFields::MaybePointers) {
            self.finish_last_object();
        }
        if self.handle_large_object(map, object, object_size, object_fields) {
            return SlotCallbackResult::REMOVE_SLOT;
        }
        // DCHECK_LE(static_cast<size_t>(object_size.value()), MemoryChunkLayout::allocatable_memory_in_data_page());
        if !self.should_be_promoted(object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            let result = self.semi_space_copy_object(map, slot, object, object_size, object_fields);
            if result.to_bool() {
                return *result.deref();
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        let result = self.promote_object::<PROMOTION_HEAP_CHOICE>(map, slot, object, object_size, object_fields);
        if result.to_bool() {
            return *result.deref();
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        let result = self.semi_space_copy_object(map, slot, object, object_size, object_fields);
        if result.to_bool() {
            return *result.deref();
        }
        self.heap().fatal_process_out_of_memory(c"Scavenger: semi-space copy".p())
    }

    pub unsafe fn record_js_weak_ref_if_needed<const A0: i32>(&self, js_weak_ref: Tagged<JSWeakRef>)
    where
        Self: ShouldRecordWeakObject<A0>,
    {
        if !self.should_handle_weak_objects_weakly() {
            return;
        }
        if <Self as ShouldRecordWeakObject<A0>>::should_record_weak_object(
            self,
            js_weak_ref.base,
            CompressedObjectSlot::from_tagged_impl(js_weak_ref.target.p().cast()),
        ) {
            self.local_js_weak_refs_list.push(js_weak_ref);
        }
    }

    pub unsafe fn record_weak_cell_if_needed<const A0: i32>(&self, weak_cell: Tagged<WeakCell>)
    where
        Self: ShouldRecordWeakObject<A0>,
    {
        if !self.should_handle_weak_objects_weakly() {
            return;
        }
        let should_record_for_target = <Self as ShouldRecordWeakObject<A0>>::should_record_weak_object(
            self,
            weak_cell.base,
            CompressedObjectSlot::from_tagged_impl(weak_cell.target.p().cast()),
        );
        let should_record_for_unregister_token_ = <Self as ShouldRecordWeakObject<A0>>::should_record_weak_object(
            self,
            weak_cell.base,
            CompressedObjectSlot::from_tagged_impl(weak_cell.unregister_token.p().cast()),
        );
        if should_record_for_target || should_record_for_unregister_token_ {
            self.local_weak_cells_list.push(weak_cell);
        }
    }

    /// Frees the buckets of the remembered set that had no slots when `page` was
    /// visited, or leaves that to the main thread if another task may be about to
    /// use them.
    pub unsafe fn free_empty_buckets<const TYPE: u32>(&self, page: Ptr<MutablePage>) {
        if page.possibly_empty_buckets().is_empty() {
            return;
        }
        // Nobody promotes objects into large pages, and nobody sweeps them.
        if page.is_large() {
            RememberedSet::<TYPE>::check_possibly_empty_buckets(page);
            return;
        }
        // A task that needs memory for promoted objects may sweep this page now, and
        // then it clears the slots in free memory.
        if page.sweeping_done() {
            let space = self.heap.paged_space(page.owner_identity() as i32).cast::<PagedSpaceBase>();
            // Freeing takes much longer than the rest, so it comes after the lock.
            rt::object!(removed_buckets = RemovedBuckets::construct());
            let _guard = rt::scoped(MutexGuard::new(space.mutex()));
            // A task that promotes objects into this page inserts slots. For that, its
            // compaction space has to take the page out of the space that it belongs
            // to.
            if page.owner() == space.cast() {
                RememberedSet::<TYPE>::remove_possibly_empty_buckets(page, removed_buckets);
                return;
            }
        }
        self.local_empty_chunks.push(page);
    }

    #[inline(always)]
    pub unsafe fn semi_space_copy_object(
        &self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> optional_2<SlotCallbackResult> {
        // DCHECK(heap()->allowed_to_be_migrated(map, object, NEW_SPACE));
        self.try_migrate_object(
            map,
            slot,
            object,
            object_size,
            AllocationSpace::NEW_SPACE,
            move |target: TaggedHeapObject| {
                self.m().copied_size = self.copied_size.wrapping_add(*object_size.value() as usize);
                if matches!(object_fields, ObjectFields::MaybePointers) {
                    self.set_last_object(
                        Ptr::to(&mut ScavengedObjectListEntry { heap_object: target, map, size: object_size }),
                        self.local_copied_list.p(),
                    );
                }
            },
        )
    }

    #[inline(always)]
    pub unsafe fn handle_large_object(
        &self,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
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
        if !MemoryChunk::from_heap_object_heap_object(object).in_new_large_object_space() {
            return false;
        }
        rt::dcheck!(matches!(
            BasePage::owner_identity(&*MutablePage::from_heap_object(self.heap.isolate(), object)),
            AllocationSpace::NEW_LO_SPACE
        ));
        if object.relaxed_compare_and_swap_map_word_forwarded(MapWord::from_map(map), object) {
            self.local_surviving_new_large_objects.insert_move(Ptr::to(&mut pair::with_u1(object, map)));
            self.m().promoted_size = self.promoted_size.wrapping_add(*object_size.value_mut() as usize);
            if matches!(object_fields, ObjectFields::MaybePointers) {
                // It is not copied, so there is no order to keep. And large objects are
                // worth sharing.
                self.local_promoted_list.push_newest(ScavengedObjectListEntry {
                    heap_object: object,
                    map,
                    size: object_size,
                });
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn should_be_promoted(&self, object_address: usize) -> bool {
        if self.promote_all_young_objects {
            return true;
        }
        if V8_FLAGS.scavenger_chaos_mode.to_value() {
            // DCHECK(rng.has_value());
            // DCHECK_LE(v8_flags.scavenger_chaos_mode_threshold, 100u);
            return V8_FLAGS.scavenger_chaos_mode_threshold.to_value()
                > self.rng.arrow_mut_2().next_int_with_max(100) as u32;
        }
        self.heap.semi_space_new_space().should_be_promoted(object_address)
    }

    #[inline]
    pub unsafe fn evacuate_thin_string(
        &self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: Tagged<ThinString>,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult {
        if self.shortcut_strings {
            let actual = <Tagged<String>>::from_tagged(object.actual());
            // ThinStrings always refer to internalized strings, which are always in old
            // space.
            // DCHECK(!HeapLayout::in_young_generation(actual));
            update_heap_object_reference_slot_compressed_heap_object_slot(slot, actual.base);
            object.set_map_word_forwarded(actual.base, RELAXED_STORE);
            return SlotCallbackResult::REMOVE_SLOT;
        }
        // DCHECK_EQ(ObjectFields::MaybePointers, Map::object_fields_from(map->visitor_id()));
        self.evacuate_object_default::<{ PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            map,
            slot,
            object.base,
            object_size,
            ObjectFields::MaybePointers,
        )
    }

    #[inline]
    pub unsafe fn evacuate_in_place_internalizable_string(
        &self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        object: Tagged<String>,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        // DCHECK(String::is_in_place_internalizable(map->instance_type()));
        // DCHECK_EQ(object_fields, Map::object_fields_from(map->visitor_id()));
        if self.shared_string_table {
            return self.evacuate_object_default::<{ PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>(
                map,
                slot,
                object.base,
                object_size,
                object_fields,
            );
        }
        self.evacuate_object_default::<{ PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            map,
            slot,
            object.base,
            object_size,
            object_fields,
        )
    }

    #[inline(always)]
    pub unsafe fn evacuate_object(
        &self,
        slot: CompressedHeapObjectSlot,
        map: Tagged<Map>,
        source: TaggedHeapObject,
    ) -> SlotCallbackResult {
        let size = size_from_map(source, map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = map.visitor_id();
        match visitor_id {
            VisitorId::VisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                // DCHECK(!(*slot).IsWeak());
                self.evacuate_thin_string(map, slot, unchecked_cast_heap_object(source), size)
            }
            VisitorId::VisitShortcutCandidate => self
                .evacuate_object_default::<{ PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
                    map,
                    slot,
                    source,
                    size,
                    Map::object_fields_from(visitor_id),
                ),
            // DCHECK(String::is_in_place_internalizable(map->instance_type()));
            VisitorId::VisitSeqOneByteString | VisitorId::VisitSeqTwoByteString => self
                .evacuate_in_place_internalizable_string(
                    map,
                    slot,
                    unchecked_cast_heap_object(source),
                    size,
                    Map::object_fields_from(VisitorId::VisitSeqOneByteString),
                ),
            _ => self.evacuate_object_default::<{ PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
                map,
                slot,
                source,
                size,
                Map::object_fields_from(visitor_id),
            ),
        }
    }

    pub unsafe fn evacuate_object_raw(
        p0: *mut Self,
        p1: CompressedHeapObjectSlot,
        p2: Tagged<Map>,
        p3: TaggedHeapObject,
    ) -> SlotCallbackResult {
        (*p0).evacuate_object(p1, p2, p3)
    }

    /// Scavenges an object |object| referenced from slot |p|. |object| is required
    /// to be in from space.
    pub unsafe fn scavenge_object_compressed_heap_object_slot(
        this: *mut Self,
        p: CompressedHeapObjectSlot,
        object: TaggedHeapObject,
    ) -> SlotCallbackResult {
        ready(this);
        // A slot of 8 bytes needs new lower halves only. 0 is `kYes`.
        scavenge_slot(this, rt::bit_cast(p), AllowShortcutCandidate::Yes as i32 == 0)
    }

    pub unsafe fn scavenge_object_full_heap_object_slot(
        this: *mut Self,
        p: FullHeapObjectSlot,
        object: TaggedHeapObject,
    ) -> SlotCallbackResult {
        ready(this);
        // A slot of 8 bytes needs new lower halves only. 0 is `kYes`.
        scavenge_slot(this, rt::bit_cast(p), AllowShortcutCandidate::Yes as i32 == 0)
    }

    /// Potentially scavenges an object referenced from |slot| if it is
    /// indeed a HeapObject and resides in from space.
    #[inline]
    pub unsafe fn check_and_scavenge_object(&self, heap: Ptr<Heap>, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        let object = slot.deref();
        if Heap::in_from_page_maybe_object(object) {
            let heap_object = object.get_heap_object_weak();
            let result = Self::scavenge_object_full_heap_object_slot(
                self.p().raw(),
                FullHeapObjectSlot::from_slot_base(slot.base),
                heap_object,
            );
            // DCHECK_IMPLIES(result == REMOVE_SLOT, !HeapLayout::in_young_generation((*slot).GetHeapObject()) ||
            //     MemoryChunk::from_heap_object((*slot).GetHeapObject()) ->is_large_page() ||
            //     BasePage::from_heap_object(heap->isolate(), (*slot).GetHeapObject()) ->will_be_promoted());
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

    #[inline(always)]
    pub unsafe fn should_record_weak_object_old(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool {
        // DCHECK(should_handle_weak_objects_weakly());
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(slot.load());
        // DCHECK_NE(NULL_ADDRESS, object.ptr());
        if !HeapLayout::in_young_generation_heap_object(object) {
            return false;
        }
        // DCHECK(Heap::in_from_page(object));
        let map_word = object.map_word(RELAXED_LOAD);
        if !map_word.is_forwarding_address() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object = map_word.to_forwarding_address(object);
        // DCHECK_IMPLIES(!HeapLayout::is_self_forwarded(object), !Heap::in_from_page(new_object));
        slot.store(TaggedObject::from_tagged_impl(new_object.base));
        // DCHECK_EQ(Age == ObjectAge::Old, heap_object_will_be_old(heap, host));
        // DCHECK(!HeapLayout::in_writable_shared_space(new_object));
        if HeapLayout::in_young_generation_heap_object(new_object) {
            // `host` is younger than `object`, but in rare cases `host`
            // could be promoted to old gen while `object` remains in young gen.
            // For such cases it is needed to update the old-to-new remembered set.
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(self.heap, host, slot.address());
        }
        false
    }

    #[inline(always)]
    pub unsafe fn should_record_weak_object_young(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool {
        // DCHECK(should_handle_weak_objects_weakly());
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(slot.load());
        // DCHECK_NE(NULL_ADDRESS, object.ptr());
        if !HeapLayout::in_young_generation_heap_object(object) {
            return false;
        }
        // DCHECK(Heap::in_from_page(object));
        let map_word = object.map_word(RELAXED_LOAD);
        if !map_word.is_forwarding_address() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object = map_word.to_forwarding_address(object);
        // DCHECK_IMPLIES(!HeapLayout::is_self_forwarded(object), !Heap::in_from_page(new_object));
        slot.store(TaggedObject::from_tagged_impl(new_object.base));
        // DCHECK_EQ(Age == ObjectAge::Old, heap_object_will_be_old(heap, host));
        false
    }
}

rt::forward!(Scavenger as ShouldRecordWeakObject<{ ObjectAge::Old as i32 }>: should_record_weak_object(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool = Self::should_record_weak_object_old);
rt::forward!(Scavenger as ShouldRecordWeakObject<{ ObjectAge::Young as i32 }>: should_record_weak_object(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool = Self::should_record_weak_object_young);

pub trait ShouldRecordWeakObject<const AGE: i32>: Sized {
    unsafe fn should_record_weak_object(&self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool;
}

impl Scavenger {
    pub unsafe fn remember_promoted_ephemeron(&self, mut table: Tagged<EphemeronHashTable>, index: i32) {
        let indices = self
            .local_ephemeron_remembered_set
            .emplace_ref_2(table.p(), Ptr::to(&mut rt::scoped(FlatHashSetI32Allocator::new()).0));
        raw_hash_set_2::<FlatHashSetPolicy<i32>>::insert::<i32, i32, Hash<i32>>(&indices.first.second, index);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Wakes more tasks if not all of them are here.
    #[inline(never)]
    pub unsafe fn call_others(&self) {
        if !self.tasks.all_entered() {
            self.delegate.notify_concurrency_increase();
        }
    }

    pub unsafe fn call_others_raw(p0: *mut Self) { (*p0).call_others() }

    /// For a page that was visited and may have buckets without slots.
    #[inline(never)]
    pub unsafe fn leave_empty_buckets(&self, page: Ptr<MutablePage>, type_: RememberedSetType) {
        // The patch gc-free-slot-buckets has a function that frees them here. Without
        // it, the main thread does that at the end.
        LeaveEmptyBucketsClosure { type_ }.call(self.p(), page);
    }

    pub unsafe fn leave_empty_buckets_raw(p0: *mut Self, p1: *mut MutablePage, p2: RememberedSetType) {
        (*p0).leave_empty_buckets(Ptr::new(p1), p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeaveEmptyBucketsClosure {
    pub type_: RememberedSetType,
}

impl LeaveEmptyBucketsClosure {
    /// The patch gc-free-slot-buckets has a function that frees them here. Without
    /// it, the main thread does that at the end.
    #[inline]
    pub unsafe fn call(&self, self_: Ptr<Scavenger>, page: Ptr<MutablePage>) {
        if matches!(self.type_, RememberedSetType::OLD_TO_NEW) {
            self_.free_empty_buckets::<{ RememberedSetType::OLD_TO_NEW as u32 }>(page);
        } else {
            // DCHECK_EQ(type, OLD_TO_NEW_BACKGROUND);
            self_.free_empty_buckets::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>(page);
        }
    }
}

impl Scavenger {
    /// The part of it for pages with code.
    #[inline(never)]
    pub unsafe fn scavenge_typed_slots(&self, page: Ptr<MutablePage>) {
        let record_old_to_shared_slots = self.heap.isolate().has_shared_space();
        let chunk = page.chunk_mut();
        rt::scoped!(VectorHeapObjectTagged, slot_updates = VectorHeapObjectTagged::new());
        // The code running write access to executable memory poses CFI attack
        // surface and needs to be kept to a minimum. So we do the iteration in
        // two rounds. First we iterate the slots and scavenge objects and in the
        // second round with write access, we only perform the pointer updates.
        let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed(page, {
            let slot_updates = slot_updates.p();
            move |slot_type: SlotType, slot_address: usize| -> SlotCallbackResult {
                let old_target = UpdateTypedSlotHelper::get_target_object(self.heap, slot_type, slot_address);
                let mut new_target = old_target;
                let slot = FullMaybeObjectSlot::from_tagged_impl(new_target.p().cast());
                let result = self.check_and_scavenge_object(self.heap(), slot);
                // DCHECK_IMPLIES(IsObjectInSlotShared(slot), result == REMOVE_SLOT);
                if matches!(result, SlotCallbackResult::REMOVE_SLOT) && record_old_to_shared_slots {
                    self.check_old_to_new_slot_for_shared_typed(chunk, page, slot_type, slot_address, slot.deref());
                }
                if new_target.base.ne(old_target.base) {
                    slot_updates
                        .emplace_back_with_3_args_2::<Ptr<TaggedHeapObject>, Ptr<SlotType>, Ptr<usize>, _, _, _>(
                            new_target,
                            slot_type,
                            slot_address,
                        );
                }
                result
            }
        });
        // Typed slots only exist in code objects. Since code is never young, it is
        // safe to release an empty typed slot set as no other scavenge thread will
        // attempt to promote to the page and write to the slot set.
        if typed_slot_count == 0 {
            page.release_typed_slot_set(RememberedSetType::OLD_TO_NEW);
        }
        rt::object!(
            WritableJitPage,
            jit_page = ThreadIsolation::lookup_writable_jit_page(page.area_start(), page.area_size())
        );
        for slot_update in rt::each(slot_updates.begin_mut().__i, slot_updates.end_mut().__i) {
            let mut new_target = *get_mut_0(slot_update);
            let slot_type = *get_mut_1(slot_update);
            let slot_address = *get_mut_2_2(slot_update);
            rt::object!(WritableJitAllocation, mut jit_allocation = jit_page.lookup_allocation_containing(slot_address));
            UpdateTypedSlotHelper::update_typed_slot(
                jit_allocation.p(),
                self.heap,
                slot_type,
                slot_address,
                move |slot: FullMaybeObjectSlot| -> SlotCallbackResult {
                    slot.store(TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(new_target));
                    SlotCallbackResult::KEEP_SLOT
                },
            );
        }
    }

    pub unsafe fn scavenge_typed_slots_raw(p0: *mut Self, p1: *mut MutablePage) {
        (*p0).scavenge_typed_slots(Ptr::new(p1))
    }

    /// Entry point for scavenging an old generation page. For scavenging single
    /// objects see RootScavengingVisitor and ScavengerCopiedObjectVisitor below.
    pub unsafe fn scavenge_page(this: *mut Self, page: *mut MutablePage) {
        ready(this);
        let is_shared = Isolate::has_shared_space_raw(Heap::isolate_raw(rt::Pointer::address((*this).heap)));
        visit_slots(this, page, RememberedSetType::OLD_TO_NEW, is_shared);
        if BasePage::is_executable_raw(page.cast()) {
            Self::scavenge_typed_slots_raw(this, page);
        }
        visit_slots(this, page, RememberedSetType::OLD_TO_NEW_BACKGROUND, is_shared);
    }

    /// Has to be called before scavenge_page() and Process(). From now on, objects
    /// are visited depth first, and work is shared with other `tasks` if there are
    /// any.
    pub unsafe fn start_processing(&self, delegate: Ptr<JobDelegate>, tasks: Ptr<ScavengerTasks>) {
        self.m().delegate = delegate;
        self.m().tasks = tasks;
        self.m().max_nesting = Self::MAX_NESTING;
    }

    /// Processes remaining work (=objects) after single objects have been
    /// manually scavenged using scavenge_object or check_and_scavenge_object.
    pub unsafe fn process(this: *mut Self) {
        ready(this);
        push_last_object(this);
        let copied = &raw mut (*this).local_copied_list;
        let promoted = &raw mut (*this).local_promoted_list;
        loop {
            run::<DEPTH_FIRST>(this, 0, 0);
            let mut entry = no_entry();
            if WorklistLocal::<ScavengedObjectListEntry, 256>::pop_newest_raw(promoted, &raw mut entry) {
                // C++'s entries in this list are old.
                let first = (&raw mut entry).cast::<u32>();
                if *first & TAG as u32 != 0 {
                    *first |= OLD;
                }
                *(new_entry(this) as *mut ScavengedObjectListEntry) = entry;
                continue;
            }
            give_stack(this);
            let found = WorklistLocal::<ScavengedObjectListEntry, 256>::steal_segment_raw(copied)
                || WorklistLocal::<ScavengedObjectListEntry, 256>::steal_segment_raw(promoted);
            take_stack(this);
            if !found {
                break;
            }
        }
    }

    /// Takes an object from the lists.
    pub unsafe fn pop_last_object(&self) -> bool {
        loop {
            if self.local_copied_list.pop_newest(self.last_object.p()) {
                self.m().last_object_list = self.local_copied_list.p();
                return true;
            }
            if self.local_promoted_list.pop_newest(self.last_object.p()) {
                self.m().last_object_list = self.local_promoted_list.p();
                return true;
            }
            if !(self.local_copied_list.steal_segment() || self.local_promoted_list.steal_segment()) {
                break;
            }
        }
        false
    }

    /// Visits the last object, then the last one that this has copied, and so on.
    #[inline(never)]
    pub unsafe fn visit_last_object(&self) {
        self.m().nesting = self.nesting.wrapping_add(1);
        loop {
            let entry = self.last_object;
            let is_copied = self.last_object_list == self.local_copied_list.p();
            self.m().last_object_list = Ptr::null();
            if is_copied {
                Ptr::to(&mut rt::scoped(ScavengerCopiedObjectVisitor::new(self.p())).0.base.base.base.base)
                    .visit_map_with_object_size_safe_heap_object_size(entry.map, entry.heap_object, entry.size);
            } else {
                Ptr::to(&mut rt::scoped(ScavengerPromotedObjectVisitor::new(self.p())).0.base.base.base.base)
                    .visit_map_with_object_size_safe_heap_object_size(entry.map, entry.heap_object, entry.size);
            }
            self.m().objects_since_interrupt = self.objects_since_interrupt.wrapping_add(1);
            if self.objects_since_interrupt >= Self::INTERRUPT_THRESHOLD {
                self.m().objects_since_interrupt = 0;
                if !self.tasks.is_null() {
                    self.share_work();
                }
                if self.max_nesting == 0 && !self.last_object_list.is_null() {
                    // Goes back to the objects that wait on the stack. Behind their other
                    // slots there is likely more work to share.
                    self.push_last_object();
                }
            }
            if self.last_object_list.is_null() {
                break;
            }
        }
        self.m().nesting = self.nesting.wrapping_sub(1);
    }

    #[inline(never)]
    pub unsafe fn push_last_object(&self) {
        self.last_object_list.push_newest(self.last_object);
        self.m().last_object_list = Ptr::null();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Makes sure that there is global work for idle tasks if possible.
    pub unsafe fn share_work(&self) {
        self.m().max_nesting = Self::MAX_NESTING;
        if !self.tasks.anyone_needs_work() {
            return;
        }
        if self.local_copied_list.is_global_empty()
            && self.local_promoted_list.is_global_empty()
            && !self.local_copied_list.share_oldest()
            && !self.local_promoted_list.share_oldest()
        {
            // Until the next call, all objects go to the lists.
            self.m().max_nesting = 0;
            return;
        }
        if !self.tasks.all_entered() {
            self.delegate.notify_concurrency_increase();
        }
    }

    /// Finalize the Scavenger. Needs to be called from the main thread.
    pub unsafe fn finalize(
        &self,
        surviving_new_large_objects: Ptr<vector<UnorderedMapMap, allocator<UnorderedMapMap>>>,
    ) {
        rt::dcheck!(self.last_object_list.is_null());
        let begin = self.local_ephemeron_remembered_set.begin_mut();
        let end = self.local_ephemeron_remembered_set.end_mut();
        while !eq(begin, end) {
            {
                let it = begin.deref();
                rt::temp!(t, FlatHashSetI32Allocator);
                self.heap().ephemeron_remembered_set().record_ephemeron_key_writes(it.first, {
                    t.p().construct_copy(it.second.p());
                    t.live()
                });
            }
            begin.inc();
        }
        self.heap().increment_new_space_surviving_object_size(self.copied_size);
        self.heap().increment_promoted_objects_size(self.promoted_size);
        surviving_new_large_objects
            .emplace_back_with_arg_2::<UnorderedMapMap, UnorderedMapMap>(self.local_surviving_new_large_objects.p());
        self.allocator.finalize();
        self.local_empty_chunks.publish();
        self.local_ephemeron_table_list.publish();
        self.local_js_weak_refs_list.publish();
        self.local_weak_cells_list.publish();
    }

    pub unsafe fn publish(this: *mut Self) {
        ready(this);
        push_last_object(this);
        give_stack(this);
        WorklistLocal::<ScavengedObjectListEntry, 256>::publish_raw(&raw mut (*this).local_copied_list);
        take_stack(this);
        WorklistLocal::<ScavengedObjectListEntry, 256>::publish_raw(&raw mut (*this).local_promoted_list);
    }

    pub unsafe fn add_ephemeron_hash_table(&self, table: Tagged<EphemeronHashTable>) {
        self.local_ephemeron_table_list.push(table);
    }

    #[inline]
    pub unsafe fn check_old_to_new_slot_for_shared_untyped(
        &self,
        chunk: Ptr<MemoryChunk>,
        page: Ptr<MutablePage>,
        slot: CompressedMaybeObjectSlot,
    ) {
        let object = slot.deref();
        let mut heap_object = TaggedHeapObject::new();
        if object.get_heap_object_with_result_weak(heap_object.p()) && HeapLayout::in_writable_shared_space(heap_object)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(page, (*chunk).offset(slot.address()));
        }
    }

    pub unsafe fn check_old_to_new_slot_for_shared_untyped_raw(
        p0: *mut Self,
        p1: *mut MemoryChunk,
        p2: *mut MutablePage,
        p3: CompressedMaybeObjectSlot,
    ) {
        (*p0).check_old_to_new_slot_for_shared_untyped(Ptr::new(p1), Ptr::new(p2), p3)
    }

    #[inline]
    pub unsafe fn check_old_to_new_slot_for_shared_typed(
        &self,
        chunk: Ptr<MemoryChunk>,
        page: Ptr<MutablePage>,
        slot_type: SlotType,
        slot_address: usize,
        new_target: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if new_target.get_heap_object_with_result_weak(heap_object.p())
            && HeapLayout::in_writable_shared_space(heap_object)
        {
            let offset = (*chunk).offset(slot_address);
            rt::dcheck!(offset < TypedSlots::MAX_OFFSET as usize);
            let _guard = rt::scoped(MutexGuard::from_mutex(page.mutex()));
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed(page, slot_type, offset as u32);
        }
    }

    /// Returns true if the object is a large young object, and false otherwise.
    pub unsafe fn promote_if_large_object(&self, object: TaggedHeapObject) -> bool {
        let map = object.map();
        self.handle_large_object(map, object, object.safe_size_from_map(map), Map::object_fields_from(map.visitor_id()))
    }

    pub unsafe fn pin_and_push_object(&self, metadata: Ptr<MutablePage>, object: TaggedHeapObject, map_word: MapWord) {
        rt::dcheck!(BasePage::contains(&*metadata, object.arrow().address()));
        rt::dcheck!(map_word.eq(object.arrow().map_word(RELAXED_LOAD)));
        let map = map_word.to_map();
        let object_size = object.safe_size_from_map(map);
        object.set_map_word_forwarded(object, RELAXED_STORE);
        rt::dcheck!(object.arrow().map_word(RELAXED_LOAD).is_forwarding_address());
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
        if metadata.will_be_promoted() {
            self.push_pinned_promoted_object(object, map, object_size);
        } else {
            Self::push_pinned_object(self.p().raw(), object, map, object_size);
        }
    }

    pub unsafe fn push_pinned_object(
        this: *mut Self,
        object: TaggedHeapObject,
        map: Tagged<Map>,
        object_size: SafeHeapObjectSize,
    ) {
        ready(this);
        let size = rt::bit_cast::<SafeHeapObjectSize, u32>(object_size);
        push_object(this, rt::bit_cast(object), 0, rt::bit_cast(map), size);
        (*this).copied_size = (*this).copied_size.wrapping_add(size as usize);
    }

    pub unsafe fn push_pinned_promoted_object(
        &self,
        object: TaggedHeapObject,
        map: Tagged<Map>,
        object_size: SafeHeapObjectSize,
    ) {
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
        rt::dcheck!(BasePage::from_heap_object_isolate(self.heap.isolate(), object).will_be_promoted());
        // DCHECK_EQ(object_size.value(), object->safe_size_from_map(map).value());
        self.local_promoted_list.push(ScavengedObjectListEntry { heap_object: object, map, size: object_size });
        self.m().promoted_size = self.promoted_size.wrapping_add(*object_size.value_mut() as usize);
    }
}

impl RootScavengeVisitor {
    pub unsafe fn visit_root_pointer(&self, root: Root, description: Ptr<i8>, p: FullObjectSlot) {
        // DCHECK(!HasWeakHeapObjectTag(*p));
        // DCHECK(!MapWord::IsPacked((*p).ptr()));
        self.scavenge_pointer(p);
    }

    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Copy all HeapObject pointers in [start, end)
        let p = start;
        while p.lt(end.base) {
            self.scavenge_pointer(p);
            p.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    pub unsafe fn scavenge_pointer(&self, p: FullObjectSlot) {
        let object = p.deref();
        // DCHECK(!HasWeakHeapObjectTag(object));
        // DCHECK(!MapWord::IsPacked(object.ptr()));
        if HeapLayout::in_young_generation(object) {
            Scavenger::scavenge_object_full_heap_object_slot(
                self.scavenger.raw(),
                FullHeapObjectSlot::from_slot_base(p.base),
                cast::<HeapObject, Object, _, _>(object),
            );
        }
    }

    pub unsafe fn construct(&self, scavenger: Ptr<Scavenger>) {
        *self.p().cast::<RootVisitor>().m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(ROOT_SCAVENGE_VISITOR_VTABLE));
        self.m().scavenger = scavenger;
    }

    pub unsafe fn destroy(&self) {
        Scavenger::publish(self.scavenger.raw());
        RootVisitor::destroy(self);
    }
}

const TAG: usize = 1;

/// Set in a weak reference.
const WEAK: u32 = 2;

/// The part of an address that all objects of a page share.
const PAGE: usize = !((1 << PAGE_SIZE_BITS) - 1);

/// What isn't a Smi and is below this is an object that is never young, or a cleared weak reference.
const FIRST: u32 = CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32;

/// An object of up to so many bytes has one bit for each of its words behind the map.
const SMALL: usize = 128;

/// Fields are looked at in blocks of so many bytes. A small object is also copied in such blocks, so behind its end there has to be room for one, in its old place and in its new one.
const BLOCK: usize = 32;

/// What has to be known about the objects with one visitor id, in one word:
/// - the lower half: which of the words behind the map are tagged fields. The last bit stands for all from there to the end,
/// - 8 bits each: where the length is if the map doesn't have the size, or 0 if C++ has to say it; the size of the header; the size of an element. The size is that of the header and
///   all elements, rounded up to 4,
/// - `IS_SHORT`: only the lower half of the length is one, the rest is a hash,
/// - two bits for which of them are special, and the last bit if some are.
type Kind = u64;

const fn array(tagged: u32, length_at: u64, header: u64, scale: u64) -> Kind {
    tagged as u64 | length_at << 32 | header << 40 | scale << 48
}

const ALL: u32 = !0;

const IS_SHORT: Kind = 1 << 56;

const IS_SPECIAL: Kind = 1 << 63;

/// Those whose header is longer than usual. A function has no fields for embedders, but C++'s visitor asks for them.
const LONG_FUNCTIONS: Kind = IS_SPECIAL | 1 << 61;

/// Those whose second half is empty: a string that only refers to another one goes away in a scavenge.
const SHORTCUTS: Kind = IS_SPECIAL | 1 << 62;

/// Objects of wasm: which fields are tagged is another thing for each map, see `wasm_kind`.
const OF_WASM: Kind = LONG_FUNCTIONS | SHORTCUTS;

/// The body has a visitor of its own, or the object needs more than a copy.
const EACH: Kind = IS_SPECIAL;

const fn kinds(strings_are_shared: bool) -> [Kind; 256] {
    let mut kinds = [EACH; 256];
    let mut id = 0;
    while id < VisitorId::DataOnlyVisitorIdCount as usize {
        kinds[id] = 0;
        id += 1;
    }
    kinds[VisitorId::VisitSeqOneByteString as usize] = if strings_are_shared { EACH } else { array(0, 8, 12, 1) };
    kinds[VisitorId::VisitSeqTwoByteString as usize] = if strings_are_shared { EACH } else { array(0, 8, 12, 2) };
    kinds[VisitorId::VisitFixedDoubleArray as usize] = array(0, 4, 8, 8);
    // The first word is the length.
    kinds[VisitorId::VisitFixedArray as usize] = array(ALL - 1, 4, 8, 4);
    // These have a Smi there, twice the length.
    kinds[VisitorId::VisitContext as usize] = array(ALL - 1, 4, 8, 2);
    kinds[VisitorId::VisitPropertyArray as usize] = array(ALL - 1, 4, 8, 2) | IS_SHORT;
    kinds[VisitorId::VisitJSObjectFast as usize] = ALL as u64;
    kinds[VisitorId::VisitStruct as usize] = ALL as u64;
    // Behind the hash and the length.
    kinds[VisitorId::VisitConsString as usize] = (ALL - 3) as u64;
    kinds[VisitorId::VisitSlicedString as usize] = (ALL - 3) as u64;
    kinds[VisitorId::VisitShortcutCandidate as usize] = (ALL - 3) as u64 | SHORTCUTS;
    // The third word is the handle of its code. In a function of more than `SMALL` bytes it is looked at like a field, and passes for a Smi, since its last 8 bits are 0.
    kinds[VisitorId::VisitJSFunction as usize] = (ALL - 4) as u64 | LONG_FUNCTIONS;
    kinds[VisitorId::VisitWasmStruct as usize] = OF_WASM;
    kinds[VisitorId::VisitWasmArray as usize] = OF_WASM;
    kinds
}

static KINDS: [Kind; 256] = kinds(false);

static KINDS_WITH_SHARED_STRINGS: [Kind; 256] = kinds(true);

/// An object in its new place whose fields wait until the ones behind its other fields are done. This lies in the same lists as C++'s entries for whole objects, and is known by its
/// first word: theirs is an object with its tag. Addresses are without their upper half, as in the heap.
#[derive(Clone, Copy)]
#[repr(C)]
struct Fields {
    /// The word that the first bit of `words` stands for. `OLD` is added if the object is in the old generation now.
    at: u32,
    /// Those that may refer to a young object.
    words: u32,
    /// Of a long object: where it ends, and in the lower half how far its old place is from there. An object with its tag: it stays in its place. The blocks behind that of `at` wait.
    more: u64,
}

const OLD: u32 = 2;

/// The size of C++'s entries, and of what stands in front of them in a segment.
const ENTRY: usize = 24;

const HEADER: usize = 16;

/// What stays the same for all objects, the stack, and what is seldom needed about the object whose fields are looked at.
#[repr(C)]
struct State {
    /// The upper half of all addresses.
    cage: usize,
    kinds: *const Kind,
    /// Flags of pages whose objects C++ takes.
    left_to_cpp: usize,
    /// Flags of pages whose objects are old enough. On the page of the age mark that are those before it, `rest` bytes of it aren't.
    old_enough: usize,
    age_mark: usize,
    rest: usize,
    /// Where objects go: in the new space, in the old space.
    areas: [*mut LinearAllocationArea; 2],
    /// The segment of the list that has the newest entries. Those before `first` are done: it is `start` but for `BREADTH_FIRST`.
    next: usize,
    start: usize,
    end: usize,
    first: usize,
    /// As in `Fields`, 0 for small objects.
    more: u64,
    /// Where `open` starts.
    base: usize,
    /// `OLD`, 0, or `SLOT` if it is no object but a single slot, for which `stays_young` says how it went.
    is_old: u32,
    stays_young: bool,
    /// A string that only refers to another one goes away, and what refers to it refers to the other one.
    takes_shortcuts: bool,
    empty_string: u32,
    /// So many more objects, then it's time to look for idle tasks.
    countdown: u32,
    /// There were some at the last look, and little to give them.
    others_wait: bool,
    of_wasm: [KindOfMap; 32],
}

#[derive(Clone, Copy)]
#[repr(C)]
struct KindOfMap {
    map: usize,
    kind: Kind,
}

const SLOT: u32 = 4;

/// What is taken for granted about C++'s classes.
const LAYOUT: () = {
    assert!(size_of::<State>() <= 96 * 8);
    // `run` adds to one of these two by an index.
    assert!(core::mem::offset_of!(Scavenger, promoted_size) == core::mem::offset_of!(Scavenger, copied_size) + 8);
    assert!(
        size_of::<ScavengedObjectListEntry>() == ENTRY
            && size_of::<Fields>() <= ENTRY
            && size_of::<WorklistSegment<ScavengedObjectListEntry, 256>>() == HEADER
    );
};

#[inline(always)]
unsafe fn state_of(this: *mut Scavenger) -> *mut State { (&raw mut (*this).state).cast() }

#[cold]
#[inline(never)]
unsafe fn begin(this: *mut Scavenger) {
    let () = LAYOUT;
    let allocator = &raw mut (*this).allocator;
    let mut left_to_cpp = MemoryChunkFlag::LARGE_PAGE as usize;
    if (*this).is_logging || (*V8_FLAGS.p()).scavenger_chaos_mode.to_value() {
        left_to_cpp = MemoryChunkFlag::FROM_PAGE as usize;
    }
    let mut old_enough = MemoryChunkFlag::FROM_PAGE as usize;
    let (mut age_mark, mut rest) = (0, 0);
    if !(*this).promote_all_young_objects {
        old_enough = MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK as usize;
        age_mark = (*Heap::semi_space_new_space_raw(rt::Pointer::address((*this).heap))).age_mark;
        // It may be the end of its page.
        rest = (age_mark.wrapping_sub(1) & PAGE).wrapping_sub(PAGE).wrapping_sub(age_mark);
    }
    let state = state_of(this);
    (*state).kinds = if (*this).shared_string_table {
        (&raw const KINDS_WITH_SHARED_STRINGS).cast()
    } else {
        (&raw const KINDS).cast()
    };
    (*state).left_to_cpp = left_to_cpp;
    (*state).old_enough = old_enough;
    (*state).age_mark = age_mark;
    (*state).rest = rest;
    (*state).areas = [
        rt::Pointer::address((*EvacuationAllocator::new_space_allocator_raw(allocator)).allocation_info),
        rt::Pointer::address((*EvacuationAllocator::old_space_allocator_raw(allocator)).allocation_info),
    ];
    (*state).more = 0;
    (*state).is_old = 0;
    (*state).takes_shortcuts = (*this).shortcut_strings;
    (*state).empty_string =
        rt::bit_cast::<_, usize>(ReadOnlyRoots::new_raw(rt::Pointer::address((*this).heap)).empty_string()) as u32;
    (*state).countdown = Scavenger::INTERRUPT_THRESHOLD as u32;
    (*state).cage = V8HeapCompressionScheme::base();
    take_stack(this);
}

#[inline(always)]
unsafe fn ready(this: *mut Scavenger) -> *mut State {
    let state = state_of(this);
    if (*state).cage == 0 {
        begin(this);
    }
    state
}

/// C++ can work with the list again.
#[inline(never)]
unsafe fn give_stack(this: *mut Scavenger) {
    let state = state_of(this);
    // C++'s empty segment is a constant.
    if (*state).start != (*state).end {
        (*(*this).local_copied_list.push_segment).index = ((*state).next.wrapping_sub((*state).start) / ENTRY) as u16;
    }
}

/// Now the list's newest segment is the stack.
#[inline(never)]
unsafe fn take_stack(this: *mut Scavenger) {
    let state = state_of(this);
    let segment = rt::Pointer::address((*this).local_copied_list.push_segment);
    let start = (segment as usize).wrapping_add(HEADER);
    (*state).start = start;
    (*state).first = start;
    (*state).next = start.wrapping_add(((*segment).index as usize).wrapping_mul(ENTRY));
    (*state).end = start.wrapping_add(((*segment).capacity as usize).wrapping_mul(ENTRY));
}

#[inline(always)]
unsafe fn no_entry() -> ScavengedObjectListEntry {
    ScavengedObjectListEntry { heap_object: rt::bit_cast(0usize), map: rt::bit_cast(0usize), size: rt::bit_cast(0u32) }
}

/// Takes out what is done.
#[inline(never)]
unsafe fn close_gap(state: *mut State) {
    let (start, first) = ((*state).start, (*state).first);
    if first != start {
        let bytes = (*state).next.wrapping_sub(first);
        rt::mem::memmove(at(start, 0), at(first, 0), bytes);
        (*state).first = start;
        (*state).next = start.wrapping_add(bytes);
    }
}

#[cold]
#[inline(never)]
unsafe fn make_room(this: *mut Scavenger) {
    close_gap(state_of(this));
    if (*state_of(this)).next != (*state_of(this)).end {
        return;
    }
    give_stack(this);
    WorklistLocal::<ScavengedObjectListEntry, 256>::push_newest_raw(&raw mut (*this).local_copied_list, no_entry());
    take_stack(this);
    let state = state_of(this);
    (*state).next = (*state).next.wrapping_sub(ENTRY);
}

/// The place for one more entry.
#[inline(always)]
unsafe fn new_entry(this: *mut Scavenger) -> usize {
    let state = state_of(this);
    if (*state).next == (*state).end {
        make_room(this);
    }
    let entry = (*state).next;
    (*state).next = entry.wrapping_add(ENTRY);
    entry
}

#[inline(always)]
unsafe fn push(this: *mut Scavenger, place: usize, old: u32, words: u32, more: u64) {
    let entry = new_entry(this);
    *(entry as *mut u32) = place as u32 | old;
    *at(entry, 4) = words;
    *at(entry, 8) = more;
}

/// A whole object that is in its new place already. `old` is `OLD` or 0.
#[inline(never)]
unsafe fn push_object(this: *mut Scavenger, object: usize, old: usize, map: usize, size: u32) {
    let entry = new_entry(this);
    *(entry as *mut usize) = object | old;
    *at(entry, 8) = map;
    *at(entry, 16) = size;
}

/// The object that C++ has just copied. Returns false if there is none that needs a visit.
#[inline(never)]
unsafe fn push_last_object(this: *mut Scavenger) -> bool {
    let list = rt::Pointer::address((*this).last_object_list);
    if list.is_null() {
        return false;
    }
    (*this).last_object_list = rt::Pointer::make(core::ptr::null_mut());
    let old = if list == &raw mut (*this).local_promoted_list { OLD as usize } else { 0 };
    let entry = &raw const (*this).last_object;
    push_object(
        this,
        rt::bit_cast((*entry).heap_object),
        old,
        rt::bit_cast((*entry).map),
        rt::bit_cast::<SafeHeapObjectSize, u32>((*entry).size),
    );
    true
}

/// The list has older entries than those of the stack.
#[cold]
#[inline(never)]
unsafe fn get_older_entries(this: *mut Scavenger) {
    give_stack(this);
    let mut entry = no_entry();
    let found = WorklistLocal::<ScavengedObjectListEntry, 256>::pop_newest_raw(
        &raw mut (*this).local_copied_list,
        &raw mut entry,
    );
    take_stack(this);
    if found {
        *(new_entry(this) as *mut ScavengedObjectListEntry) = entry;
    }
}

/// The optimizer checks each `+` of Rust, and these can't overflow.
#[inline(always)]
fn at<T>(address: usize, offset: usize) -> *mut T { address.wrapping_add(offset) as *mut T }

/// Of an object with its tag.
#[inline(always)]
fn field<T>(object: usize, offset: usize) -> *mut T { object.wrapping_add(offset).wrapping_sub(TAG) as *mut T }

#[inline(always)]
unsafe fn flags_of(object: usize) -> usize { *((object & PAGE) as *const usize) }

#[inline(always)]
unsafe fn kind_of(state: *const State, map: usize) -> Kind {
    *(*state).kinds.wrapping_add(*(&raw const (*field::<Map>(map, 0)).visitor_id).cast::<u8>() as usize)
}

/// What stands in place of an object's map if what refers to it shall refer to `target`: half of the way from here to there. `target` has only the lower half of an address, but the way
/// has 33 bits, since the heap can be larger than 2 GB.
#[inline(always)]
unsafe fn way_to(state: *const State, target: u32, object: usize) -> u32 {
    ((*state).cage.wrapping_add(target as usize).wrapping_sub(object) >> 1) as u32
}

/// A string that only refers to another one goes away, and its slot gets the other one: `Scavenger::EvacuateShortcutCandidate`. That is what flattening leaves of a string that was
/// put together.
#[inline(never)]
unsafe fn shorten(this: *mut Scavenger, slot: usize, object: usize) -> SlotCallbackResult {
    let first = rt::bit_cast::<_, u32>((*field::<ConsString>(object, 0)).first);
    *(slot as *mut u32) = first;
    let flags = flags_of((*state_of(this)).cage.wrapping_add(first as usize));
    let mut result = SlotCallbackResult::REMOVE_SLOT;
    if flags & (MemoryChunkFlag::FROM_PAGE as usize | MemoryChunkFlag::TO_PAGE as usize) != 0 {
        result = scavenge_slot(this, slot, false);
    }
    rt::atomic_store(field::<u32>(object, 0), way_to(state_of(this), *(slot as *const u32), object), rt::RELAXED);
    result
}

/// C++ does it from the start: nothing has happened to the object yet.
#[cold]
#[inline(never)]
unsafe fn leave_to_cpp(this: *mut Scavenger, slot: usize, object: usize, map: usize) -> SlotCallbackResult {
    let state = state_of(this);
    // It may come back for another object.
    let (is_old, more) = ((*state).is_old, (*state).more);
    let kind = kind_of(state, map);
    let result = if kind >> 61 == SHORTCUTS >> 61 && is_special(state, kind, object, map) {
        shorten(this, slot, object)
    } else if (*state).takes_shortcuts
        && *(&raw const (*field::<Map>(map, 0)).visitor_id).cast::<u8>() == VisitorId::VisitThinString as u8
    {
        // `Scavenger::EvacuateThinString`. The other string is old, since it is an internalized one.
        let actual = rt::bit_cast::<_, u32>((*field::<ThinString>(object, 0)).actual);
        *(slot as *mut u32) = actual;
        rt::atomic_store(field::<u32>(object, 0), way_to(state, actual, object), rt::RELAXED);
        SlotCallbackResult::REMOVE_SLOT
    } else {
        // It has no string to shorten.
        Scavenger::evacuate_object_raw(this, rt::bit_cast(slot), rt::bit_cast(map), rt::bit_cast(object))
    };
    (*state).is_old = is_old;
    (*state).more = more;
    result
}

/// An object that is its own copy: a large one, or one that must not move.
#[cold]
#[inline(never)]
unsafe fn stays(this: *mut Scavenger, object: usize) -> SlotCallbackResult {
    let page =
        BasePage::from_heap_object_raw(Heap::isolate_raw(rt::Pointer::address((*this).heap)), rt::bit_cast(object));
    if BasePage::will_be_promoted_raw(page) || BasePage::is_large_raw(page) {
        SlotCallbackResult::REMOVE_SLOT
    } else {
        SlotCallbackResult::KEEP_SLOT
    }
}

#[cold]
#[inline(never)]
unsafe fn size_by_cpp(object: usize, map: usize) -> usize {
    HeapObject::size_from_map_raw(field::<HeapObject>(object, 0), rt::bit_cast(map)) as u32 as usize
}

#[inline(always)]
unsafe fn check_size(_object: usize, _map: usize, _size: usize) {}

#[inline(always)]
unsafe fn check_fields(_this: *mut Scavenger, _to: usize, _from: usize, _map: usize, _tagged: u32) {}

#[inline(always)]
unsafe fn is_special(state: *const State, kind: Kind, object: usize, map: usize) -> bool {
    if kind >> 61 == SHORTCUTS >> 61 {
        rt::bit_cast::<_, u32>((*field::<ConsString>(object, 0)).second) == (*state).empty_string
            && (*state).takes_shortcuts
    } else if kind >> 61 == LONG_FUNCTIONS >> 61 {
        // The header has 7 or 8 words.
        *(&raw const (*field::<Map>(map, 0)).inobject_properties_start_or_constructor_function_index).cast::<u8>() > 8
    } else {
        true
    }
}

/// The kind of a struct or an array of wasm, as if there was an entry of `KINDS` for each map. Those with fields behind the first 31 words are left to C++.
#[inline(never)]
unsafe fn wasm_kind(state: *mut State, map: usize) -> Kind {
    let known = (&raw mut (*state).of_wasm)
        .cast::<KindOfMap>()
        .wrapping_add(((map as u32).wrapping_mul(0x9e37_79b1) >> 27) as usize);
    if (*known).map != map {
        (*known).kind = find_wasm_kind(map);
        (*known).map = map;
    }
    (*known).kind
}

#[cold]
#[inline(never)]
unsafe fn find_wasm_kind(map: usize) -> Kind {
    let words_before = |offset: usize| (offset / 4 - 1) as u32;
    if *(&raw const (*field::<Map>(map, 0)).visitor_id).cast::<u8>() == VisitorId::VisitWasmArray as u8 {
        let header = WasmArray::header_size_with_map(rt::bit_cast(map)) as usize;
        let element: ValueTypeBase = rt::bit_cast(WasmArray::gc_safe_element_type(rt::bit_cast(map)));
        let tagged = if ValueTypeBase::is_ref_raw(element) { ALL << words_before(header) } else { 0 };
        return array(
            tagged,
            core::mem::offset_of!(WasmArray, length) as u64,
            header as u64,
            WasmArray::decode_element_size_from_map(rt::bit_cast(map)) as u64,
        );
    }
    let size = WasmStruct::gc_safe_size(rt::bit_cast(map)) as usize;
    if size > SMALL {
        return EACH;
    }
    let type_: *const StructTypeBase = WasmStruct::gc_safe_type_raw(rt::bit_cast(map)).cast();
    let mut tagged = 0;
    if StructTypeBase::is_descriptor_raw(type_) {
        tagged |= 1 << words_before(WasmStruct::HEADER_SIZE as usize);
    }
    for i in 0..StructTypeBase::field_count_raw(type_) {
        if ValueTypeBase::is_ref_raw(StructTypeBase::field_raw(type_, i)) {
            tagged |= 1
                << words_before(WasmStruct::HEADER_SIZE as usize + StructTypeBase::field_offset_raw(type_, i) as usize);
        }
    }
    // Its size is that of a header and of no elements.
    array(tagged, 4, size as u64, 0)
}

/// Of an object whose map doesn't say it.
#[inline(always)]
unsafe fn variable_size(kind: Kind, object: usize, map: usize) -> usize {
    let length_at = (kind >> 32) as u8 as usize;
    if length_at == 0 {
        return size_by_cpp(object, map);
    }
    let mut length = *field::<u32>(object, length_at);
    if kind & IS_SHORT != 0 {
        length &= (PropertyArray::MAX_LENGTH as u32) << 1;
    }
    (length.wrapping_mul((kind >> 48) as u8 as u32).wrapping_add((kind >> 40) as u8 as u32).wrapping_add(3) & !3)
        as usize
}

/// A bit for each of 8 words that is neither a Smi nor below `FIRST`.
#[inline(always)]
unsafe fn pointers_in(words: rt::x86::__m256i) -> u32 {
    let first = rt::x86::_mm256_set1_epi32(FIRST as i32);
    let is_high = rt::x86::_mm256_cmpeq_epi32(rt::x86::_mm256_min_epu32(words, first), first);
    rt::x86::_mm256_movemask_ps(rt::x86::_mm256_castsi256_ps(rt::x86::_mm256_and_si256(
        is_high,
        rt::x86::_mm256_slli_epi32(words, 31),
    ))) as u32
}

#[inline(always)]
unsafe fn copy_block(to: usize, from: usize) -> u32 {
    let words = rt::x86::_mm256_loadu_si256(from as *const _);
    rt::x86::_mm256_storeu_si256(to as *mut _, words);
    pointers_in(words)
}

/// A small object at the end of its page.
#[cold]
#[inline(never)]
unsafe fn copy_words(to: usize, from: usize, size: usize) -> u32 {
    let mut found = 0;
    let mut offset = 4;
    while offset < size {
        let word = *at::<u32>(from, offset);
        *at(to, offset) = word;
        found |= ((word >= FIRST && word & TAG as u32 != 0) as u32).wrapping_shl((offset as u32 / 4).wrapping_sub(1));
        offset = offset.wrapping_add(4);
    }
    found
}

/// Copies an object of more than `SMALL` bytes, but not its map.
#[inline(always)]
unsafe fn copy_data(to: usize, from: usize, size: usize) {
    if size > 512 {
        rt::mem::memcpy(at(to, 4), at(from, 4), size.wrapping_sub(4));
        return;
    }
    let last = size.wrapping_sub(BLOCK);
    let mut offset = 4;
    while offset < last {
        rt::x86::_mm256_storeu_si256(at(to, offset), rt::x86::_mm256_loadu_si256(at(from, offset)));
        offset = offset.wrapping_add(BLOCK);
    }
    rt::x86::_mm256_storeu_si256(at(to, last), rt::x86::_mm256_loadu_si256(at(from, last)));
}

/// How many words there are from here to the next block.
#[inline(always)]
fn words_to_block(address: usize) -> u32 { (address as u32).wrapping_neg() % BLOCK as u32 / 4 }

/// The slot of an old object needs a record if its object stays young, or is in the space that isolates share.
#[inline(never)]
unsafe fn record(this: *mut Scavenger, slot: usize, result: SlotCallbackResult) {
    let state = state_of(this);
    if (*state).is_old == SLOT {
        (*state).stays_young = result == SlotCallbackResult::KEEP_SLOT;
        return;
    }
    // The object's page is what counts, so for all but large objects the slot's own address will do.
    let host = if (*state).more as usize & TAG != 0 {
        (*state).cage.wrapping_add((*state).more as u32 as usize)
    } else {
        slot.wrapping_add(TAG)
    };
    if result == SlotCallbackResult::KEEP_SLOT {
        add_to_remembered_set_raw::<{ RememberedSetType::OLD_TO_NEW as u32 }>(
            rt::Pointer::address((*this).heap),
            rt::bit_cast(host),
            slot,
        );
    } else if flags_of((*state).cage.wrapping_add(*(slot as *const u32) as usize))
        & MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize
        != 0
    {
        add_to_remembered_set_raw::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(
            rt::Pointer::address((*this).heap),
            rt::bit_cast(host),
            slot,
        );
    }
}

/// What a visitor of C++'s has put on the stack since `next` was there, turned around, so that what is behind the first slot goes first. A program can see that: the order of its
/// finalizers is the one in which its weak references were found. In C++ the second object isn't even copied before that, so one that is behind both slots has its turn a little
/// earlier there: 2 of 3,000 random programs see it (tests/fuzz/finalizers.js), and before this 1 of 11 saw another order.
unsafe fn turn_around(state: *mut State, start: usize, next: usize) {
    if (*state).start != start {
        // The stack was full, and the older ones are in the list now.
        return;
    }
    let (mut low, mut high) = (next, (*state).next.wrapping_sub(ENTRY));
    while low < high {
        let (first, last) = (*at::<[usize; 3]>(low, 0), *at::<[usize; 3]>(high, 0));
        *at(low, 0) = last;
        *at(high, 0) = first;
        low = low.wrapping_add(ENTRY);
        high = high.wrapping_sub(ENTRY);
    }
}

/// Goes to the first fields of an object that has all of them already: what `State` has about it is set, and the words are the result. If the body has a visitor of its own, that
/// is called, and there is nothing left to do.
#[inline(never)]
unsafe fn open(this: *mut Scavenger, entry: *const ScavengedObjectListEntry) -> u32 {
    let state = state_of(this);
    let (map, size) = ((*entry).map, (*entry).size);
    let object = rt::bit_cast::<_, usize>((*entry).heap_object);
    let old = object & OLD as usize;
    let object = object ^ old;
    let bytes = rt::bit_cast::<SafeHeapObjectSize, u32>(size) as usize;
    let kind = kind_of(state, rt::bit_cast(map));
    check_size(object, rt::bit_cast(map), bytes);
    (*state).more = 0;
    if kind & IS_SPECIAL != 0 {
        let (start, next) = ((*state).start, (*state).next);
        if old != 0 {
            let mut visitor = ScavengerPromotedObjectVisitor::new_raw(this);
            HeapVisitor::<ScavengerPromotedObjectVisitor>::visit_raw(
                (&raw mut visitor).cast(),
                map,
                rt::bit_cast(object),
                size,
            );
        } else {
            let mut visitor = ScavengerCopiedObjectVisitor::new_raw(this);
            HeapVisitor::<ScavengerCopiedObjectVisitor>::visit_raw(
                (&raw mut visitor).cast(),
                map,
                rt::bit_cast(object),
                size,
            );
        }
        if entry as usize == next {
            // It was the newest entry. (With `BREADTH_FIRST` it is the oldest one, and what is behind the first slot goes first anyway.)
            turn_around(state, start, next);
        }
        return 0;
    }
    check_fields(this, object.wrapping_sub(TAG), object.wrapping_sub(TAG), rt::bit_cast(map), kind as u32);
    if kind as u32 == 0 {
        // C++ also has arrays of doubles in its lists.
        return 0;
    }
    (*state).is_old = old as u32;
    let place = object.wrapping_sub(TAG);
    (*state).base = place;
    let mut count = (bytes as u32 / 4).wrapping_sub(1);
    if bytes > SMALL {
        count = words_to_block(place.wrapping_add(4));
        (*state).more = (place.wrapping_add(bytes) as u32 as u64) << 32 | object as u32 as u64;
    }
    let mut found = 0;
    for i in 0..count {
        let word = *at::<u32>(place, (i as usize).wrapping_mul(4).wrapping_add(4));
        found |= ((word >= FIRST && word & TAG as u32 != 0) as u32).wrapping_shl(i);
    }
    (found & kind as u32) << 1
}

/// Looks for idle tasks. If there are some, they get every second entry. The oldest one stays here: often it is the way to nearly all that is left, and whoever gives it away has
/// nothing to do soon after, and has to wait for a part of it. If only a few wait, the next objects are copied breadth first, so that there are more of them. All that is left to do is
/// on the stack, before and after.
#[cold]
#[inline(never)]
unsafe fn share(this: *mut Scavenger) {
    let state = state_of(this);
    let tasks = rt::Pointer::address((*this).tasks);
    (*state).more = 0;
    (*state).others_wait = false;
    if tasks.is_null() {
        (*state).countdown = !0;
        return;
    }
    if ScavengerTasks::anyone_needs_work_raw(tasks) {
        let list = &raw mut (*this).local_copied_list;
        if WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty_raw(list)
            && WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty_raw(
                &raw const (*this).local_promoted_list,
            )
        {
            if (*(*list).pop_segment).index == 0
                && ((*state).next.wrapping_sub((*state).start) as usize) < ENTRIES_TO_SHARE * ENTRY
            {
                (*state).countdown = OBJECTS_TO_SHARE;
                run::<BREADTH_FIRST>(this, 0, 0);
                (*state).more = 0;
                close_gap(state);
            }
            let given = give(this);
            (*state).others_wait = given < ENTRIES_TO_SHARE / 2;
            if given == 0 {
                (*state).countdown = Scavenger::INTERRUPT_THRESHOLD as u32;
                return;
            }
        }
        Scavenger::call_others_raw(this);
    }
    (*state).countdown = Scavenger::INTERRUPT_THRESHOLD as u32;
}

const ENTRIES_TO_SHARE: usize = 32;

const OBJECTS_TO_SHARE: u32 = 64;

/// A long array that has so many bytes left is work for two.
const LONG: i32 = 1024;

/// Gives half of the older entries to other tasks. Returns how many.
#[inline(never)]
unsafe fn give(this: *mut Scavenger) -> usize {
    give_stack(this);
    let list = &raw mut (*this).local_copied_list;
    let mut from = rt::Pointer::address((*list).pop_segment);
    if (*from).index == 0 {
        from = rt::Pointer::address((*list).push_segment);
    }
    let count = (*from).index as usize;
    if count == 0 {
        return 0;
    }
    let segment = WorklistLocal::<ScavengedObjectListEntry, 256>::new_segment_raw(list);
    let (old, new) = (
        (from as usize).wrapping_add(HEADER) as *mut ScavengedObjectListEntry,
        (segment as usize).wrapping_add(HEADER) as *mut ScavengedObjectListEntry,
    );
    // A segment is as large as `malloc` made it, so they need not be equal.
    let room = (*segment.cast::<SegmentBase>()).capacity as usize;
    let (mut kept, mut given) = (0, 0);
    for i in 0..count {
        let mut entry = *old.wrapping_add(i);
        if given == room {
            *old.wrapping_add(kept) = entry;
            kept = kept.wrapping_add(1);
            continue;
        }
        if i % 2 != 0 {
            *new.wrapping_add(given) = entry;
            given = given.wrapping_add(1);
            continue;
        }
        let fields = (&raw mut entry).cast::<Fields>();
        let (place, more) = ((*fields).at, (*fields).more);
        if place & TAG as u32 == 0 && more != 0 {
            let next = (place & !(BLOCK as u32 - 1)).wrapping_add(BLOCK as u32);
            let left = ((more >> 32) as u32).wrapping_sub(next) as i32;
            if left >= LONG {
                // Others get the second half of what is left of it.
                let half = next.wrapping_add(left as u32 / 2 & !(BLOCK as u32 - 1));
                (*fields).more = (half as u64) << 32 | more as u32 as u64;
                *new.wrapping_add(given).cast::<Fields>() =
                    Fields { at: half.wrapping_sub(BLOCK as u32) | place & OLD, words: 0, more };
                given = given.wrapping_add(1);
            }
        }
        *old.wrapping_add(kept) = entry;
        kept = kept.wrapping_add(1);
    }
    (*from).index = kept as u16;
    (*segment.cast::<SegmentBase>()).index = given as u16;
    if given != 0 {
        Worklist::<ScavengedObjectListEntry, 256>::push_raw(rt::Pointer::address((*list).worklist), segment);
    } else {
        WorklistLocal::<ScavengedObjectListEntry, 256>::delete_segment_raw(list, segment.cast());
    }
    take_stack(this);
    given
}

/// One slot of a page while other tasks are idle and little waits: what is behind the page's slots is for them. So this task only copies the first object behind each slot, as long as
/// others wait.
#[cold]
#[inline(never)]
unsafe fn only_push(this: *mut Scavenger, slot: usize) {
    let state = state_of(this);
    run::<SINGLE>(this, slot, 1);
    (*state).countdown = (*state).countdown.wrapping_sub(1);
    if (*state).countdown != 0 {
        return;
    }
    (*state).countdown = OBJECTS_TO_SHARE;
    let tasks = rt::Pointer::address((*this).tasks);
    (*state).others_wait = ScavengerTasks::anyone_needs_work_raw(tasks);
    let list = &raw mut (*this).local_copied_list;
    if (*state).others_wait && WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty_raw(list) {
        give_stack(this);
        WorklistLocal::<ScavengedObjectListEntry, 256>::publish_raw(list);
        take_stack(this);
        Scavenger::call_others_raw(this);
    }
}

/// Of the fields that wait, the next ones behind which nothing has to wait: objects without pointers, and those that have moved or stay where they are.
#[inline(always)]
unsafe fn without_pointers(state: *const State, base: usize, words: u32) -> u32 {
    let mut left = words;
    while left != 0 {
        let value = *(base.wrapping_add((left.trailing_zeros() as usize).wrapping_mul(4)) as *const u32);
        let object = (*state).cage.wrapping_add((value & !WEAK) as usize);
        let flags = flags_of(object);
        if flags & MemoryChunkFlag::FROM_PAGE as usize != 0 {
            let map_word = rt::atomic_load(field::<u32>(object, 0), rt::RELAXED);
            if map_word & TAG as u32 != 0 {
                let kind = kind_of(state, (*state).cage.wrapping_add(map_word as usize));
                if kind & (IS_SPECIAL | ALL as u64) != 0 || flags & (*state).left_to_cpp != 0 {
                    break;
                }
            }
        }
        left &= left.wrapping_sub(1);
    }
    words ^ left
}

/// First all that is behind an object, then what is behind the next one.
const DEPTH_FIRST: u32 = 0;

/// One slot. What is behind its object only goes on the stack.
const SINGLE: u32 = 1;

/// First what waits for the longest time, and all objects that an object refers to are only copied, until `countdown` is 0.
const BREADTH_FIRST: u32 = 2;

/// Scavenges what the words from `base` on refer to, those with a bit in `words`, and all that is behind that, and then all that is on the stack.
#[inline(never)]
unsafe fn run<const ORDER: u32>(this: *mut Scavenger, first_base: usize, first_words: u32) {
    let state = state_of(this);
    let mut base = first_base;
    let mut words = first_words;
    'slots: loop {
        if words == 0 {
            if ORDER == SINGLE {
                return;
            }
            let more = (*state).more;
            if more != 0 {
                // The next blocks of a long object, until there is a pointer. In its new place they are aligned.
                let from = more as u32;
                let end = (more >> 32) as u32;
                let cage = (*state).cage;
                let mut next = (base as u32 & !(BLOCK as u32 - 1)).wrapping_add(BLOCK as u32);
                loop {
                    let left = end.wrapping_sub(next) as i32;
                    if left < BLOCK as i32 {
                        if left > 0 {
                            // The last few words were copied with the first ones.
                            let last = end.wrapping_sub(BLOCK as u32).wrapping_add(if from & TAG as u32 == 0 {
                                from
                            } else {
                                0
                            });
                            words = pointers_in(rt::x86::_mm256_loadu_si256(at(cage, last as usize)))
                                .wrapping_shr(8u32.wrapping_sub(left as u32 / 4));
                        }
                        break;
                    }
                    if from & TAG as u32 == 0 {
                        words = copy_block(
                            cage.wrapping_add(next as usize),
                            cage.wrapping_add(next.wrapping_add(from) as usize),
                        );
                    } else {
                        words = pointers_in(rt::x86::_mm256_loadu_si256(at(cage, next as usize)));
                    }
                    if words != 0 {
                        break;
                    }
                    next = next.wrapping_add(BLOCK as u32);
                }
                if words == 0 {
                    (*state).more = 0;
                    continue;
                }
                base = cage.wrapping_add(next as usize);
                let countdown = (*state).countdown.wrapping_sub(1);
                (*state).countdown = countdown;
                if countdown == 0 {
                    push(this, base, (*state).is_old, words, more);
                    if ORDER == BREADTH_FIRST {
                        return;
                    }
                    share(this);
                    words = 0;
                    continue;
                }
            } else {
                let entry;
                if ORDER == BREADTH_FIRST {
                    entry = (*state).first;
                    if entry == (*state).next || (*state).countdown == 0 {
                        return;
                    }
                    (*state).first = entry.wrapping_add(ENTRY);
                } else {
                    // The object that waits for the shortest time.
                    entry = (*state).next.wrapping_sub(ENTRY);
                    if entry < (*state).start {
                        if (*(*this).local_copied_list.pop_segment).index == 0 {
                            return;
                        }
                        get_older_entries(this);
                        continue;
                    }
                    (*state).next = entry;
                }
                let entry = entry as *const Fields;
                let place = (*entry).at;
                if place & TAG as u32 != 0 {
                    words = open(this, entry.cast());
                    base = (*state).base;
                    continue;
                }
                let old = place & OLD;
                (*state).is_old = old;
                (*state).more = (*entry).more;
                words = (*entry).words;
                base = (*state).cage.wrapping_add((place ^ old) as usize);
                continue;
            }
        }
        let slot = base.wrapping_add((words.trailing_zeros() as usize).wrapping_mul(4));
        words &= words.wrapping_sub(1);
        let value = *(slot as *const u32);
        let cage = (*state).cage;
        let object = cage.wrapping_add((value & !WEAK) as usize);
        let flags = flags_of(object);
        if flags & MemoryChunkFlag::FROM_PAGE as usize == 0 {
            if flags & MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize != 0 && (*state).is_old != 0 {
                record(this, slot, SlotCallbackResult::REMOVE_SLOT);
            }
            continue;
        }
        let map_word = rt::atomic_load(field::<u32>(object, 0), rt::RELAXED);
        if map_word & TAG as u32 == 0 {
            // It has a new address already, and half of the way from here to there stands in place of the map.
            *(slot as *mut u32) = value.wrapping_add(map_word.wrapping_mul(2));
            if (*state).is_old != 0 {
                if map_word == 0 {
                    record(this, slot, stays(this, object));
                    continue;
                }
                let flags = flags_of(object.wrapping_add((map_word as i32 as isize as usize).wrapping_mul(2)));
                let is_young = flags & (MemoryChunkFlag::FROM_PAGE as usize | MemoryChunkFlag::TO_PAGE as usize) != 0
                    && flags & MemoryChunkFlag::LARGE_PAGE as usize == 0;
                if is_young || flags & MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize != 0 {
                    record(
                        this,
                        slot,
                        if is_young { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT },
                    );
                }
            }
            continue;
        }
        let map = cage.wrapping_add(map_word as usize);
        'left_to_cpp: {
            let mut kind = kind_of(state, map);
            if flags & (*state).left_to_cpp != 0 {
                break 'left_to_cpp;
            }
            if kind & IS_SPECIAL != 0 {
                if kind == OF_WASM {
                    kind = wasm_kind(state, map);
                }
                if kind & IS_SPECIAL != 0 && is_special(state, kind, object, map) {
                    break 'left_to_cpp;
                }
            }
            let mut size =
                (*(&raw const (*field::<Map>(map, 0)).instance_size_in_words).cast::<u8>() as usize).wrapping_mul(4);
            if size == 0 {
                size = variable_size(kind, object, map);
            }
            check_size(object, map, size);
            let old =
                (flags & (*state).old_enough != 0 && object.wrapping_sub((*state).age_mark) >= (*state).rest) as usize;
            let area = *(&raw const (*state).areas).cast::<*mut LinearAllocationArea>().wrapping_add(old);
            let top = (*area).top;
            if (*area).limit.wrapping_sub(top) < size.wrapping_add(BLOCK) {
                break 'left_to_cpp;
            }
            let distance = top.wrapping_add(TAG).wrapping_sub(object);
            let new_value = value.wrapping_add(distance as u32);
            // It can be relaxed: whoever loses doesn't read the body of the copy, only the header of its page, which has had a fence since.
            let there = rt::atomic_compare_and_swap(
                field::<u32>(object, 0),
                map_word,
                (distance >> 1) as u32,
                rt::RELAXED,
                rt::RELAXED,
            );
            if there != map_word {
                // Another task was faster. Now it has a new address.
                words |= 1u32.wrapping_shl(slot.wrapping_sub(base) as u32 / 4);
                continue 'slots;
            }
            (*area).top = top.wrapping_add(size);
            *(slot as *mut u32) = new_value;
            // `promoted_size_` stands behind it.
            let sum = (&raw mut (*this).copied_size).wrapping_add(old);
            *sum = (*sum).wrapping_add(size);
            if old == 0 && (*state).is_old != 0 {
                record(this, slot, SlotCallbackResult::KEEP_SLOT);
            }
            let from = object.wrapping_sub(TAG);
            let tagged = kind as u32;
            let next: usize;
            let found: u32;
            let more: u64;
            if size <= SMALL {
                // The map isn't copied with the fields: a load of more bytes than just the map's would wait for the compare-and-swap before to reach the cache, which takes 30 cycles.
                let mut bits;
                // Behind its end may be an object that another task takes just now. That doesn't count here, but it would be told.
                if !cfg!(sanitizer) && (from ^ from.wrapping_add(size).wrapping_add(BLOCK)) & PAGE == 0 {
                    bits = copy_block(top.wrapping_add(4), from.wrapping_add(4));
                    let mut offset = 4 + BLOCK;
                    while offset < size {
                        bits |= copy_block(top.wrapping_add(offset), from.wrapping_add(offset))
                            .wrapping_shl((offset as u32 / 4).wrapping_sub(1));
                        offset = offset.wrapping_add(BLOCK);
                    }
                } else {
                    bits = copy_words(top, from, size);
                }
                *(top as *mut u32) = there;
                check_fields(this, top, from, map, tagged);
                // Behind its end there is anything.
                found = bits & tagged & !(!0u32).wrapping_shl((size as u32 / 4).wrapping_sub(1));
                if found == 0 {
                    continue 'slots;
                }
                next = top.wrapping_add(4);
                more = 0;
            } else {
                *(top as *mut u32) = there;
                if tagged == 0 {
                    copy_data(top, from, size);
                    check_fields(this, top, from, map, tagged);
                    continue 'slots;
                }
                // The fields up to the first block, and the last eight, which are shorter than a block in the end.
                let bits = copy_block(top.wrapping_add(4), from.wrapping_add(4));
                let last = size.wrapping_sub(BLOCK);
                rt::x86::_mm256_storeu_si256(at(top, last), rt::x86::_mm256_loadu_si256(at(from, last)));
                check_fields(this, top, from, map, tagged);
                found = (bits & tagged & !(!0u32).wrapping_shl(words_to_block(top.wrapping_add(4)))).wrapping_shl(1);
                next = top;
                more = (top.wrapping_add(size) as u32 as u64) << 32 | from.wrapping_sub(top) as u32 as u64;
            }
            let old = (old as u32).wrapping_mul(OLD);
            if ORDER == SINGLE {
                push(this, next, old, found, more);
                return;
            }
            let rest = (*state).more;
            if ORDER == BREADTH_FIRST {
                push(this, next, old, found, more);
                let left = (*state).countdown;
                let countdown = left.wrapping_sub((left != 0) as u32);
                (*state).countdown = countdown;
                if countdown == 0 && rest != 0 {
                    push(this, base, (*state).is_old, words, rest);
                    return;
                }
                // The rest of a small object isn't work for another task.
                continue 'slots;
            }
            let countdown = (*state).countdown.wrapping_sub(1);
            if words != 0 && rest == 0 && countdown != 0 {
                // What has no pointers doesn't have to wait. So a string lies next to its pieces, and nothing stays on the stack for a piece.
                let first = without_pointers(state, base, words);
                if first != 0 {
                    (*state).countdown = countdown;
                    if first != words {
                        push(this, base, (*state).is_old, words ^ first, 0);
                    }
                    push(this, next, old, found, more);
                    words = first;
                    continue 'slots;
                }
            }
            if words != 0 || rest != 0 {
                push(this, base, (*state).is_old, words, rest);
            }
            (*state).countdown = countdown;
            if countdown == 0 {
                push(this, next, old, found, more);
                share(this);
                words = 0;
                continue 'slots;
            }
            (*state).is_old = old;
            (*state).more = more;
            base = next;
            words = found;
            continue 'slots;
        }
        let result = leave_to_cpp(this, slot, object, map);
        if (*state).is_old != 0 {
            record(this, slot, result);
        }
        if !(*this).last_object_list.is_null() {
            // It goes first.
            if ORDER != SINGLE {
                let more = (*state).more;
                if words != 0 || more != 0 {
                    push(this, base, (*state).is_old, words, more);
                    (*state).more = 0;
                }
            }
            push_last_object(this);
            words = 0;
        }
    }
}

/// One slot that refers to an object in the space that is left. What is behind the object waits on the stack. Without `takes_shortcuts`, the object isn't left out if it is a string
/// that only refers to another one.
#[inline(always)]
unsafe fn scavenge_slot(this: *mut Scavenger, slot: usize, takes_shortcuts: bool) -> SlotCallbackResult {
    let state = state_of(this);
    // This may be a slot of an object behind one of `visit_cell`, which wants to know about its own.
    let (stays_young, before) = ((*state).stays_young, (*state).takes_shortcuts);
    (*state).is_old = SLOT;
    (*state).stays_young = false;
    (*state).takes_shortcuts = before && takes_shortcuts;
    run::<SINGLE>(this, slot, 1);
    let result = if (*state).stays_young { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT };
    (*state).stays_young = stays_young;
    (*state).takes_shortcuts = before;
    result
}

/// Scavenges what the slots of one of the page's sets point to. Those that don't point to a young object any more leave the set.
unsafe fn visit_slots(this: *mut Scavenger, page: *mut MutablePage, set: RememberedSetType, is_shared: bool) {
    let buckets = rt::atomic_load(&raw const (*page).slot_set[set as usize], rt::ACQUIRE).cast::<*mut u32>();
    if buckets.is_null() {
        return;
    }
    let count = MutablePage::buckets_in_slot_set_raw(page);
    let maybe_empty = MutablePage::possibly_empty_buckets_raw(page);
    let mut address = BasePage::chunk_address_raw(page.cast());
    for i in 0..count {
        let bucket = rt::atomic_load(buckets.wrapping_add(i), rt::ACQUIRE);
        if !bucket.is_null() {
            // One that had slots stays, even if none of them is left: the program is likely to write to the same objects again. If it doesn't, the next scavenge finds it without any.
            let mut has_slots = false;
            for j in 0..32usize {
                let cell = bucket.wrapping_add(j);
                let slots = rt::atomic_load(cell, rt::ACQUIRE);
                if slots != 0 {
                    has_slots = true;
                    let gone = visit_cell(this, page, address.wrapping_add(j.wrapping_mul(128)), slots, is_shared);
                    if gone != 0 {
                        rt::atomic_fetch_and(cell, !gone, rt::RELEASE);
                    }
                }
            }
            if !has_slots {
                PossiblyEmptyBuckets::insert_raw(maybe_empty, i, count);
            }
        }
        address = address.wrapping_add(32 * 128);
    }
    if !PossiblyEmptyBuckets::is_empty_raw(maybe_empty) {
        Scavenger::leave_empty_buckets_raw(this, page, set);
    }
}

/// 32 slots from `address` on, those in `slots`. Returns the ones that aren't needed any more.
#[inline(always)]
unsafe fn visit_cell(this: *mut Scavenger, page: *mut MutablePage, address: usize, slots: u32, is_shared: bool) -> u32 {
    let state = state_of(this);
    let mut left = slots;
    let mut gone = slots;
    while left != 0 {
        let bit = left & left.wrapping_neg();
        let slot = address.wrapping_add((left.trailing_zeros() as usize).wrapping_mul(4));
        left ^= bit;
        let value = *(slot as *const u32);
        if value >= FIRST && value & TAG as u32 != 0 {
            let flags = flags_of((*state).cage.wrapping_add(value as usize));
            if flags & MemoryChunkFlag::FROM_PAGE as usize != 0 {
                (*state).is_old = SLOT;
                (*state).stays_young = false;
                if (*state).others_wait {
                    only_push(this, slot);
                } else {
                    run::<DEPTH_FIRST>(this, slot, 1);
                }
                if (*state).stays_young {
                    gone ^= bit;
                    continue;
                }
            } else if flags & MemoryChunkFlag::TO_PAGE as usize != 0 {
                // It is in the page's other set, too.
                gone ^= bit;
                continue;
            }
            if is_shared {
                Scavenger::check_old_to_new_slot_for_shared_untyped_raw(
                    this,
                    BasePage::chunk_raw(page.cast()),
                    page,
                    rt::bit_cast(slot),
                );
            }
        }
    }
    gone
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/scavenger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
