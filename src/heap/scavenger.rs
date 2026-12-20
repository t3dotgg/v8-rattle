// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/scavenger.cc, src/heap/scavenger.h

use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_internal::{ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, MB};
use crate::include::v8_maybe::Dtor;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::functional::{function_3, function_7, function_9};
use crate::lib::hash_table::{HashNodeUsizePair, __hash_iterator};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_247_VALUE, SOURCE_LOCATION_IMPL_493_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::unordered_map::{
    UnorderedMapI32FlatHashSet, UnorderedMapMap, UnorderedMapUsizePair, __hash_map_const_iterator, __hash_map_iterator,
    eq, eq_hash_const_iterator,
};
use crate::lib::utility::pair;
use crate::lib::vector::{
    PinnedObjects, VectorHeapObjectTagged, VectorParallelWorkItem, VectorScavenger, VectorUsizePairUsize, vector,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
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
use crate::src::heap::array_buffer_sweeper::{ArrayBufferSweeper, ArrayBufferSweeperSweepingType, TreatAllYoungAsPromoted};
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, SlotCallbackResult};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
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
    HeapVisitor, IterateBody, MaybeObjectSize, NewSpaceVisitor, UsePrecomputedObjectSize, VisitMapPointerIfNeeded,
};
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::new_spaces::{NewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, OldSpace, PagedSpaceBase};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::SlotType;
use crate::src::heap::spaces::{PageIterator, Space};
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
use crate::src::objects::js_weak_refs::{Call, JSFinalizationRegistry, JSWeakRef, RemoveUnregisterTokenMode, WeakCell};
use crate::src::objects::map::{Map, ObjectFields, VisitorId};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{Store, update_heap_object_reference_slot};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::objects_body_descriptors::{
    BodyDescriptorBase, IteratePointers, JSWeakRefBodyDescriptor, VisitEphemeron, VisitExternalPointer,
    VisitPointersCompressedMaybeObjectSlot_2, VisitPointers_2,
};
use crate::src::objects::slots::{
    ExternalPointerSlot, FullHeapObjectSlot, FullMaybeObjectSlot, FullObjectSlot, SLOT_DATA_SIZE_U32,
    SLOT_DATA_SIZE_USIZE, SlotBase, TrustedPointerSlot,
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
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::utils::utils::{TimedScope, print_isolate};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set_2, raw_hash_set_iterator};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::base_space::BaseSpace, src::heap::concurrent_marking::ConcurrentMarking,
    src::heap::incremental_marking::IncrementalMarking, src::heap::slot_set::TypedSlots,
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
    unsafe fn destroy(this: *mut ScopedFullHeapCrashKey) { ScopedFullHeapCrashKey::destroy(this) }
}

/// A semi-space copying garbage collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector {
    pub heap: *mut Heap,
    pub quarantined_page_sweeper: unique_ptr<QuarantinedPageSweeper, default_delete<QuarantinedPageSweeper>>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectAge {
    Old,
    Young,
}

pub unsafe fn add_to_remembered_set<const TYPE: u32>(heap: *const Heap, host: TaggedHeapObject, slot: usize) {
    let chunk = MemoryChunk::from_heap_object_heap_object(host);
    let page = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(MemoryChunk::metadata_with_isolate_mut(
        chunk,
        Heap::isolate(heap),
    ));
    RememberedSet::<TYPE>::insert::<
        { AccessMode::ATOMIC as i32 },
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
        rt::dcheck!(Heap::in_from_page_heap_object(object));
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn is_unscavenged_heap_object(object: TaggedObject) -> bool {
    Heap::in_from_page(object)
        && !HeapObject::map_word(cast::<HeapObject, Object, _, TaggedHeapObject>(object).arrow(), RELAXED_LOAD)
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
        this.base.vptr = rt::table!(SCAVENGER_WEAK_OBJECTS_PROCESSOR_RETAINER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn retain_as(this: *mut Self, object: TaggedObject) -> TaggedObject {
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        if is_unscavenged_heap_object(TaggedObject::from_tagged_impl(heap_object.base)) {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        if !Heap::in_from_page_heap_object(heap_object) {
            rt::dcheck!(!HeapObject::map_word(heap_object.arrow(), RELAXED_LOAD).is_forwarding_address());
            return object;
        }
        let map_word = HeapObject::map_word(heap_object.arrow(), RELAXED_LOAD);
        rt::dcheck!(map_word.is_forwarding_address());
        let retained_as = map_word.to_forwarding_address(heap_object);
        rt::dcheck!(is_js_finalization_registry_heap_object(retained_as));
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
        rt::dcheck!(is_js_finalization_registry_heap_object(host));
        rt::dcheck!(is_js_finalization_registry_heap_object(object));
        // `JSFinalizationRegistry` objects are generally long living and thus are
        // unlikely to be young.
        if heap_object_will_be_old((*this).heap, host) && !heap_object_will_be_old((*this).heap, object) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>((*this).heap, host, slot.base.address());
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
        heap: *mut Heap,
        js_weak_refs: *mut Worklist<Tagged<JSWeakRef>, 64>,
        weak_cells: *mut Worklist<Tagged<WeakCell>, 64>,
    ) {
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
    type_info: ptr::null(),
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
    pub unsafe fn process_field(
        heap: *const Heap,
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
                let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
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
                        add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(
                            heap,
                            host,
                            slot.base.address(),
                        );
                    } else if HeapLayout::in_writable_shared_space(new_object) {
                        add_to_remembered_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(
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
    pub unsafe fn process_js_weak_refs(heap: *mut Heap, js_weak_refs: *mut Worklist<Tagged<JSWeakRef>, 64>) {
        let on_dead_target_callback = move |host: TaggedHeapObject, _: TaggedHeapObject| {
            JSWeakRef::set_target(
                cast::<JSWeakRef, HeapObject, _, Tagged<JSWeakRef>>(host).arrow(),
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(Heap::isolate(heap)).undefined_value()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        };
        rt::scoped!(WorklistLocal<Tagged<JSWeakRef>, 64>, local_js_weak_refs = WorklistLocal::new(js_weak_refs));
        let mut js_weak_ref = <Tagged<JSWeakRef>>::new();
        while WorklistLocal::pop(&raw mut local_js_weak_refs, &raw mut js_weak_ref) {
            Self::process_field(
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

    #[inline]
    pub unsafe fn process_weak_cells(heap: *mut Heap, weak_cells: *mut Worklist<Tagged<WeakCell>, 64>) {
        let on_slot_updated_callback = ProcessWeakCellsClosure { heap };
        let on_dead_target_callback = move |host: TaggedHeapObject, _: TaggedHeapObject| {
            let mut weak_cell = cast::<WeakCell, HeapObject, _, Tagged<WeakCell>>(host);
            // The WeakCell is liove but its value is dead. WeakCell retains the
            // JSFinalizationRegistry, so it's also guaranteed to be live.
            let finalization_registry =
                cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
                    WeakCell::finalization_registry(weak_cell.arrow()),
                );
            if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.arrow()) {
                {
                    rt::temp!(t, function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>);
                    function_7::<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>::construct(
                        t.p(),
                        on_slot_updated_callback,
                    );
                    Heap::enqueue_dirty_js_finalization_registry(
                        heap,
                        finalization_registry,
                        t.live(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                    );
                }
            }
            // We're modifying the pointers in WeakCell and JSFinalizationRegistry
            // during GC; thus we need to record the slots it writes. The normal
            // write barrier is not enough, since it's disabled before GC.
            WeakCell::nullify(weak_cell.arrow(), Heap::isolate(heap), on_slot_updated_callback);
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
                        WeakCell::finalization_registry(weak_cell.arrow()),
                    );
                JSFinalizationRegistry::remove_unregister_token(
                    finalization_registry.arrow(),
                    dead_unregister_token,
                    Heap::isolate(heap),
                    RemoveUnregisterTokenMode::KeepMatchedCellsInRegistry,
                    on_slot_updated_callback,
                    WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
                );
            };
        rt::scoped!(WorklistLocal<Tagged<WeakCell>, 64>, local_weak_cells = WorklistLocal::new(weak_cells));
        let mut weak_cell = <Tagged<WeakCell>>::new();
        while WorklistLocal::pop(&raw mut local_weak_cells, &raw mut weak_cell) {
            Self::process_field(
                heap,
                weak_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_cell.arrow()).target
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                on_dead_target_callback,
            );
            Self::process_field(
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
pub struct ProcessWeakCellsClosure {
    pub heap: *mut Heap,
}

impl ProcessWeakCellsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: TaggedHeapObject,
        slot: CompressedObjectSlot,
        target: TaggedHeapObject,
    ) {
        rt::dcheck!(!is_unscavenged_heap_object(TaggedObject::from_tagged_impl(target.base)));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(target));
        if heap_object_will_be_old((*this).heap, object) && !heap_object_will_be_old((*this).heap, target) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(
                (*this).heap,
                object,
                slot.base.address(),
            );
        }
    }
}

rt::forward!(ProcessWeakCellsClosure as Call<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: call(this: *const Self, object: TaggedHeapObject, slot: CompressedObjectSlot, target: TaggedHeapObject) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger {
    pub heap: *mut Heap,
    pub local_empty_chunks: WorklistLocal<*mut MutablePage, 64>,
    pub local_copied_list: WorklistLocal<ScavengedObjectListEntry, 256>,
    pub local_promoted_list: WorklistLocal<ScavengedObjectListEntry, 256>,
    pub local_ephemeron_table_list: WorklistLocal<Tagged<EphemeronHashTable>, 128>,
    pub local_js_weak_refs_list: WorklistLocal<Tagged<JSWeakRef>, 64>,
    pub local_weak_cells_list: WorklistLocal<Tagged<WeakCell>, 64>,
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
        WorklistLocal::destroy(&raw mut (*this).local_weak_cells_list);
        WorklistLocal::destroy(&raw mut (*this).local_js_weak_refs_list);
        WorklistLocal::destroy(&raw mut (*this).local_ephemeron_table_list);
        WorklistLocal::destroy(&raw mut (*this).local_promoted_list);
        WorklistLocal::destroy(&raw mut (*this).local_copied_list);
        WorklistLocal::destroy(&raw mut (*this).local_empty_chunks);
    }
}

rt::forward!(Scavenger as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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

impl ScavengedObjectListEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { heap_object: TaggedHeapObject::new(), map: Tagged::new(), size: rt::zeroed!(SafeHeapObjectSize) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).heap_object = (*other).heap_object;
        (*this).map = (*other).map;
        (*this).size = (*other).size;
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
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::PromoteIntoSharedHeap as u32 {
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
    pub _of: PhantomData<ConcreteVisitor>,
}

impl ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::destroy_scavenger_copied_object_visitor(
            this as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::from_scavenger_copied_object_visitor(Heap::isolate(
                Scavenger::heap(scavenger),
            )),
            scavenger,
            _of: PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            rt::table!(SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().IsEmpty());
        // DCHECK(!is_shared_external_pointer_type(slot.tag_range()));
        // DCHECK_IMPLIES(kExpectedObjectAge == ObjectAge::Young, HeapLayout::in_young_generation(host));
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
            if slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                ExternalPointerTable::get(table, handle, CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
                    as *mut ArrayBufferExtension
            } else {
                ptr::null_mut()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::young_mark(array_buffer_extension);
        }
    }
}

impl ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::destroy_scavenger_promoted_object_visitor(
            this as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::from_scavenger_promoted_object_visitor(
                Heap::isolate(Scavenger::heap(scavenger)),
            ),
            scavenger,
            _of: PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            rt::table!(SCAVENGER_OBJECT_VISITOR_BASE_SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().IsEmpty());
        // DCHECK(!is_shared_external_pointer_type(slot.tag_range()));
        // DCHECK_IMPLIES(kExpectedObjectAge == ObjectAge::Young, HeapLayout::in_young_generation(host));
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
            if slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
                ExternalPointerTable::get(table, handle, CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
                    as *mut ArrayBufferExtension
            } else {
                ptr::null_mut()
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
            // DCHECK(is_js_weak_ref(host) || is_weak_cell(host) || is_js_finalization_registry(host));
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
        HeapVisitor<ConcreteVisitor>: VisitMapPointerIfNeeded<{ VisitorId::VisitJSObject as u32 }>,
        JSWeakRefBodyDescriptor: IterateBody<ConcreteVisitor>,
    {
        Scavenger::record_js_weak_ref_if_needed::<EXPECTED_OBJECT_AGE>((*this).scavenger, object);
        HeapVisitor::<ConcreteVisitor>::visit_js_weak_ref_2::<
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
        HeapVisitor<ConcreteVisitor>: VisitMapPointerIfNeeded<{ VisitorId::VisitWeakCell as u32 }>,
        BodyDescriptorBase: IteratePointers<ConcreteVisitor>,
    {
        Scavenger::record_weak_cell_if_needed::<EXPECTED_OBJECT_AGE>((*this).scavenger, object);
        HeapVisitor::<ConcreteVisitor>::visit_weak_cell_2::<
            ScavengerObjectVisitorBase<ConcreteVisitor, EXPECTED_OBJECT_AGE>,
        >(&raw mut (*(this as *mut NewSpaceVisitor<ConcreteVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn cast<T: Copy>(object: TaggedHeapObject, heap: *const Heap) -> Tagged<T> {
        gc_safe_cast(TaggedObject::from_tagged_impl(object.base), heap)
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
                let optional_object =
                    HeapVisitor::get_object_filter_read_only_and_smi_fast(&raw const (*this).base.base.base, slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(*optional::deref(&raw const optional_object));
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.base.get_heap_object_with_result_weak(&raw mut heap_object) {
                    <ConcreteVisitor as HandleSlot>::handle_slot(
                        this as *mut ConcreteVisitor,
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot as *mut SlotBase<CompressedMaybeObjectSlot, u32, 4>);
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
                let optional_object =
                    HeapVisitor::get_object_filter_read_only_and_smi_fast(&raw const (*this).base.base.base, slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional::deref(&raw const optional_object);
                let mut heap_object = TaggedHeapObject::new();
                // Treat weak references as strong.
                if object.base.get_heap_object_with_result_strong(&raw mut heap_object) {
                    <ConcreteVisitor as HandleSlot>::handle_slot(
                        this as *mut ConcreteVisitor,
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot as *mut SlotBase<CompressedObjectSlot, u32, 4>);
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
        destroy: ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::destroy,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::visit_pointers_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::visit_custom_weak_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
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
            NewSpaceVisitor::visit_code_target(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_embedded_pointer(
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
                TrustedPointerMode::from_raw(p3),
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
            NewSpaceVisitor::visit_map_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
            )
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
        destroy: ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::destroy,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::visit_pointers_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_instruction_stream_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::visit_custom_weak_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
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
            NewSpaceVisitor::visit_code_target(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::visit_embedded_pointer(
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
                TrustedPointerMode::from_raw(p3),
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
            NewSpaceVisitor::visit_map_pointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
            )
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

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32> VisitPointers_2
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

impl<ConcreteVisitor: Copy, const EXPECTED_OBJECT_AGE: i32> VisitPointersCompressedMaybeObjectSlot_2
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

rt::forward!(ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }> as VisitExternalPointer: visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) = Self::visit_external_pointer);
rt::forward!(ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }> as VisitExternalPointer: visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) = Self::visit_external_pointer);

pub trait HandleSlot: Sized {
    unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    );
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
        *(&raw mut this as *mut *const rt::Table) = rt::table!(SCAVENGER_COPIED_OBJECT_VISITOR_VTABLE);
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
            let value_slot = TaggedArrayBase::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i) as u32,
            );
            ObjectVisitor::visit_pointer(&raw mut (*this).base.base.base.base.base.base, table.base, value_slot);
            InternalIndex::inc(&raw mut begin);
        }
        *SafeHeapObjectSize::value_move(&mut HeapObject::safe_size_from_map(table.arrow() as *const HeapObject, map))
            as usize
    }

    #[inline(always)]
    pub unsafe fn handle_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // DCHECK(!heap_object_will_be_old(scavenger->heap, host));
        if HeapLayout::in_young_generation_heap_object(heap_object) {
            Scavenger::scavenge_object((*this).base.scavenger, slot, heap_object);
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
        type_info: ptr::null(),
        slots: ScavengerCopiedObjectVisitorVtable {
            destroy: ScavengerCopiedObjectVisitor::destroy,
            delete: |p0| unsafe {
                ScavengerCopiedObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::visit_pointers(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::visit_pointers_compressed_maybe_object_slot(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::visit_instruction_stream_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::visit_custom_weak_pointers(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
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
                NewSpaceVisitor::visit_code_target(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::visit_embedded_pointer(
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
                    TrustedPointerMode::from_raw(p3),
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
                NewSpaceVisitor::visit_map_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

rt::forward!(ScavengerCopiedObjectVisitor as HandleSlot: handle_slot(this: *mut Self, host: TaggedHeapObject, slot: CompressedHeapObjectSlot, heap_object: TaggedHeapObject) = Self::handle_slot);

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
        *(&raw mut this as *mut *const rt::Table) = rt::table!(SCAVENGER_PROMOTED_OBJECT_VISITOR_VTABLE);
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
        rt::dcheck!(HeapLayout::is_self_forwarded(obj) || is_ephemeron_hash_table(obj));
        ObjectVisitor::visit_pointer(&raw mut (*this).base.base.base.base.base.base, obj, value);
        if HeapLayout::in_young_generation(key.deref()) {
            // We cannot check the map here, as it might be a large object.
            Scavenger::remember_promoted_ephemeron((*this).base.scavenger, unchecked_cast_heap_object(obj), entry);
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
        // DCHECK(heap_object_will_be_old(scavenger->heap, host));
        if Heap::in_from_page_heap_object(target) {
            let result = Scavenger::scavenge_object((*this).base.scavenger, slot, target);
            slot.deref().base.get_heap_object_with_result_weak(&raw mut target);
            // DCHECK(success);
            // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(target));
            if matches!(result, SlotCallbackResult::KEEP_SLOT) {
                // DCHECK(!HeapLayout::in_writable_shared_space(target));
                // Sweeper is stopped during scavenge, so we can directly
                // insert into its remembered set here.
                add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(
                    (*this).base.base.base.base.heap,
                    host,
                    slot.base.address(),
                );
                return;
            }
        }
        if HeapLayout::in_writable_shared_space(target) {
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_SHARED as u32 }>(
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
        type_info: ptr::null(),
        slots: ScavengerPromotedObjectVisitorVtable {
            destroy: ScavengerPromotedObjectVisitor::destroy,
            delete: |p0| unsafe {
                ScavengerPromotedObjectVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::visit_pointers(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::visit_pointers_compressed_maybe_object_slot(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::visit_instruction_stream_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::visit_custom_weak_pointers(
                    p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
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
                NewSpaceVisitor::visit_code_target(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::visit_embedded_pointer(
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
                    TrustedPointerMode::from_raw(p3),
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
                NewSpaceVisitor::visit_map_pointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

rt::forward!(ScavengerPromotedObjectVisitor as VisitEphemeron: visit_ephemeron(this: *mut Self, obj: TaggedHeapObject, entry: i32, key: CompressedObjectSlot, value: CompressedObjectSlot) = Self::visit_ephemeron);
rt::forward!(ScavengerPromotedObjectVisitor as HandleSlot: handle_slot(this: *mut Self, host: TaggedHeapObject, slot: CompressedHeapObjectSlot, target: TaggedHeapObject) = Self::handle_slot);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask {
    pub base: JobTask,
    pub heap: *mut Heap,
    pub scavengers: *mut VectorScavenger,
    pub old_to_new_chunks: VectorParallelWorkItem,
    pub remaining_memory_chunks: atomic<usize, AtomicBaseTrue<usize>>,
    pub generator: IndexGenerator,
    pub copied_list: *const Worklist<ScavengedObjectListEntry, 256>,
    pub promoted_list: *const Worklist<ScavengedObjectListEntry, 256>,
    pub trace_id: usize,
    pub estimate_concurrency: *mut atomic<usize, AtomicBaseTrue<usize>>,
}

impl ScavengerJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ScavengerJobTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SCAVENGER_JOB_TASK_VTABLE);
        IndexGenerator::destroy(&raw mut (*this).generator);
        VectorParallelWorkItem::destroy(&raw mut (*this).old_to_new_chunks);
        JobTask::destroy(this as *mut JobTask);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ScavengerJobTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        estimate_concurrency: *mut atomic<usize, AtomicBaseTrue<usize>>,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(SCAVENGER_JOB_TASK_VTABLE);
        (*this).heap = heap;
        (*this).scavengers = scavengers;
        (*this).old_to_new_chunks = VectorParallelWorkItem::new_move(old_to_new_chunks);
        (*this).remaining_memory_chunks =
            atomic::from_value(VectorParallelWorkItem::size(&raw const (*this).old_to_new_chunks));
        IndexGenerator::construct(
            &raw mut (*this).generator,
            VectorParallelWorkItem::size(&raw const (*this).old_to_new_chunks),
        );
        (*this).copied_list = copied_list;
        (*this).promoted_list = promoted_list;
        (*this).trace_id = this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize;
        (*this).estimate_concurrency = estimate_concurrency;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // DCHECK_LT(delegate->get_task_id(), scavengers->size());
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        AtomicBaseTrue::fetch_add((*this).estimate_concurrency as *mut AtomicBaseTrue<usize>, 1, MEMORY_ORDER_RELAXED);
        let scavenger =
            (*VectorScavenger::index_mut((*this).scavengers, JobDelegate::get_task_id(delegate) as usize)).get();
        if JobDelegate::is_joining_thread(delegate) {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PARALLEL);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PARALLEL);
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
        let wanted_num_workers = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).remaining_memory_chunks.base.base,
            MEMORY_ORDER_RELAXED,
        )
        .max(
            worker_count
                .wrapping_add(Worklist::size((*this).copied_list))
                .wrapping_add(Worklist::size((*this).promoted_list)),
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
        if V8_FLAGS.trace_parallel_scavenge.to_value() {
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
        while __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).remaining_memory_chunks.base.base,
            MEMORY_ORDER_RELAXED,
        ) > 0
        {
            let mut index = IndexGenerator::get_next(&raw mut (*this).generator);
            if !index.to_bool() {
                return;
            }
            let mut i = *optional::deref_mut(&raw mut index);
            while i < VectorParallelWorkItem::size(&raw const (*this).old_to_new_chunks) {
                let work_item = VectorParallelWorkItem::index_mut(&raw mut (*this).old_to_new_chunks, i);
                if !ParallelWorkItem::try_acquire(&raw mut (*work_item).first) {
                    break;
                }
                Scavenger::scavenge_page(scavenger, (*work_item).second);
                if AtomicBaseTrue::fetch_sub(&raw mut (*this).remaining_memory_chunks.base, 1, MEMORY_ORDER_RELAXED)
                    <= 1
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
    pub size: SafeHeapObjectSize,
    pub metadata: *mut MutablePage,
}

/// Quarantined pages must be swept before the next GC. If the next GC uses
/// conservative scanning and encounters a stale object left over from a
/// previous GC, this can result in memory corruptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeper {
    pub heap: *mut Heap,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeperJobTask {
    pub base: JobTask,
    pub heap: *mut Heap,
    pub trace_id: usize,
    pub should_zap: bool,
    pub pinned_objects: PinnedObjects,
    pub is_done: AtomicBool,
    pub pinned_object_per_page: UnorderedMapUsizePair,
    pub next_page_iterator: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizePair>>,
}

impl QuarantinedPageSweeperJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const QuarantinedPageSweeperJobTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE);
        // DCHECK(is_done.load(std::memory_order_relaxed));
        // DCHECK(pinned_object_per_page.empty());
        // DCHECK(pinned_objects.empty());
        UnorderedMapUsizePair::destroy_2(&raw mut (*this).pinned_object_per_page);
        PinnedObjects::destroy(&raw mut (*this).pinned_objects);
        JobTask::destroy(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        (if __atomic_base::load(&raw const (*this).is_done.base, MEMORY_ORDER_RELAXED) { 0i32 } else { 1i32 }) as usize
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
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap, job_handle: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_sweeping(this) {
            Self::finish_sweeping(this);
        }
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    #[inline]
    // DCHECK_IMPLIES(job_handle, job_handle->is_valid());
    pub unsafe fn is_sweeping(this: *const Self) -> bool { !(*this).job_handle.get().is_null() }
}

#[cfg(not(feature = "libv8.so"))]
pub static QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<QuarantinedPageSweeperJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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

rt::forward!(QuarantinedPageSweeper as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(QuarantinedPageSweeperJobTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ScavengerCollector {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).quarantined_page_sweeper = make_unique(QuarantinedPageSweeper::new(heap));
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<QuarantinedPageSweeper, default_delete<QuarantinedPageSweeper>>::destroy_2::<()>(
            &raw mut (*this).quarantined_page_sweeper,
        );
    }
}

rt::forward!(ScavengerCollector as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
        this.base.vptr = rt::table!(GLOBAL_HANDLES_WEAK_ROOTS_UPDATING_VISITOR_VTABLE);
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
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn update_pointer(this: *mut Self, p: FullObjectSlot) {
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
        let first_word = HeapObject::map_word(heap_object.arrow(), RELAXED_LOAD);
        check!(first_word.is_forwarding_address(), c"first_word.IsForwardingAddress()");
        let dest = first_word.to_forwarding_address(heap_object);
        if heap_object.base.eq(dest.base) {
            rt::dcheck!(
                HeapLayout::in_any_large_space(heap_object)
                    || BasePage::is_quarantined(BasePage::from_heap_object_isolate(Isolate::Current(), heap_object))
            );
            return;
        }
        update_heap_object_reference_slot(FullHeapObjectSlot::from_slot_base(p.base), dest);
        // The destination object should be in the "to" space. However, it could
        // also be a large string if the original object was a shortcut candidate.
        rt::dcheck!(
            !HeapLayout::in_young_generation_heap_object(dest)
                || (Heap::in_to_page_heap_object(dest)
                    || (HeapLayout::in_any_large_space(dest)
                        && Heap::in_from_page_heap_object(dest)
                        && HeapObject::map_word(dest.arrow(), RELAXED_LOAD).is_forwarding_address()))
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
        destroy: GlobalHandlesWeakRootsUpdatingVisitor::destroy,
        delete: |p0| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::visit_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

/// Remove this crashkey after chromium:1010312 is fixed.
pub static G_DUMP_TYPE_CRASH_KEY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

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
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(G_DUMP_TYPE_CRASH_KEY_MUTEX.p())));
        let v = *G_ACTIVE_HEAP_DUMPS.p();
        *G_ACTIVE_HEAP_DUMPS.p() = v.wrapping_add(1);
        if v == 0 {
            V8::set_crash_key(get_dump_type_crash_key(), string_view::of(c"heap"));
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        {
            if !(*this).active {
                return;
            }
            let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(G_DUMP_TYPE_CRASH_KEY_MUTEX.p())));
            rt::dcheck!(*G_ACTIVE_HEAP_DUMPS.p() > 0);
            *G_ACTIVE_HEAP_DUMPS.p() = (*G_ACTIVE_HEAP_DUMPS.p()).wrapping_sub(1);
            if *G_ACTIVE_HEAP_DUMPS.p() == 0 {
                V8::set_crash_key(
                    get_dump_type_crash_key(),
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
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
        (*this).base.base.vptr = rt::table!(YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE);
        (*this).isolate = isolate;
        rt::dcheck!(!matches!(
            Heap::conservative_stack_scanning_mode_for_minor_gc(Isolate::heap_mut(isolate)),
            StackScanMode::None
        ));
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
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(YOUNG_GENERATION_CONSERVATIVE_STACK_VISITOR_VTABLE);
        // DCHECK(std::all_of(isolate->heap()->semi_space_new_space()->to_space().begin(),
        //     isolate->heap()->semi_space_new_space()->to_space().end(), [](const NormalPage* page) { return
        //     page->marking_bitmap()->is_clean(); }));
        let range = SemiSpaceNewSpace::from_space_mut(Heap::semi_space_new_space(Isolate::heap_mut((*this).isolate)));
        let mut begin = SemiSpace::begin_mut(range);
        let end = SemiSpace::end_mut(range);
        while begin.ne(end) {
            let page = PageIterator::deref(&raw mut begin);
            MarkingBitmap::clear_non_atomic(MutablePage::marking_bitmap_mut(page as *mut MutablePage));
            PageIterator::inc(&raw mut begin);
        }
        ConservativeStackVisitorBase::<Self>::destroy(this as *mut ConservativeStackVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn filter_page(chunk: *const MemoryChunk) -> bool { MemoryChunk::is_from_page(chunk) }

    #[inline]
    // DCHECK_EQ(map_word, object->map_word(RELAXED_LOAD));
    pub unsafe fn filter_large_object(object: TaggedHeapObject, map_word: MapWord) -> bool {
        !HeapLayout::is_self_forwarded_with_map_word(object, map_word)
    }

    #[inline]
    pub unsafe fn filter_normal_object(
        object: TaggedHeapObject,
        map_word: MapWord,
        bitmap: *mut MarkingBitmap,
    ) -> bool {
        rt::dcheck!(map_word.eq(HeapObject::map_word(object.arrow(), RELAXED_LOAD)));
        if map_word.is_forwarding_address() {
            rt::dcheck!(HeapLayout::is_self_forwarded(object));
            rt::dcheck!(MarkingBitmap::mark_bit_from_address(bitmap, HeapObject::address(object.arrow())).get());
            return false;
        }
        MarkBit::set(&mut MarkingBitmap::mark_bit_from_address(bitmap, HeapObject::address(object.arrow())));
        true
    }

    #[inline]
    pub unsafe fn handle_object_found(object: TaggedHeapObject, object_size: usize, bitmap: *mut MarkingBitmap) {
        rt::dcheck!(object_size as i128 == HeapObject::size(object.arrow()) as i128);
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
    type_info: ptr::null(),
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
    pub pinned_objects: *mut PinnedObjects,
    pub _of: PhantomData<ConcreteVisitor>,
}

impl ObjectPinningVisitorBase<ConservativeObjectPinningVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap, scavenger, pinned_objects, _of: PhantomData };
        this.base.vptr = rt::table!(OBJECT_PINNING_VISITOR_BASE_CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE);
        this
    }
}

impl ObjectPinningVisitorBase<PreciseObjectPinningVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap, scavenger, pinned_objects, _of: PhantomData };
        this.base.vptr = rt::table!(OBJECT_PINNING_VISITOR_BASE_PRECISE_OBJECT_PINNING_VISITOR_VTABLE);
        this
    }
}

impl<ConcreteVisitor: Copy> ObjectPinningVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot)
    where
        ConcreteVisitor: HandlePointer,
    {
        // DCHECK(root == Root::StackRoots || root == Root::HandleScope);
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
        // DCHECK(root == Root::StackRoots || root == Root::HandleScope);
        let mut p = start;
        while p.base.lt(end.base) {
            <ConcreteVisitor as HandlePointer>::handle_pointer(this as *mut ConcreteVisitor, p);
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn handle_heap_object(this: *mut Self, object: TaggedHeapObject) {
        // DCHECK(!HasWeakHeapObjectTag(object));
        // DCHECK(!MapWord::IsPacked(object.ptr()));
        // DCHECK(!HeapLayout::is_self_forwarded(object));
        if Scavenger::promote_if_large_object((*this).scavenger, object) {
            // Large objects are not moved and thus don't require pinning. Instead,
            // we scavenge large pages eagerly to keep them from being reclaimed (if
            // the page is only reachable from stack).
            return;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        let metadata = sbx_cast_ptr::<MutablePage, BasePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate_mut(chunk, Heap::isolate((*this).heap)),
        );
        // DCHECK(!metadata->is_large());
        // DCHECK(HeapLayout::in_young_generation(object));
        // DCHECK(Heap::in_from_page(object));
        let object_address = object.address();
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        // DCHECK(!map_word.is_forwarding_address());
        // DCHECK(std::all_of(pinned_objects.begin(), pinned_objects.end(), [object_address](PinnedObjectEntry&
        //     entry) { return entry.address != object_address; }));
        let object_size = HeapObject::safe_size_from_map(object.arrow(), map_word.to_map());
        // DCHECK_LT(0, object_size.value());
        PinnedObjects::push_back_move_3(
            (*this).pinned_objects,
            &mut PinnedObjectEntry { address: object_address, map_word, size: object_size, metadata },
        );
        if !BasePage::is_quarantined(metadata as *const BasePage) {
            BasePage::set_is_quarantined(metadata as *mut BasePage, true);
            if V8_FLAGS.scavenger_promote_quarantined_pages.to_value()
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
        destroy: ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::destroy,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::visit_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        _of: PhantomData,
    },
},));

pub static OBJECT_PINNING_VISITOR_BASE_PRECISE_OBJECT_PINNING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBaseVtable<PreciseObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectPinningVisitorBaseVtable::<PreciseObjectPinningVisitor> {
        destroy: ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::destroy,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::visit_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        _of: PhantomData,
    },
},));

pub trait HandlePointer: Sized {
    unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot);
}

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
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self { base: ObjectPinningVisitorBase::<Self>::new(heap, scavenger, pinned_objects) };
        this.base.base.vptr = rt::table!(CONSERVATIVE_OBJECT_PINNING_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        ObjectPinningVisitorBase::handle_heap_object(
            this as *mut ObjectPinningVisitorBase<Self>,
            cast::<HeapObject, Object, _, _>(p.deref()),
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
    type_info: ptr::null(),
    slots: ConservativeObjectPinningVisitorVtable {
        destroy: ConservativeObjectPinningVisitor::destroy,
        delete: |p0| unsafe {
            ConservativeObjectPinningVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::visit_root_pointers(
                p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::visit_root_pointer(
                p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
            )
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

rt::forward!(ConservativeObjectPinningVisitor as HandlePointer: handle_pointer(this: *mut Self, p: FullObjectSlot) = Self::handle_pointer);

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
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self { base: ObjectPinningVisitorBase::<Self>::new(heap, scavenger, pinned_objects) };
        this.base.base.vptr = rt::table!(PRECISE_OBJECT_PINNING_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn handle_pointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.deref();
        if !object.base.is_heap_object_strong() {
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        if !MemoryChunk::is_from_page(MemoryChunk::from_heap_object_heap_object(heap_object)) {
            return;
        }
        if HeapLayout::is_self_forwarded(heap_object) {
            return;
        }
        ObjectPinningVisitorBase::handle_heap_object(this as *mut ObjectPinningVisitorBase<Self>, heap_object);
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
            destroy: PreciseObjectPinningVisitor::destroy,
            delete: |p0| unsafe {
                PreciseObjectPinningVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                ObjectPinningVisitorBase::visit_root_pointers(
                    p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                ObjectPinningVisitorBase::visit_root_pointer(
                    p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

rt::forward!(PreciseObjectPinningVisitor as HandlePointer: handle_pointer(this: *mut Self, p: FullObjectSlot) = Self::handle_pointer);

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
        this.base.vptr = rt::table!(TREAT_CONSERVATIVELY_VISITOR_VTABLE);
        this.stressing_threshold = if V8_FLAGS.stress_scavenger_conservative_object_pinning_random.to_value() {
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
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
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
        type_info: ptr::null(),
        slots: TreatConservativelyVisitorVtable {
            destroy: TreatConservativelyVisitor::destroy,
            delete: |p0| unsafe {
                TreatConservativelyVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                TreatConservativelyVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                TreatConservativelyVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

pub unsafe fn pin_objects_conservative(
    heap: *mut Heap,
    scavenger: *mut Scavenger,
    pinned_objects: *mut PinnedObjects,
    stack_scan_mode: StackScanMode,
) {
    let isolate = Heap::isolate(heap);
    rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE);
    rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE);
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
    if V8_FLAGS.stress_scavenger_conservative_object_pinning.to_value() {
        let mut handles_visitor = TreatConservativelyVisitor::new(stack_visitor, heap);
        Heap::iterate_roots_for_precise_pinning(heap, &raw mut handles_visitor as *mut RootVisitor);
    }
}

pub unsafe fn pin_objects_precise(heap: *mut Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) {
    rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE);
    rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE);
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

pub unsafe fn restore_pinned_objects(new_space: *mut SemiSpaceNewSpace, pinned_objects: *const PinnedObjects) {
    // Restore the maps of quarantined objects. We use the iteration over
    // quarantined objects to split them based on pages. This will be used below
    // for sweeping the quarantined pages (since there are no markbits).
    rt::dcheck!(0 == SemiSpaceNewSpace::quarantined_page_count(new_space));
    let mut quarantined_objects_size: usize = 0;
    let mut begin = PinnedObjects::begin(pinned_objects);
    let end = PinnedObjects::end(pinned_objects);
    while !eq_wrap_iter_wrap_iter(begin, end) {
        let parts = begin.deref();
        rt::dcheck!(BasePage::contains((*parts).metadata as *const BasePage, (*parts).address));
        rt::dcheck!(!(*parts).map_word.is_forwarding_address());
        let object = HeapObject::from_address((*parts).address);
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
        HeapObject::set_map_word(object.arrow(), (*parts).map_word.to_map(), RELAXED_STORE);
        rt::dcheck!(!HeapLayout::is_self_forwarded(object));
        rt::dcheck!(BasePage::is_quarantined((*parts).metadata as *const BasePage));
        if !BasePage::will_be_promoted((*parts).metadata as *const BasePage) {
            quarantined_objects_size =
                quarantined_objects_size.wrapping_add(*SafeHeapObjectSize::value(&raw const (*parts).size) as usize);
        }
        __wrap_iter::<*const PinnedObjectEntry>::inc(&raw mut begin);
    }
    SemiSpaceNewSpace::set_quarantined_size(new_space, quarantined_objects_size);
}

pub unsafe fn quarantine_pinned_pages(new_space: *mut SemiSpaceNewSpace) {
    let mut next_page = SemiSpace::first_page_mut(SemiSpaceNewSpace::from_space_mut(new_space));
    while !next_page.is_null() {
        let current_page = next_page;
        next_page = NormalPage::next_page_mut(current_page);
        // DCHECK(chunk->is_from_page());
        if !BasePage::is_quarantined(current_page as *const BasePage) {
            continue;
        }
        if BasePage::will_be_promoted(current_page as *const BasePage) {
            // free list categories will be relinked by the quarantined page sweeper
            // after sweeping is done.
            NewSpace::promote_page_to_old_space(new_space as *mut NewSpace, current_page, FreeMode::DoNotLinkCategory);
        // DCHECK(!chunk->in_young_generation());
        } else {
            SemiSpaceNewSpace::move_quarantined_page(new_space, current_page);
            // DCHECK(!chunk->is_from_page());
            // DCHECK(chunk->is_to_page());
        }
        rt::dcheck!(MarkingBitmap::is_clean(MutablePage::marking_bitmap_mut(current_page as *mut MutablePage)));
        // DCHECK(!chunk->is_from_page());
        rt::dcheck!(!BasePage::is_quarantined(current_page as *const BasePage));
        rt::dcheck!(!BasePage::will_be_promoted(current_page as *const BasePage));
    }
}

impl QuarantinedPageSweeperJobTask {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, pinned_objects: *const PinnedObjects) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE);
        (*this).heap = heap;
        (*this).trace_id = this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize;
        (*this).should_zap = should_zap_garbage();
        (*this).pinned_objects = PinnedObjects::new_copy(pinned_objects);
        (*this).is_done = AtomicBool::from_value(false);
        (*this).pinned_object_per_page = UnorderedMapUsizePair::new();
        (*this).next_page_iterator = __hash_map_iterator::new();
        // DCHECK(!pinned_objects.empty());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        rt::dcheck!(
            !JobDelegate::is_joining_thread(delegate)
                || (Heap::is_main_thread((*this).heap)
                    || (!Isolate::is_shared_space_isolate(Heap::isolate((*this).heap))
                        && Heap::is_main_thread(Isolate::heap_mut(Isolate::shared_space_isolate(Heap::isolate(
                            (*this).heap
                        ))))))
        );
        let is_main_thread = JobDelegate::is_joining_thread(delegate) && Heap::is_main_thread((*this).heap);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // DCHECK(!is_done.load(std::memory_order_relaxed));
        // DCHECK(!pinned_objects.empty());
        if UnorderedMapUsizePair::empty(&raw const (*this).pinned_object_per_page) {
            // Populate the per page map.
            for entry in rt::each(
                PinnedObjects::begin_mut(&raw mut (*this).pinned_objects).__i,
                PinnedObjects::end_mut(&raw mut (*this).pinned_objects).__i,
            ) {
                rt::dcheck!(!HeapLayout::is_self_forwarded(HeapObject::from_address((*entry).address)));
                let chunk = MemoryChunk::from_address((*entry).address);
                rt::dcheck!(!BasePage::is_quarantined(MemoryChunk::metadata_with_isolate_mut(
                    chunk,
                    Heap::isolate((*this).heap)
                )));
                let objects_for_page =
                    UnorderedMapUsizePair::index_copy_5(&raw mut (*this).pinned_object_per_page, &raw const chunk);
                // DCHECK(!std::any_of(objects_for_page.begin(), objects_for_page.end(), [entry](auto& object_and_size) {
                //     return object_and_size.first == entry.address; }));
                VectorUsizePairUsize::emplace_back_with_2_args::<*const usize, *const u32, usize, u32>(
                    objects_for_page,
                    (*entry).address,
                    *SafeHeapObjectSize::value(&raw const (*entry).size),
                );
            }
            // Initialize the iterator.
            (*this).next_page_iterator = UnorderedMapUsizePair::begin_mut(&raw mut (*this).pinned_object_per_page);
            // DCHECK_NE(next_page_iterator, pinned_object_per_page.end());
        }
        // Sweep all quarantined pages.
        while !eq((*this).next_page_iterator, UnorderedMapUsizePair::end_mut(&raw mut (*this).pinned_object_per_page)) {
            if JobDelegate::should_yield(delegate) {
                return;
            }
            let chunk = (*(*this).next_page_iterator.arrow()).first;
            let page = MemoryChunk::metadata_with_isolate_mut(chunk, Heap::isolate((*this).heap)) as *mut NormalPage;
            // DCHECK(!chunk->is_from_page());
            if matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_SPACE) {
                // DCHECK(chunk->is_to_page());
                {
                    rt::temp!(t, function_9<*mut Heap, usize, usize, bool>);
                    function_9::<*mut Heap, usize, usize, bool>::construct(
                        t.p(),
                        Some(Self::create_filler_free_space_handler),
                    );
                    Self::sweep_page(
                        this,
                        t.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator.arrow()).second,
                    );
                }
            } else {
                rt::dcheck!(matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::OLD_SPACE));
                let _guard = rt::scoped(MutexGuard::from_mutex(MutablePage::mutex(page as *mut MutablePage)));
                // If for some reason the page is swept twice, this DCHECK will fail.
                rt::dcheck!(
                    BasePage::area_size(page as *const BasePage) == BasePage::allocated_bytes(page as *const BasePage)
                );
                let filler_size_on_page: usize = {
                    rt::temp!(t, function_9<*mut Heap, usize, usize, bool>);
                    function_9::<*mut Heap, usize, usize, bool>::construct(
                        t.p(),
                        Some(Self::add_to_free_list_free_space_handler),
                    );
                    Self::sweep_page(this, t.live(), chunk, page, &raw mut (*(*this).next_page_iterator.arrow()).second)
                };
                rt::dcheck!(matches!(
                    BaseSpace::identity(MutablePage::owner(page as *const MutablePage) as *const BaseSpace),
                    AllocationSpace::OLD_SPACE
                ));
                let old_space = MutablePage::owner(page as *const MutablePage) as *mut OldSpace;
                OldSpace::relink_quarantined_page_free_list(old_space, page, filler_size_on_page);
            }
            __hash_map_iterator::post_inc(&raw mut (*this).next_page_iterator, 0);
        }
        __atomic_base::store(&raw mut (*this).is_done.base, true, MEMORY_ORDER_RELAXED);
        UnorderedMapUsizePair::clear(&raw mut (*this).pinned_object_per_page);
        PinnedObjects::clear(&raw mut (*this).pinned_objects);
    }

    pub unsafe fn create_filler_free_space_handler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            zap_block(address, size, zap_value());
        }
        Heap::create_filler_object_at(
            heap,
            address,
            size as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
    }

    pub unsafe fn add_to_free_list_free_space_handler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            zap_block(address, size, zap_value());
        }
        rt::dcheck!(matches!(
            BaseSpace::identity(MutablePage::owner(
                NormalPage::from_address_isolate(Heap::isolate(heap), address) as *const MutablePage
            ) as *const BaseSpace),
            AllocationSpace::OLD_SPACE
        ));
        rt::dcheck!(MutablePage::sweeping_done(
            NormalPage::from_address_isolate(Heap::isolate(heap), address) as *const MutablePage
        ));
        let old_space = Heap::old_space(heap);
        PagedSpaceBase::free_during_sweep(old_space as *mut PagedSpaceBase, address, size);
    }

    pub unsafe fn sweep_page(
        this: *mut Self,
        free_space_handler: *mut function_9<*mut Heap, usize, usize, bool>,
        chunk: *mut MemoryChunk,
        page: *mut NormalPage,
        pinned_objects_on_page: *mut VectorUsizePairUsize,
    ) -> usize {
        rt::dcheck!(
            page as *mut BasePage == MemoryChunk::metadata_with_isolate_mut(chunk, Heap::isolate((*this).heap))
        );
        // DCHECK(!pinned_objects_on_page.empty());
        let mut start = BasePage::area_start(page as *const BasePage);
        sort::<_, *mut pair<usize, usize>, _, __unwrap_iter_impl<__wrap_iter<*mut pair<usize, usize>>>>(
            VectorUsizePairUsize::begin_mut(pinned_objects_on_page),
            VectorUsizePairUsize::end_mut(pinned_objects_on_page),
        );
        let mut filler_size_on_page: usize = 0;
        let mut begin = VectorUsizePairUsize::begin_mut(pinned_objects_on_page);
        let end_2 = VectorUsizePairUsize::end_mut(pinned_objects_on_page);
        while !eq_wrap_iter(begin, end_2) {
            let parts = begin.deref() as *const pair<usize, usize>;
            let object_adress = &raw const (*parts).first;
            let object_size = &raw const (*parts).second;
            rt::dcheck!(start <= *object_adress);
            if start != *object_adress {
                let filler_size = (*object_adress).wrapping_sub(start);
                function_9::<*mut Heap, usize, usize, bool>::call(
                    free_space_handler,
                    (*this).heap,
                    start,
                    filler_size,
                    (*this).should_zap,
                );
                filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
            }
            start = (*object_adress).wrapping_add(*object_size);
            __wrap_iter::<*mut pair<usize, usize>>::inc(&raw mut begin);
        }
        let end = BasePage::area_end(page as *const BasePage);
        if start != end {
            let filler_size = end.wrapping_sub(start);
            function_9::<*mut Heap, usize, usize, bool>::call(
                free_space_handler,
                (*this).heap,
                start,
                filler_size,
                (*this).should_zap,
            );
            filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
        }
        filler_size_on_page
    }
}

impl QuarantinedPageSweeper {
    pub unsafe fn start_sweeping(this: *mut Self, pinned_objects: *const PinnedObjects) {
        // DCHECK_NULL(job_handle);
        // DCHECK(!pinned_objects.empty());
        rt::scoped!(unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>, job = make_unique_job_task((*this).heap, pinned_objects));
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut job),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_493_VALUE.p() }),
            ))
            .0,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn finish_sweeping(this: *mut Self) {
        JobHandle::join((*this).job_handle.arrow());
        unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).job_handle,
            ptr::null_mut(),
        );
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
        type_info: ptr::null(),
        slots: RootScavengeVisitorVtable {
            destroy: RootScavengeVisitor::destroy,
            delete: |p0| unsafe {
                RootScavengeVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootScavengeVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootScavengeVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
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
    pub unsafe fn process(heap: *mut Heap, ephemeron_table_list: *mut Worklist<Tagged<EphemeronHashTable>, 128>) {
        Self::clear_young_ephemerons(ephemeron_table_list);
        Self::clear_old_ephemerons(heap);
    }

    /// Clear ephemeron entries from EphemeronHashTables in new-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn clear_young_ephemerons(ephemeron_table_list: *mut Worklist<Tagged<EphemeronHashTable>, 128>) {
        Worklist::<Tagged<EphemeronHashTable>, 128>::iterate(
            ephemeron_table_list,
            |table: Tagged<EphemeronHashTable>| {
                let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
                let mut begin = InternalIndexRange::begin(&raw mut range);
                let end = InternalIndexRange::end(&raw mut range);
                while begin.ne(end) {
                    'next: {
                        let i = InternalIndex::deref(&raw mut begin);
                        // Keys in EphemeronHashTables must be heap objects.
                        let key_slot = CompressedHeapObjectSlot::with_slot(
                            TaggedArrayBase::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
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
                        // DCHECK_IMPLIES(V8_STATIC_ROOTS_BOOL && v8_flags.unmap_holes, !is_any_hole(key));
                        let map_word = HeapObject::map_word(key.arrow(), RELAXED_LOAD);
                        if !map_word.is_forwarding_address() {
                            // If the key is not forwarded, then it's dead.
                            rt::dcheck!(is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                            ObjectHashTableBase::remove_entry(
                                table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                                i,
                            );
                        } else {
                            // Otherwise, we need to update the key slot to the forwarded address.
                            rt::dcheck!(!is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                            key_slot.store_heap_object(map_word.to_forwarding_address(key));
                        }
                    }
                    InternalIndex::inc(&raw mut begin);
                }
            },
        );
        Worklist::clear(ephemeron_table_list);
    }

    /// Clear ephemeron entries from EphemeronHashTables in old-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn clear_old_ephemerons(heap: *mut Heap) {
        let table_map = EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set(heap));
        let mut it = UnorderedMapI32FlatHashSet::begin_mut(table_map);
        while !eq(it, UnorderedMapI32FlatHashSet::end_mut(table_map)) {
            let table = (*it.arrow()).first;
            let indices = &raw mut (*it.arrow()).second;
            let mut iti = raw_hash_set_2::begin_mut::<i32>(indices as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>);
            while ne(
                &raw const iti,
                &raw_hash_set_2::end_mut::<i32>(indices as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>),
            ) {
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::with_slot(
                    TaggedArrayBase::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                            { ENTRY_SIZE },
                            { ELEMENTS_START_INDEX },
                        >(InternalIndex::new(*raw_hash_set_iterator::deref::<*const i32>(
                            &raw const iti,
                        ) as usize)) as u32,
                    )
                    .base,
                );
                let key = key_slot.to_heap_object();
                // If the key is not young, we don't need it in the remembered set.
                if !HeapLayout::in_young_generation_heap_object(key) {
                    raw_hash_set_2::erase_raw_hash_set_iterator(
                        indices as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
                        raw_hash_set_iterator::<FlatHashSetPolicy<i32>, i32>::post_inc(&raw mut iti, 0),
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
                let map_word = HeapObject::map_word(key.arrow(), RELAXED_LOAD);
                rt::dcheck!(!Heap::in_to_page_heap_object(key) || !map_word.is_forwarding_address());
                if !map_word.is_forwarding_address() {
                    // If the key is not forwarded, then it's dead.
                    rt::dcheck!(is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                    ObjectHashTableBase::remove_entry(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        InternalIndex::new(*raw_hash_set_iterator::deref::<*const i32>(&raw const iti) as usize),
                    );
                    raw_hash_set_2::erase_raw_hash_set_iterator(
                        indices as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
                        raw_hash_set_iterator::<FlatHashSetPolicy<i32>, i32>::post_inc(&raw mut iti, 0),
                    );
                } else {
                    // Otherwise, we need to update the key slot to the forwarded address.
                    rt::dcheck!(!is_unscavenged_heap_object(TaggedObject::from_tagged_impl(key.base)));
                    let forwarded = map_word.to_forwarding_address(key);
                    key_slot.store_heap_object(forwarded);
                    if !HeapLayout::in_young_generation_heap_object(forwarded) {
                        // If the key was promoted out of new space, we don't need to keep
                        // it in the remembered set.
                        raw_hash_set_2::erase_raw_hash_set_iterator(
                            indices as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
                            raw_hash_set_iterator::<FlatHashSetPolicy<i32>, i32>::post_inc(&raw mut iti, 0),
                        );
                    } else {
                        raw_hash_set_iterator::inc(&raw mut iti);
                    }
                }
            }
            if raw_hash_set_2::empty(indices as *const raw_hash_set_2<FlatHashSetPolicy<i32>>) {
                it = UnorderedMapI32FlatHashSet::erase(table_map, it);
            } else {
                __hash_map_iterator::inc(&raw mut it);
            }
        }
    }
}

pub unsafe fn sweep_array_buffer_extensions(heap: *mut Heap) {
    rt::dcheck!(0 == LargeObjectSpace::size(Heap::new_lo_space(heap) as *const LargeObjectSpace));
    ArrayBufferSweeper::request_sweep(
        Heap::array_buffer_sweeper(heap),
        ArrayBufferSweeperSweepingType::Young,
        if Space::dyn_size_of_objects(Heap::new_space(heap) as *const Space) == 0 {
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
    if !V8_FLAGS.scavenger_high_survival_promotion.to_value() {
        return false;
    }
    if V8_FLAGS.scavenger_chaos_mode.to_value() {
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

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn number_of_scavenge_tasks(heap: *mut Heap) -> i32 {
    // The maximum number of scavenger tasks including the main thread. The actual
    // number of tasks is determined at runtime.
    if !V8_FLAGS.parallel_scavenge.to_value() {
        return 1;
    }
    let num_scavenge_tasks =
        SemiSpaceNewSpace::total_capacity(SemiSpaceNewSpace::from(Heap::new_space(heap))) as i32 / MB + 1;
    if NUM_CORES_GUARD.begin() {
        *NUM_CORES.p() = Platform::number_of_worker_threads(V8::get_current_platform()).wrapping_add(1);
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
    surviving_new_large_objects: *const vector<UnorderedMapMap, allocator<UnorderedMapMap>>,
) -> usize {
    rt::dcheck!(!IncrementalMarking::is_marking(Heap::incremental_marking(heap)));
    let mut surviving_size: usize = 0;
    for surviving_object_map in
        rt::each(vector::begin(surviving_new_large_objects).__i, vector::end(surviving_new_large_objects).__i)
    {
        let mut begin = UnorderedMapMap::begin(surviving_object_map);
        let end = UnorderedMapMap::end(surviving_object_map);
        while !eq_hash_const_iterator(begin, end) {
            let update_info = begin.deref();
            let object = (*update_info).first;
            let map = (*update_info).second;
            rt::dcheck!(HeapLayout::is_self_forwarded(object));
            // Order is important here. We have to re-install the map to have access
            // to meta-data like size during page promotion.
            HeapObject::set_map_word(object.arrow(), map, RELAXED_STORE);
            surviving_size = surviving_size.wrapping_add(*SafeHeapObjectSize::value_move(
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
            __hash_map_const_iterator::inc(&raw mut begin);
        }
    }
    LargeObjectSpace::set_objects_size(Heap::new_lo_space(heap) as *mut LargeObjectSpace, 0);
    surviving_size
}

#[cfg(not(feature = "libv8.so"))]
impl ScavengerCollector {
    /// Performs synchronous parallel garbage collection based on semi-space
    /// copying algorithm.
    pub unsafe fn collect_garbage(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        rt::object!(collect_full_heap_dump_if_crash = ScopedFullHeapCrashKey::construct());
        // DCHECK(!quarantined_page_sweeper->is_sweeping());
        rt::dcheck!(!ArrayBufferSweeper::sweeping_in_progress(Heap::array_buffer_sweeper((*this).heap)));
        let new_space = SemiSpaceNewSpace::from(Heap::new_space((*this).heap));
        SemiSpaceNewSpace::garbage_collection_prologue(new_space);
        SemiSpaceNewSpace::swap_semi_spaces(new_space);
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        NewLargeObjectSpace::flip(Heap::new_lo_space((*this).heap));
        rt::dcheck!(!MainAllocator::is_lab_valid(HeapAllocator::new_space_allocator(Heap::allocator((*this).heap))));
        rt::object!(empty_chunks = Worklist::<*mut MutablePage, 64>::construct());
        rt::object!(copied_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(promoted_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(ephemeron_table_list = Worklist::<Tagged<EphemeronHashTable>, 128>::construct());
        rt::object!(js_weak_refs_list = Worklist::<Tagged<JSWeakRef>, 64>::construct());
        rt::object!(weak_cells_list = Worklist::<Tagged<WeakCell>, 64>::construct());
        rt::scoped!(PinnedObjects, pinned_objects = PinnedObjects::new());
        let stack_scan_mode = Heap::conservative_stack_scanning_mode_for_minor_gc((*this).heap);
        let is_using_conservative_stack_scanning =
            !matches!(stack_scan_mode, StackScanMode::None) && Heap::is_gc_with_stack((*this).heap);
        let is_using_precise_pinning = Heap::should_use_precise_pinning_for_minor_gc((*this).heap);
        let should_handle_weak_objects_weakly = V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_value()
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
            VectorScavenger::emplace_back_with_arg::<*mut unique_ptr<Scavenger, default_delete<Scavenger>>>(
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
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY);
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
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                ThreadKind::Main,
            ));
            OldGenerationMemoryChunkIterator::for_all((*this).heap, {
                let old_to_new_chunks = &raw mut old_to_new_chunks;
                move |chunk: *mut MutablePage| {
                    if !MutablePage::slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(chunk).is_null()
                        || !MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(chunk).is_null()
                        || !MutablePage::slot_set::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>(chunk)
                            .is_null()
                    {
                        VectorParallelWorkItem::emplace_back_with_2_args::<
                            ParallelWorkItem,
                            *mut *mut MutablePage,
                            ParallelWorkItem,
                            *mut MutablePage,
                        >(old_to_new_chunks, ParallelWorkItem::new(), chunk);
                    }
                }
            });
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
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE);
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                ThreadKind::Main,
            ));
            let mut estimate_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_value(0);
            rt::scoped!(unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>, job = make_unique_scavenger_job_task((*this).heap, &raw mut scavengers, &raw mut old_to_new_chunks, copied_list, promoted_list, &raw mut estimate_concurrency));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = Platform::post_job(V8::get_current_platform(), TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut job), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() })));
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                // Copy roots.
                rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_ROOTS);
                rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_ROOTS);
                let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::SCAVENGER_SCAVENGE_ROOTS,
                    ThreadKind::Main,
                ));
                rt::object!(root_scavenge_visitor = RootScavengeVisitor::construct(main_thread_scavenger));
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let mut options = EnumSet::<SkipRoot, i32> { bits: 783, _of: PhantomData };
                if is_using_precise_pinning {
                    <EnumSet<SkipRoot>>::add_2(
                        &raw mut options,
                        EnumSet::<SkipRoot, i32> { bits: 48, _of: PhantomData },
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
            JobHandle::notify_concurrency_increase(job_handle.arrow());
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            JobHandle::join(job_handle.arrow());
            // DCHECK(copied_list.IsEmpty());
            // DCHECK(promoted_list.IsEmpty());
            let estimated_concurrency = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const estimate_concurrency.base.base,
                MEMORY_ORDER_RELAXED,
            );
            GCTracer::sample_concurrency_esimate(
                Heap::tracer((*this).heap),
                if estimated_concurrency == 0 { 1 } else { estimated_concurrency },
            );
        }
        {
            // Scavenge weak global handles.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS);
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
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_FINALIZE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_FINALIZE);
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_FINALIZE,
                ThreadKind::Main,
            ));
            rt::scoped!(vector<UnorderedMapMap, allocator<UnorderedMapMap>>, surviving_new_large_objects = vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::new());
            Scavenger::finalize(main_thread_scavenger, &raw mut surviving_new_large_objects);
            for scavenger in rt::each(
                VectorScavenger::begin_mut(&raw mut scavengers).__i,
                VectorScavenger::end_mut(&raw mut scavengers).__i,
            ) {
                Scavenger::finalize((*scavenger).arrow(), &raw mut surviving_new_large_objects);
            }
            VectorScavenger::clear_3(&raw mut scavengers);
            // Sweep the external pointer table.
            rt::dcheck!(ConcurrentMarking::is_stopped(Heap::concurrent_marking((*this).heap)));
            rt::dcheck!(!IncrementalMarking::is_major_marking(Heap::incremental_marking((*this).heap)));
            ExternalPointerTable::sweep(
                Isolate::external_pointer_table(isolate),
                Heap::young_external_pointer_space((*this).heap),
                Isolate::counters(isolate),
            );
            handle_surviving_new_large_objects((*this).heap, &raw const surviving_new_large_objects)
        };
        ScavengerEphemeronProcessor::process((*this).heap, ephemeron_table_list);
        // DCHECK_IMPLIES(!should_handle_weak_objects_weakly, js_weak_refs_list.IsEmpty());
        // DCHECK_IMPLIES(!should_handle_weak_objects_weakly, weak_cells_list.IsEmpty());
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::process((*this).heap, js_weak_refs_list, weak_cells_list);
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED);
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
                <function_3<*mut TaggedHeapObject>>::construct_2(
                    t.p(),
                    ScavengerCollectorCollectGarbageClosure { _empty: 0 },
                );
                t.live()
            });
        }
        SemiSpaceNewSpace::garbage_collection_epilogue(new_space);
        // Start sweeping quarantined pages.
        if !PinnedObjects::empty(&raw const pinned_objects) {
            QuarantinedPageSweeper::start_sweeping((*this).quarantined_page_sweeper.arrow(), &raw const pinned_objects);
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            GCTracer::notify_young_sweeping_completed(Heap::tracer((*this).heap));
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_FREE_REMEMBERED_SET);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_FREE_REMEMBERED_SET);
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_FREE_REMEMBERED_SET,
                ThreadKind::Main,
            ));
            rt::scoped!(WorklistLocal<*mut MutablePage, 64>, empty_chunks_local = WorklistLocal::new(empty_chunks));
            let mut chunk = ptr::null_mut::<MutablePage>();
            while WorklistLocal::pop(&raw mut empty_chunks_local, &raw mut chunk) {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::check_possibly_empty_buckets(chunk);
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::check_possibly_empty_buckets(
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
        rt::dcheck!(surviving_new_large_objects_size <= Heap::survived_young_object_size((*this).heap));
        Heap::update_high_young_generation_survival_rate(
            (*this).heap,
            Heap::survived_young_object_size((*this).heap).wrapping_sub(surviving_new_large_objects_size),
        );
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::SCAVENGER_RESIZE_NEW_SPACE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::SCAVENGER_RESIZE_NEW_SPACE);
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
pub struct ScavengerCollectorCollectGarbageClosure {
    pub _empty: u8,
}

impl ScavengerCollectorCollectGarbageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: TaggedHeapObject) -> bool { true }
}

rt::forward!(ScavengerCollectorCollectGarbageClosure as CallWithSeed<TaggedHeapObject, bool, 0, 0>: call(this: *const Self, p1: TaggedHeapObject) -> bool = Self::call);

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
        ephemeron_table_list: *mut Worklist<Tagged<EphemeronHashTable>, 128>,
        js_weak_refs_list: *mut Worklist<Tagged<JSWeakRef>, 64>,
        weak_cells_list: *mut Worklist<Tagged<WeakCell>, 64>,
        should_handle_weak_objects_weakly: bool,
        promote_all_young_objects: bool,
    ) {
        (*this).heap = heap;
        (*this).local_empty_chunks = WorklistLocal::new(empty_chunks);
        (*this).local_copied_list = WorklistLocal::new(copied_list);
        (*this).local_promoted_list = WorklistLocal::new(promoted_list);
        (*this).local_ephemeron_table_list = WorklistLocal::new(ephemeron_table_list);
        (*this).local_js_weak_refs_list = WorklistLocal::new(js_weak_refs_list);
        (*this).local_weak_cells_list = WorklistLocal::new(weak_cells_list);
        (*this).local_ephemeron_remembered_set = UnorderedMapI32FlatHashSet::new();
        (*this).local_surviving_new_large_objects = UnorderedMapMap::new();
        (*this).copied_size = 0;
        (*this).promoted_size = 0;
        EvacuationAllocator::construct(
            &raw mut (*this).allocator,
            heap,
            CompactionSpaceKind::CompactionSpaceForScavenge,
        );
        (*this).rng = optional::new();
        (*this).is_logging = is_logging;
        (*this).shared_string_table =
            FlagValues::SHARED_STRING_TABLE.to_value() && Isolate::has_shared_space(Heap::isolate(heap));
        (*this).mark_shared_heap = Isolate::is_shared_space_isolate(Heap::isolate(heap));
        (*this).shortcut_strings = Heap::can_shortcut_strings_during_gc(heap, GarbageCollector::SCAVENGER);
        (*this).should_handle_weak_objects_weakly = should_handle_weak_objects_weakly;
        (*this).promote_all_young_objects = promote_all_young_objects;
        rt::dcheck!(!IncrementalMarking::is_marking(Heap::incremental_marking(heap)));
        if V8_FLAGS.scavenger_chaos_mode.to_value() {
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
    pub unsafe fn synchronize_page_access(
        this: *const Self,
        object: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
    }

    /// Tries to allocate a new target and migrate `object` over to it. Returns
    /// false if the space could not be allocated. Will return true if the object
    /// was migrated and the `slot` was updated, independent of whether this
    /// migrate operation copied the object or some other racing operation
    /// succeeded.
    #[inline(always)]
    pub unsafe fn try_migrate_object(
        this: *mut Self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        source: TaggedHeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: impl Fn(TaggedHeapObject) + Copy,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        // DCHECK_LE(static_cast<size_t>(object_size.value()), MemoryChunkLayout::allocatable_memory_in_data_page());
        let mut target = TaggedHeapObject::new();
        if !EvacuationAllocator::allocate(
            &raw mut (*this).allocator,
            space,
            object_size,
            HeapObject::required_alignment(space, map),
        )
        .to::<HeapObject, _>(&raw mut target)
        {
            return false;
        }
        // DCHECK(heap()->marking_state()->is_unmarked(target));
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.arrow(), MapWord::from_map(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::free_last(&raw mut (*this).allocator, space, target, object_size);
            let map_word = HeapObject::map_word(source.arrow(), RELAXED_LOAD);
            update_heap_object_reference_slot(slot, map_word.to_forwarding_address(source));
            Self::synchronize_page_access(this, TaggedUnion::from_tagged_union_3::<HeapObjectReference>(slot.deref()));
            // DCHECK(!Heap::in_from_page(*slot));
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
            SafeHeapObjectSize::new(
                (*SafeHeapObjectSize::value_mut(&raw mut object_size)).wrapping_sub(TAGGED_SIZE as u32),
            ),
        );
        if (*this).is_logging {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::on_move_event(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::value_mut(&raw mut object_size) as i32,
            );
        }
        update_heap_object_reference_slot(slot, target);
        on_success(target);
        true
    }

    #[inline(always)]
    pub unsafe fn try_migrate_object_full_heap_object_slot(
        this: *mut Self,
        map: Tagged<Map>,
        slot: FullHeapObjectSlot,
        source: TaggedHeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: impl Fn(TaggedHeapObject) + Copy,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        // DCHECK_LE(static_cast<size_t>(object_size.value()), MemoryChunkLayout::allocatable_memory_in_data_page());
        let mut target = TaggedHeapObject::new();
        if !EvacuationAllocator::allocate(
            &raw mut (*this).allocator,
            space,
            object_size,
            HeapObject::required_alignment(space, map),
        )
        .to::<HeapObject, _>(&raw mut target)
        {
            return false;
        }
        // DCHECK(heap()->marking_state()->is_unmarked(target));
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.arrow(), MapWord::from_map(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::free_last(&raw mut (*this).allocator, space, target, object_size);
            let map_word = HeapObject::map_word(source.arrow(), RELAXED_LOAD);
            update_heap_object_reference_slot(slot, map_word.to_forwarding_address(source));
            // DCHECK(!Heap::in_from_page(*slot));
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
            SafeHeapObjectSize::new(
                (*SafeHeapObjectSize::value_mut(&raw mut object_size)).wrapping_sub(TAGGED_SIZE as u32),
            ),
        );
        if (*this).is_logging {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::on_move_event(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::value_mut(&raw mut object_size) as i32,
            );
        }
        update_heap_object_reference_slot(slot, target);
        on_success(target);
        true
    }

    #[inline(always)]
    pub unsafe fn semi_space_copy_object<THeapObjectSlot: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool
    where
        Self: TryMigrateObject<THeapObjectSlot>,
    {
        // DCHECK(heap()->allowed_to_be_migrated(map, object, NEW_SPACE));
        <Self as TryMigrateObject<THeapObjectSlot>>::try_migrate_object(
            this,
            map,
            slot,
            object,
            object_size,
            AllocationSpace::NEW_SPACE,
            move |target: TaggedHeapObject| {
                (*this).copied_size =
                    (*this).copied_size.wrapping_add(*SafeHeapObjectSize::value(&raw const object_size) as usize);
                if matches!(object_fields, ObjectFields::MaybePointers) {
                    WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
                        &raw mut (*this).local_copied_list,
                        ScavengedObjectListEntry { heap_object: target, map, size: object_size },
                    );
                }
            },
        )
    }

    #[inline(always)]
    pub unsafe fn promote_object<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool
    where
        Self: TryMigrateObject<THeapObjectSlot>,
    {
        // DCHECK_GE(object_size.value(), Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS * TAGGED_SIZE);
        let target_space: AllocationSpace = if PROMOTION_HEAP_CHOICE == PromotionHeapChoice::PromoteIntoLocalHeap as u32
        {
            AllocationSpace::OLD_SPACE
        } else {
            AllocationSpace::SHARED_SPACE
        };
        <Self as TryMigrateObject<THeapObjectSlot>>::try_migrate_object(
            this,
            map,
            slot,
            object,
            object_size,
            target_space,
            move |target: TaggedHeapObject| {
                (*this).promoted_size =
                    (*this).promoted_size.wrapping_add(*SafeHeapObjectSize::value(&raw const object_size) as usize);
                if matches!(object_fields, ObjectFields::MaybePointers) {
                    WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
                        &raw mut (*this).local_promoted_list,
                        ScavengedObjectListEntry { heap_object: target, map, size: object_size },
                    );
                }
            },
        )
    }

    /// Different cases for object evacuation.
    #[inline(always)]
    pub unsafe fn evacuate_object_default<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult
    where
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
        THeapObjectSlot: Deref,
    {
        if Self::handle_large_object(this, map, object, object_size, object_fields) {
            return SlotCallbackResult::REMOVE_SLOT;
        }
        // DCHECK_LE(static_cast<size_t>(object_size.value()), MemoryChunkLayout::allocatable_memory_in_data_page());
        if !Self::should_be_promoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::semi_space_copy_object(this, map, slot, object, object_size, object_fields) {
                return remembered_set_entry_needed((*this).heap, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::promote_object::<_, PROMOTION_HEAP_CHOICE>(this, map, slot, object, object_size, object_fields) {
            return remembered_set_entry_needed((*this).heap, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::semi_space_copy_object(this, map, slot, object, object_size, object_fields) {
            return remembered_set_entry_needed((*this).heap, slot);
        }
        Heap::fatal_process_out_of_memory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline]
    pub unsafe fn evacuate_thin_string<THeapObjectSlot: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: Tagged<ThinString>,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: Deref + Store,
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
    {
        if (*this).shortcut_strings {
            let actual = <Tagged<String>>::from_tagged(ThinString::actual(object.arrow()));
            // ThinStrings always refer to internalized strings, which are always in old
            // space.
            // DCHECK(!HeapLayout::in_young_generation(actual));
            update_heap_object_reference_slot(slot, actual.base);
            HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, actual.base, RELAXED_STORE);
            return SlotCallbackResult::REMOVE_SLOT;
        }
        // DCHECK_EQ(ObjectFields::MaybePointers, Map::object_fields_from(map->visitor_id()));
        Self::evacuate_object_default::<_, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
            this,
            map,
            slot,
            object.base,
            object_size,
            ObjectFields::MaybePointers,
        )
    }

    #[inline]
    pub unsafe fn evacuate_shortcut_candidate<THeapObjectSlot: Copy>(
        this: *mut Self,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        object: Tagged<ConsString>,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: Deref + Store + ToHeapObject,
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
    {
        // DCHECK(is_shortcut_candidate(map->instance_type()));
        if (*this).shortcut_strings
            && ConsString::unchecked_second(object.arrow()).base.eq(ReadOnlyRoots::from_heap(Self::heap(this))
                .empty_string()
                .base
                .base
                .base)
        {
            let first = cast::<HeapObject, Object, _, TaggedHeapObject>(ConsString::unchecked_first(object.arrow()));
            update_heap_object_reference_slot(slot, first);
            if !HeapLayout::in_young_generation_heap_object(first) {
                HeapObject::set_map_word_forwarded(object.arrow() as *mut HeapObject, first, RELAXED_STORE);
                return SlotCallbackResult::REMOVE_SLOT;
            }
            // Use scavenge_object to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::scavenge_object_no(this, slot, first);
            HeapObject::set_map_word_forwarded(
                object.arrow() as *mut HeapObject,
                <THeapObjectSlot as ToHeapObject>::to_heap_object(slot),
                RELAXED_STORE,
            );
            return result;
        }
        // DCHECK_EQ(ObjectFields::MaybePointers, Map::object_fields_from(map->visitor_id()));
        Self::evacuate_object_default::<_, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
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
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult
    where
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
        THeapObjectSlot: Deref,
    {
        // DCHECK(String::is_in_place_internalizable(map->instance_type()));
        // DCHECK_EQ(object_fields, Map::object_fields_from(map->visitor_id()));
        if (*this).shared_string_table {
            return Self::evacuate_object_default::<_, { PromotionHeapChoice::PromoteIntoSharedHeap as u32 }>(
                this,
                map,
                slot,
                object.base,
                object_size,
                object_fields,
            );
        }
        Self::evacuate_object_default::<_, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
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
        THeapObjectSlot: Deref + Store,
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
    {
        let size = HeapObject::safe_size_from_map(source.arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.arrow());
        match visitor_id {
            VisitorId::VisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                // DCHECK(!(*slot).IsWeak());
                Self::evacuate_thin_string(this, map, slot, unchecked_cast_heap_object(source), size)
            }
            VisitorId::VisitShortcutCandidate => Self::evacuate_object_default::<
                _,
                { PromotionHeapChoice::PromoteIntoLocalHeap as u32 },
            >(
                this, map, slot, source, size, Map::object_fields_from(visitor_id)
            ),
            // DCHECK(String::is_in_place_internalizable(map->instance_type()));
            VisitorId::VisitSeqOneByteString | VisitorId::VisitSeqTwoByteString => {
                Self::evacuate_in_place_internalizable_string(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object(source),
                    size,
                    Map::object_fields_from(VisitorId::VisitSeqOneByteString),
                )
            }
            _ => Self::evacuate_object_default::<_, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
                this,
                map,
                slot,
                source,
                size,
                Map::object_fields_from(visitor_id),
            ),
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
        THeapObjectSlot: Deref + Store + ToHeapObject,
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
    {
        let size = HeapObject::safe_size_from_map(source.arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.arrow());
        match visitor_id {
            VisitorId::VisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                // DCHECK(!(*slot).IsWeak());
                Self::evacuate_thin_string(this, map, slot, unchecked_cast_heap_object(source), size)
            }
            VisitorId::VisitShortcutCandidate => {
                // DCHECK(!(*slot).IsWeak());
                // At the moment we don't allow weak pointers to cons strings.
                Self::evacuate_shortcut_candidate(this, map, slot, unchecked_cast_heap_object(source), size)
            }
            // DCHECK(String::is_in_place_internalizable(map->instance_type()));
            VisitorId::VisitSeqOneByteString | VisitorId::VisitSeqTwoByteString => {
                Self::evacuate_in_place_internalizable_string(
                    this,
                    map,
                    slot,
                    unchecked_cast_heap_object(source),
                    size,
                    Map::object_fields_from(VisitorId::VisitSeqOneByteString),
                )
            }
            _ => Self::evacuate_object_default::<_, { PromotionHeapChoice::PromoteIntoLocalHeap as u32 }>(
                this,
                map,
                slot,
                source,
                size,
                Map::object_fields_from(visitor_id),
            ),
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
        THeapObjectSlot: Deref + Store,
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
    {
        // DCHECK(Heap::in_from_page(object));
        // Check whether object was already successfully forwarded by the CAS in
        // migrate_object. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.is_forwarding_address() {
            let dest = first_word.to_forwarding_address(object);
            // DCHECK_IMPLIES(HeapLayout::is_self_forwarded(object, first_word), dest == object);
            if dest.base.eq(object.base) {
                let metadata = MemoryChunk::metadata_with_isolate_mut(
                    MemoryChunk::from_heap_object_heap_object(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    SlotCallbackResult::REMOVE_SLOT
                } else {
                    SlotCallbackResult::KEEP_SLOT
                };
            }
            update_heap_object_reference_slot(p, dest);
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
        Self::evacuate_object(this, p, map, object)
    }

    #[inline]
    pub unsafe fn scavenge_object<THeapObjectSlot: Copy>(
        this: *mut Self,
        p: THeapObjectSlot,
        object: TaggedHeapObject,
    ) -> SlotCallbackResult
    where
        THeapObjectSlot: Deref + Store + ToHeapObject,
        Self: TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot> + TryMigrateObject<THeapObjectSlot>,
    {
        // DCHECK(Heap::in_from_page(object));
        // Check whether object was already successfully forwarded by the CAS in
        // migrate_object. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.is_forwarding_address() {
            let dest = first_word.to_forwarding_address(object);
            // DCHECK_IMPLIES(HeapLayout::is_self_forwarded(object, first_word), dest == object);
            if dest.base.eq(object.base) {
                let metadata = MemoryChunk::metadata_with_isolate_mut(
                    MemoryChunk::from_heap_object_heap_object(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    SlotCallbackResult::REMOVE_SLOT
                } else {
                    SlotCallbackResult::KEEP_SLOT
                };
            }
            update_heap_object_reference_slot(p, dest);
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
        Self::evacuate_object_yes(this, p, map, object)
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
            WorklistLocal::push(&raw mut (*this).local_js_weak_refs_list, js_weak_ref);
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
            WorklistLocal::push(&raw mut (*this).local_weak_cells_list, weak_cell);
        }
    }
}

impl TryMigrateObject<CompressedHeapObjectSlot> for Scavenger {
    #[inline(always)]
    unsafe fn try_migrate_object(
        this: *mut Self,
        map: Tagged<Map>,
        slot: CompressedHeapObjectSlot,
        source: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: impl Fn(TaggedHeapObject) + Copy,
    ) -> bool {
        Scavenger::try_migrate_object(this, map, slot, source, object_size, space, on_success)
    }
}

impl TryMigrateObject<FullHeapObjectSlot> for Scavenger {
    #[inline(always)]
    unsafe fn try_migrate_object(
        this: *mut Self,
        map: Tagged<Map>,
        slot: FullHeapObjectSlot,
        source: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: impl Fn(TaggedHeapObject) + Copy,
    ) -> bool {
        Scavenger::try_migrate_object_full_heap_object_slot(this, map, slot, source, object_size, space, on_success)
    }
}

pub trait TryMigrateObject<THeapObjectSlot>: Sized {
    unsafe fn try_migrate_object(
        this: *mut Scavenger,
        map: Tagged<Map>,
        slot: THeapObjectSlot,
        source: TaggedHeapObject,
        object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: impl Fn(TaggedHeapObject) + Copy,
    ) -> bool;
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn handle_large_object(
        this: *mut Self,
        map: Tagged<Map>,
        object: TaggedHeapObject,
        mut object_size: SafeHeapObjectSize,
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
        rt::dcheck!(matches!(
            BasePage::owner_identity(
                MutablePage::from_heap_object(Heap::isolate((*this).heap), object) as *const BasePage
            ),
            AllocationSpace::NEW_LO_SPACE
        ));
        if HeapObject::relaxed_compare_and_swap_map_word_forwarded(object.arrow(), MapWord::from_map(map), object) {
            UnorderedMapMap::insert_move(
                &raw mut (*this).local_surviving_new_large_objects,
                &mut pair::with_u1(object, map),
            );
            (*this).promoted_size =
                (*this).promoted_size.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut object_size) as usize);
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
        if V8_FLAGS.scavenger_chaos_mode.to_value() {
            // DCHECK(rng.has_value());
            // DCHECK_LE(v8_flags.scavenger_chaos_mode_threshold, 100u);
            return V8_FLAGS.scavenger_chaos_mode_threshold.to_value()
                > RandomNumberGenerator::next_int_with_max(optional::arrow_mut(&raw mut (*this).rng), 100) as u32;
        }
        SemiSpaceNewSpace::should_be_promoted(Heap::semi_space_new_space((*this).heap), object_address)
    }
}

pub unsafe fn remembered_set_entry_needed<THeapObjectSlot: Copy>(
    heap: *mut Heap,
    slot: THeapObjectSlot,
) -> SlotCallbackResult
where
    THeapObjectSlot: Deref,
{
    let mut heap_object = TaggedHeapObject::new();
    <THeapObjectSlot as Deref>::deref(slot).base.get_heap_object_with_result_weak(&raw mut heap_object);
    // DCHECK(is_heap_object);
    // DCHECK(!HeapLayout::in_any_large_space(heap_object));
    let should_keep_slot = Heap::in_to_page_heap_object(heap_object)
        || (Heap::in_from_page_heap_object(heap_object)
            && !BasePage::will_be_promoted(BasePage::from_heap_object_isolate(Heap::isolate(heap), heap_object)));
    if should_keep_slot { SlotCallbackResult::KEEP_SLOT } else { SlotCallbackResult::REMOVE_SLOT }
}

pub trait Deref: Sized {
    unsafe fn deref(
        this: Self,
    ) -> TaggedUnion<HeapObjectReference, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>;
}

pub trait ToHeapObject: Sized {
    unsafe fn to_heap_object(this: Self) -> TaggedHeapObject;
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
            let heap_object = object.base.get_heap_object_weak();
            let result = Self::scavenge_object(this, CompressedHeapObjectSlot::with_slot(slot.base), heap_object);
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

    #[inline]
    pub unsafe fn check_and_scavenge_object_full_maybe_object_slot(
        this: *mut Self,
        heap: *mut Heap,
        slot: FullMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object = slot.deref();
        if Heap::in_from_page_maybe_object(object) {
            let heap_object = object.base.get_heap_object_weak();
            let result = Self::scavenge_object(this, FullHeapObjectSlot::from_slot_base(slot.base), heap_object);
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
    pub unsafe fn should_record_weak_object_old(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        // DCHECK(should_handle_weak_objects_weakly());
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(slot.load());
        // DCHECK_NE(NULL_ADDRESS, object.ptr());
        if !HeapLayout::in_young_generation_heap_object(object) {
            return false;
        }
        // DCHECK(Heap::in_from_page(object));
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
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
            add_to_remembered_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>((*this).heap, host, slot.base.address());
        }
        false
    }

    #[inline(always)]
    pub unsafe fn should_record_weak_object_young(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        // DCHECK(should_handle_weak_objects_weakly());
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(slot.load());
        // DCHECK_NE(NULL_ADDRESS, object.ptr());
        if !HeapLayout::in_young_generation_heap_object(object) {
            return false;
        }
        // DCHECK(Heap::in_from_page(object));
        let map_word = HeapObject::map_word(object.arrow(), RELAXED_LOAD);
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

rt::forward!(Scavenger as ShouldRecordWeakObject<{ ObjectAge::Old as i32 }>: should_record_weak_object(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool = Self::should_record_weak_object_old);
rt::forward!(Scavenger as ShouldRecordWeakObject<{ ObjectAge::Young as i32 }>: should_record_weak_object(this: *mut Self, host: TaggedHeapObject, slot: CompressedObjectSlot) -> bool = Self::should_record_weak_object_young);

pub trait ShouldRecordWeakObject<const AGE: i32>: Sized {
    unsafe fn should_record_weak_object(
        this: *mut Scavenger,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
    ) -> bool;
}

impl Scavenger {
    pub unsafe fn remember_promoted_ephemeron(this: *mut Self, mut table: Tagged<EphemeronHashTable>, index: i32) {
        let indices = UnorderedMapI32FlatHashSet::emplace_move_ref(
            &raw mut (*this).local_ephemeron_remembered_set,
            &raw mut table,
            &mut rt::scoped(FlatHashSetI32Allocator::new()).0,
        );
        raw_hash_set_2::<FlatHashSetPolicy<i32>>::insert(
            &raw mut (*indices.first.arrow()).second as *mut raw_hash_set_2<FlatHashSetPolicy<i32>>,
            index,
        );
    }

    /// Entry point for scavenging an old generation page. For scavenging single
    /// objects see RootScavengingVisitor and ScavengerCopiedObjectVisitor below.
    pub unsafe fn scavenge_page(this: *mut Self, page: *mut MutablePage) {
        let record_old_to_shared_slots = Isolate::has_shared_space(Heap::isolate((*this).heap));
        let chunk = BasePage::chunk_mut(page as *mut BasePage);
        if !MutablePage::slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(page).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_and_track_empty_buckets(
                page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    let result = Self::check_and_scavenge_object_compressed_maybe_object_slot(this, (*this).heap, slot);
                    // A new space string might have been promoted into the shared heap
                    // during GC.
                    // DCHECK_IMPLIES(IsObjectInSlotShared(slot), result == REMOVE_SLOT);
                    if matches!(result, SlotCallbackResult::REMOVE_SLOT) && record_old_to_shared_slots {
                        Self::check_old_to_new_slot_for_shared_untyped(this, chunk, page, slot);
                    }
                    result
                },
                &raw mut (*this).local_empty_chunks,
            );
        }
        if BasePage::is_executable(page as *const BasePage) {
            rt::scoped!(VectorHeapObjectTagged, slot_updates = VectorHeapObjectTagged::new());
            // The code running write access to executable memory poses CFI attack
            // surface and needs to be kept to a minimum. So we do the iteration in
            // two rounds. First we iterate the slots and scavenge objects and in the
            // second round with write access, we only perform the pointer updates.
            let typed_slot_count = RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::iterate_typed(page, {
                let slot_updates = &raw mut slot_updates;
                move |slot_type: SlotType, slot_address: usize| -> SlotCallbackResult {
                    let old_target = UpdateTypedSlotHelper::get_target_object((*this).heap, slot_type, slot_address);
                    let mut new_target = old_target;
                    let slot = FullMaybeObjectSlot::from_tagged_impl(
                        &raw mut new_target as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
                    );
                    let result = Self::check_and_scavenge_object_full_maybe_object_slot(this, Self::heap(this), slot);
                    // DCHECK_IMPLIES(IsObjectInSlotShared(slot), result == REMOVE_SLOT);
                    if matches!(result, SlotCallbackResult::REMOVE_SLOT) && record_old_to_shared_slots {
                        Self::check_old_to_new_slot_for_shared_typed(
                            this,
                            chunk,
                            page,
                            slot_type,
                            slot_address,
                            slot.deref(),
                        );
                    }
                    if new_target.base.ne(old_target.base) {
                        VectorHeapObjectTagged::emplace_back_with_3_args_2::<
                            *mut TaggedHeapObject,
                            *mut SlotType,
                            *mut usize,
                            _,
                            _,
                            _,
                        >(slot_updates, new_target, slot_type, slot_address);
                    }
                    result
                }
            });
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
                VectorHeapObjectTagged::begin_mut(&raw mut slot_updates).__i,
                VectorHeapObjectTagged::end_mut(&raw mut slot_updates).__i,
            ) {
                let mut new_target = *get_mut_0(slot_update);
                let slot_type = *get_mut_1(slot_update);
                let slot_address = *get_mut_2_2(slot_update);
                let mut jit_allocation = rt::room!(WritableJitAllocation);
                WritableJitPage::lookup_allocation_containing(&raw mut jit_allocation, jit_page, slot_address);
                let _jit_allocation = rt::guard(&raw mut jit_allocation);
                UpdateTypedSlotHelper::update_typed_slot(
                    &raw mut jit_allocation,
                    (*this).heap,
                    slot_type,
                    slot_address,
                    move |slot: FullMaybeObjectSlot| -> SlotCallbackResult {
                        slot.store(TaggedUnion::<
                            MaybeObject,
                            TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>,
                        >::from_tagged_heap_object(new_target));
                        SlotCallbackResult::KEEP_SLOT
                    },
                );
            }
            // DCHECK_NULL(page->typed_slot_set<OLD_TO_NEW>());
        }
        if !MutablePage::slot_set::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>(page).is_null() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::iterate_and_track_empty_buckets(
                page,
                move |slot: CompressedMaybeObjectSlot| -> SlotCallbackResult {
                    let result = Self::check_and_scavenge_object_compressed_maybe_object_slot(this, (*this).heap, slot);
                    // A new space string might have been promoted into the shared heap
                    // during GC.
                    // DCHECK_IMPLIES(IsObjectInSlotShared(slot), result == REMOVE_SLOT);
                    if matches!(result, SlotCallbackResult::REMOVE_SLOT) && record_old_to_shared_slots {
                        Self::check_old_to_new_slot_for_shared_untyped(this, chunk, page, slot);
                    }
                    result
                },
                &raw mut (*this).local_empty_chunks,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
                HeapVisitor::<ScavengerCopiedObjectVisitor>::visit_map_with_object_size_safe_heap_object_size(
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
                    if !WorklistLocal::is_global_empty(&raw const (*this).local_copied_list) {
                        JobDelegate::notify_concurrency_increase(delegate);
                    }
                }
            }
            while WorklistLocal::<ScavengedObjectListEntry, 256>::pop_scavenged_object_list_entry(
                &raw mut (*this).local_promoted_list,
                &raw mut entry,
            ) {
                HeapVisitor::<ScavengerPromotedObjectVisitor>::visit_map_with_object_size_safe_heap_object_size(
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
                    if !WorklistLocal::is_global_empty(&raw const (*this).local_promoted_list) {
                        JobDelegate::notify_concurrency_increase(delegate);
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
        surviving_new_large_objects: *mut vector<UnorderedMapMap, allocator<UnorderedMapMap>>,
    ) {
        let mut begin = UnorderedMapI32FlatHashSet::begin_mut(&raw mut (*this).local_ephemeron_remembered_set);
        let end = UnorderedMapI32FlatHashSet::end_mut(&raw mut (*this).local_ephemeron_remembered_set);
        while !eq(begin, end) {
            let it = begin.deref() as *const pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>;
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
            __hash_map_iterator::inc(&raw mut begin);
        }
        Heap::increment_new_space_surviving_object_size(Self::heap(this), (*this).copied_size);
        Heap::increment_promoted_objects_size(Self::heap(this), (*this).promoted_size);
        vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::emplace_back_heap_object_unordered_map(
            surviving_new_large_objects,
            &raw mut (*this).local_surviving_new_large_objects,
        );
        EvacuationAllocator::finalize(&raw mut (*this).allocator);
        WorklistLocal::publish(&raw mut (*this).local_empty_chunks);
        WorklistLocal::publish(&raw mut (*this).local_ephemeron_table_list);
        WorklistLocal::publish(&raw mut (*this).local_js_weak_refs_list);
        WorklistLocal::publish(&raw mut (*this).local_weak_cells_list);
    }

    pub unsafe fn publish(this: *mut Self) {
        WorklistLocal::publish(&raw mut (*this).local_copied_list);
        WorklistLocal::publish(&raw mut (*this).local_promoted_list);
    }

    pub unsafe fn add_ephemeron_hash_table(this: *mut Self, table: Tagged<EphemeronHashTable>) {
        WorklistLocal::push(&raw mut (*this).local_ephemeron_table_list, table);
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
        if object.base.get_heap_object_with_result_weak(&raw mut heap_object)
            && HeapLayout::in_writable_shared_space(heap_object)
        {
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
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
        new_target: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut heap_object = TaggedHeapObject::new();
        if new_target.base.get_heap_object_with_result_weak(&raw mut heap_object)
            && HeapLayout::in_writable_shared_space(heap_object)
        {
            let offset = MemoryChunk::offset(chunk, slot_address);
            rt::dcheck!(offset < TypedSlots::MAX_OFFSET as usize);
            let _guard = rt::scoped(MutexGuard::from_mutex(MutablePage::mutex(page)));
            RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed(page, slot_type, offset as u32);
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
        rt::dcheck!(BasePage::contains(metadata as *const BasePage, HeapObject::address(object.arrow())));
        rt::dcheck!(map_word.eq(HeapObject::map_word(object.arrow(), RELAXED_LOAD)));
        let map = map_word.to_map();
        let object_size = HeapObject::safe_size_from_map(object.arrow(), map);
        HeapObject::set_map_word_forwarded(object.arrow(), object, RELAXED_STORE);
        rt::dcheck!(HeapObject::map_word(object.arrow(), RELAXED_LOAD).is_forwarding_address());
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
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
        mut object_size: SafeHeapObjectSize,
    ) {
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
        rt::dcheck!(!BasePage::will_be_promoted(BasePage::from_heap_object_isolate(
            Heap::isolate((*this).heap),
            object
        )));
        // DCHECK_EQ(object_size.value(), object->safe_size_from_map(map).value());
        WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
            &raw mut (*this).local_copied_list,
            ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).copied_size =
            (*this).copied_size.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut object_size) as usize);
    }

    pub unsafe fn push_pinned_promoted_object(
        this: *mut Self,
        object: TaggedHeapObject,
        map: Tagged<Map>,
        mut object_size: SafeHeapObjectSize,
    ) {
        rt::dcheck!(HeapLayout::is_self_forwarded(object));
        rt::dcheck!(BasePage::will_be_promoted(BasePage::from_heap_object_isolate(
            Heap::isolate((*this).heap),
            object
        )));
        // DCHECK_EQ(object_size.value(), object->safe_size_from_map(map).value());
        WorklistLocal::<ScavengedObjectListEntry, 256>::push_scavenged_object_list_entry(
            &raw mut (*this).local_promoted_list,
            ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).promoted_size =
            (*this).promoted_size.wrapping_add(*SafeHeapObjectSize::value_mut(&raw mut object_size) as usize);
    }
}

impl RootScavengeVisitor {
    pub unsafe fn visit_root_pointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        // DCHECK(!HasWeakHeapObjectTag(*p));
        // DCHECK(!MapWord::IsPacked((*p).ptr()));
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
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }

    pub unsafe fn scavenge_pointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.deref();
        // DCHECK(!HasWeakHeapObjectTag(object));
        // DCHECK(!MapWord::IsPacked(object.ptr()));
        if HeapLayout::in_young_generation(object) {
            Scavenger::scavenge_object(
                (*this).scavenger,
                FullHeapObjectSlot::from_slot_base(p.base),
                cast::<HeapObject, Object, _, _>(object),
            );
        }
    }

    pub unsafe fn construct(this: *mut Self, scavenger: *mut Scavenger) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = rt::table!(ROOT_SCAVENGE_VISITOR_VTABLE);
        (*this).scavenger = scavenger;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Scavenger::publish((*this).scavenger);
        RootVisitor::destroy(this as *mut RootVisitor);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/scavenger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
