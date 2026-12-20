// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-heap-inl.h, src/heap/read-only-heap.cc, src/heap/read-only-heap.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_platform::PageAllocatorVtable;
use crate::include::v8_statistics::SharedMemoryStatistics;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::UniquePtrReadOnlyHeap;
use crate::lib::vector::VectorReadOnlyPage;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check, cmp_eq_impl_usize_2, v8_fatal};
use crate::src::base::memcopy::mem_copy;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{CompleteSweepingReason, Heap, SweepingForcedFinalizationMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, ReadOnlyPage, ReadOnlySpace};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::hole::Hole;
use crate::src::objects::oddball_predicates::is_wasm_null_heap_object;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::{EarlyReadOnlyRoots, ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::snapshot::read_only_deserializer::ReadOnlyDeserializer;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::trap_handler::handler_outside::{register_covered_memory, unregister_covered_memory};
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_objects::WasmNull;

/// This class transparently manages read-only space, roots and cache creation
/// and destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeap {
    pub roots_init_complete: bool,
    pub read_only_space: *mut ReadOnlySpace,
    pub wasm_null: usize,
    pub read_only_roots: [usize; ReadOnlyHeap::ENTRIES_COUNT],
    pub read_only_builtins: [usize; crate::builtin_definitions::COUNT as usize],
}

impl ReadOnlyHeap {
    pub const ENTRIES_COUNT: usize = RootIndex::ReadOnlyRootsCount as usize;

    #[inline]
    pub unsafe fn read_only_space(this: *const Self) -> *mut ReadOnlySpace { (*this).read_only_space }

    #[inline]
    pub unsafe fn roots_init_complete(this: *const Self) -> bool { (*this).roots_init_complete }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkipFreeSpaceOrFiller {
    Yes,
    No,
}

/// This class enables iterating over all read-only heap objects on a
/// ReadOnlyPage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPageObjectIterator {
    pub page: *const ReadOnlyPage,
    pub current_addr: usize,
    pub skip_free_space_or_filler: SkipFreeSpaceOrFiller,
}

/// This class enables iterating over all read-only heap objects in the
/// ReadOnlyHeap/ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapObjectIterator {
    pub ro_space: *const ReadOnlySpace,
    pub current_page: __wrap_iter<*const *mut ReadOnlyPage>,
    pub page_iterator: ReadOnlyPageObjectIterator,
}

impl ReadOnlyHeap {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn early_get_read_only_roots(object: TaggedHeapObject) -> EarlyReadOnlyRoots {
        let shared_ro_heap = IsolateGroup::shared_read_only_heap(IsolateGroup::current());
        if !shared_ro_heap.is_null() && Self::roots_init_complete(shared_ro_heap) {
            return EarlyReadOnlyRoots::new(ReadOnlyRoots::new(
                &raw mut (*shared_ro_heap).read_only_roots as *mut usize,
            ));
        }
        EarlyReadOnlyRoots::new(ReadOnlyRoots::from_isolate(Isolate::Current()))
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).wasm_null != NULL_ADDRESS {
            unregister_covered_memory((*this).wasm_null, WasmNull::SIZE as usize);
        }
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ReadOnlyHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ReadOnlyHeap::destroy(this) }
}

impl ReadOnlyHeap {
    /// If necessary creates read-only heap and initializes its artifacts (if the
    /// deserializer is provided). Then attaches the read-only heap to the isolate.
    /// If the deserializer is not provided, then the read-only heap will be only
    /// finish initializing when initial heap object creation in the Isolate is
    /// completed, which is signalled by calling on_create_heap_objects_complete.
    /// A lock will be held until that method is called.
    /// TODO(v8:7464): Ideally we'd create this without needing a heap.
    pub unsafe fn set_up(isolate: *mut Isolate, read_only_snapshot_data: *mut SnapshotData, can_rehash: bool) {
        let group = Isolate::isolate_group(isolate);
        if !read_only_snapshot_data.is_null() {
            let mut read_only_heap_created = false;
            let mut artifacts = IsolateGroup::read_only_artifacts(group);
            if artifacts.is_null() {
                artifacts = IsolateGroup::initialize_read_only_artifacts(group);
                ReadOnlyArtifacts::initialize_checksum(artifacts, read_only_snapshot_data);
                Self::create_initial_heap_for_bootstrapping(isolate, artifacts);
                Self::deserialize_into_isolate(
                    ReadOnlyArtifacts::read_only_heap(artifacts),
                    isolate,
                    read_only_snapshot_data,
                    can_rehash,
                );
                Self::decommit_guard_regions(ReadOnlyArtifacts::read_only_heap(artifacts), isolate);
                ReadOnlyArtifacts::set_initial_next_unique_sfi_id(artifacts, Isolate::next_unique_sfi_id(isolate));
                read_only_heap_created = true;
            } else {
                Isolate::set_up_from_read_only_artifacts(isolate, artifacts);
                ExternalPointerTable::set_up_from_read_only_artifacts(
                    Isolate::external_pointer_table(isolate),
                    Heap::read_only_external_pointer_space(Isolate::heap(isolate)),
                    artifacts,
                );
                TrustedPointerTable::set_up_from_read_only_artifacts(
                    Isolate::trusted_pointer_table(isolate),
                    Heap::read_only_trusted_pointer_space(Isolate::heap(isolate)),
                    artifacts,
                );
                Self::initialize_isolate_roots_and_builtins(ReadOnlyArtifacts::read_only_heap(artifacts), isolate);
            }
            ReadOnlyArtifacts::verify_checksum(artifacts, read_only_snapshot_data, read_only_heap_created);
        } else {
            // This path should only be taken in mksnapshot, should only be run once
            // before tearing down the Isolate that holds this ReadOnlyArtifacts and
            // is not thread-safe.
            let mut artifacts = IsolateGroup::read_only_artifacts(group);
            check!(artifacts.is_null(), c"!artifacts");
            artifacts = IsolateGroup::initialize_read_only_artifacts(group);
            Self::create_initial_heap_for_bootstrapping(isolate, artifacts);
            // Ensure the first read-only page ends up first in the cage.
            ReadOnlySpace::ensure_page(Self::read_only_space(ReadOnlyArtifacts::read_only_heap(artifacts)));
            ReadOnlyArtifacts::verify_checksum(artifacts, read_only_snapshot_data, true);
        }
    }

    /// Runs the read-only deserializer and calls init_from_isolate to complete
    /// read-only heap initialization.
    pub unsafe fn deserialize_into_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        read_only_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) {
        rt::object!(des = ReadOnlyDeserializer::construct(isolate, read_only_snapshot_data, can_rehash));
        ReadOnlyDeserializer::deserialize_into_isolate(des);
        Self::on_create_roots_complete(this, isolate);
        if (*V8_FLAGS.p()).extensible_ro_snapshot.to_bool() && Isolate::serializer_enabled(isolate) {
            // If this isolate will be serialized, leave RO space unfinalized and
            // allocatable s.t. it can be extended (e.g. by future Context::New calls).
            // We reach this scenario when creating custom snapshots - these initially
            // create the isolate from the default V8 snapshot, create new customized
            // contexts, and finally reserialize.
        } else {
            Self::init_from_isolate(this, isolate);
        }
    }

    /// Decommits the payloads of WasmNull and the holes so that any access to
    /// them faults. The pages are shared by all isolates of the group, so this
    /// only needs to happen once per read-only heap.
    pub unsafe fn decommit_guard_regions(this: *mut Self, isolate: *mut Isolate) {
        // Protect wasm null.
        let object = Isolate::page_allocator(isolate);
        if !((**(object as *const *const PageAllocatorVtable)).decommit_pages)(
            object,
            HeapObject::address(
                FactoryBase::<Factory>::wasm_null(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .arrow()
                    .arrow() as *const HeapObject,
            ) as *mut rt::c_void,
            WasmNull::SIZE as usize,
        ) {
            V8::fatal_process_out_of_memory(isolate, c"decommitting WasmNull payload".as_ptr(), NO_OOM_DETAILS.p());
        }
        if (*V8_FLAGS.p()).unmap_holes.to_bool() {
            let object_2 = Isolate::page_allocator(isolate);
            if !((**(object_2 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_2,
                &raw mut (*(FactoryBase::<Factory>::the_hole_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TheHole payload".as_ptr(), NO_OOM_DETAILS.p());
            }
            let object_3 = Isolate::page_allocator(isolate);
            if !((**(object_3 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_3,
                &raw mut (*(FactoryBase::<Factory>::property_cell_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting PropertyCellHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_4 = Isolate::page_allocator(isolate);
            if !((**(object_4 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_4,
                &raw mut (*(FactoryBase::<Factory>::hash_table_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting HashTableHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_5 = Isolate::page_allocator(isolate);
            if !((**(object_5 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_5,
                &raw mut (*(FactoryBase::<Factory>::promise_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting PromiseHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_6 = Isolate::page_allocator(isolate);
            if !((**(object_6 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_6,
                &raw mut (*(FactoryBase::<Factory>::tdz_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TdzHole payload".as_ptr(), NO_OOM_DETAILS.p());
            }
            let object_7 = Isolate::page_allocator(isolate);
            if !((**(object_7 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_7,
                &raw mut (*(FactoryBase::<Factory>::exception::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting ExceptionHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_8 = Isolate::page_allocator(isolate);
            if !((**(object_8 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_8,
                &raw mut (*(FactoryBase::<Factory>::termination_exception::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting TerminationException payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_9 = Isolate::page_allocator(isolate);
            if !((**(object_9 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_9,
                &raw mut (*(FactoryBase::<Factory>::uninitialized_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting UninitializedHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_10 = Isolate::page_allocator(isolate);
            if !((**(object_10 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_10,
                &raw mut (*(FactoryBase::<Factory>::arguments_marker::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting ArgumentsMarker payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_11 = Isolate::page_allocator(isolate);
            if !((**(object_11 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_11,
                &raw mut (*(FactoryBase::<Factory>::optimized_out::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting OptimizedOut payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_12 = Isolate::page_allocator(isolate);
            if !((**(object_12 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_12,
                &raw mut (*(FactoryBase::<Factory>::stale_register::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting StaleRegister payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_13 = Isolate::page_allocator(isolate);
            if !((**(object_13 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_13,
                &raw mut (*(FactoryBase::<Factory>::self_reference_marker::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting SelfReferenceMarker payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_14 = Isolate::page_allocator(isolate);
            if !((**(object_14 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_14,
                &raw mut (*(FactoryBase::<Factory>::basic_block_counters_marker::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting BasicBlockCountersMarker payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
    }

    /// Indicates that all objects reachable by the read only roots table have been
    /// set up.
    pub unsafe fn on_create_roots_complete(this: *mut Self, isolate: *mut Isolate) {
        Self::initialize_from_isolate_roots(this, isolate);
        (*this).roots_init_complete = true;
    }

    pub unsafe fn on_create_heap_objects_complete(this: *mut Self, isolate: *mut Isolate) {
        // init_from_isolate mutates MemoryChunk flags which would race with any
        // concurrently-running sweeper tasks. Ensure that sweeping has been
        // completed, i.e. no sweeper tasks are currently running.
        Heap::ensure_sweeping_completed(
            Isolate::heap(isolate),
            SweepingForcedFinalizationMode::V8Only,
            CompleteSweepingReason::ReadOnly,
        );
        // Fix the free space maps, for free spaces that were created before the map
        // existed.
        ReadOnlySpace::repair_free_spaces_before_serialization(Self::read_only_space(this));
        Self::init_from_isolate(this, isolate);
    }

    /// Creates a new read-only heap and attaches it to the provided isolate. Only
    /// used the first time when creating a ReadOnlyHeap for sharing.
    pub unsafe fn create_initial_heap_for_bootstrapping(isolate: *mut Isolate, artifacts: *mut ReadOnlyArtifacts) {
        let ro_space = Malloced::operator_new(size_of::<ReadOnlySpace>()) as *mut ReadOnlySpace;
        ReadOnlySpace::construct(ro_space, Isolate::heap(isolate));
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, ro_space);
        rt::scoped!(UniquePtrReadOnlyHeap, shared_ro_heap = UniquePtrReadOnlyHeap::with_p(p));
        IsolateGroup::set_shared_read_only_heap(Isolate::isolate_group(isolate), shared_ro_heap.get());
        ReadOnlyArtifacts::set_read_only_heap(artifacts, UniquePtrReadOnlyHeap::new_move(&raw mut shared_ro_heap));
        Isolate::set_up_from_read_only_artifacts(isolate, artifacts);
    }

    pub unsafe fn initialize_isolate_roots_and_builtins(this: *mut Self, isolate: *mut Isolate) {
        let isolate_ro_roots =
            RootsTable::read_only_roots_begin(Isolate::roots_table(isolate)).base.location() as *mut rt::c_void;
        mem_copy(
            isolate_ro_roots,
            &raw mut (*this).read_only_roots as *const rt::c_void,
            Self::ENTRIES_COUNT * size_of::<usize>(),
        );
        if Builtins::kCodeObjectsAreInROSpace {
            mem_copy(
                Isolate::builtin_table(isolate) as *mut rt::c_void,
                &raw mut (*this).read_only_builtins as *const rt::c_void,
                crate::builtin_definitions::COUNT as usize * size_of::<usize>(),
            );
            Builtins::MarkInitialized(Isolate::builtins(isolate));
        }
    }

    pub unsafe fn initialize_from_isolate_roots(this: *mut Self, isolate: *mut Isolate) {
        let isolate_ro_roots =
            RootsTable::read_only_roots_begin(Isolate::roots_table(isolate)).base.location() as *mut rt::c_void;
        mem_copy(
            &raw mut (*this).read_only_roots as *mut rt::c_void,
            isolate_ro_roots,
            Self::ENTRIES_COUNT * size_of::<usize>(),
        );
    }

    /// Initializes read-only heap from an already set-up isolate, copying
    /// read-only roots from the isolate. This then seals the space off from
    /// further writes, marks it as read-only and detaches it from the heap
    /// (unless sharing is disabled).
    pub unsafe fn init_from_isolate(this: *mut Self, isolate: *mut Isolate) {
        if Builtins::kCodeObjectsAreInROSpace {
            // Builtins are copied here rather than in initialize_from_isolate_roots
            // because in mksnapshot they are compiled and promoted to RO space after
            // on_create_roots_complete.
            mem_copy(
                &raw mut (*this).read_only_builtins as *mut rt::c_void,
                Isolate::builtin_table(isolate) as *const rt::c_void,
                crate::builtin_definitions::COUNT as usize * size_of::<usize>(),
            );
        }
        ReadOnlySpace::shrink_pages((*this).read_only_space);
        if is_trap_handler_enabled() {
            let _cmp = cmp_eq_impl_usize_2((*this).wasm_null, NULL_ADDRESS);
            rt::check!(_cmp, v8_fatal, c"wasm_null_ == kNullAddress");
            (*this).wasm_null = HeapObject::address(
                FactoryBase::<Factory>::wasm_null(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .arrow()
                    .arrow() as *const HeapObject,
            );
            check!(
                register_covered_memory((*this).wasm_null, WasmNull::SIZE as usize),
                c"trap_handler::RegisterCoveredMemory(wasm_null_, WasmNull::kSize)"
            );
        }
        let artifacts = IsolateGroup::read_only_artifacts(Isolate::isolate_group(isolate));
        ReadOnlySpace::detach_pages_and_add_to_artifacts(Self::read_only_space(this), artifacts);
        ReadOnlyArtifacts::reinstall_read_only_space(artifacts, isolate);
        (*this).read_only_space = ReadOnlyArtifacts::shared_read_only_space(artifacts) as *mut ReadOnlySpace;
    }

    pub unsafe fn construct(this: *mut Self, ro_space: *mut ReadOnlySpace) {
        (*this).roots_init_complete = false;
        (*this).read_only_space = ro_space;
        (*this).wasm_null = NULL_ADDRESS;
    }

    /// If the read-only heap is shared, then populate |statistics| with its stats,
    /// otherwise the read-only heap stats are set to 0.
    pub unsafe fn populate_read_only_space_statistics(statistics: *mut SharedMemoryStatistics) {
        (*statistics).read_only_space_size = 0;
        (*statistics).read_only_space_used_size = 0;
        (*statistics).read_only_space_physical_size = 0;
        let artifacts = IsolateGroup::read_only_artifacts(IsolateGroup::current());
        if !artifacts.is_null() {
            let ro_space = ReadOnlyArtifacts::shared_read_only_space(artifacts);
            (*statistics).read_only_space_size = BaseSpace::committed_memory(ro_space as *const BaseSpace);
            (*statistics).read_only_space_used_size = ReadOnlySpace::size(ro_space as *const ReadOnlySpace);
            (*statistics).read_only_space_physical_size =
                ReadOnlySpace::committed_physical_memory(ro_space as *const ReadOnlySpace);
        }
    }

    pub unsafe fn contains(address: usize) -> bool {
        MemoryChunk::in_read_only_space(MemoryChunk::from_address(address))
    }

    pub unsafe fn contains_heap_object(object: TaggedHeapObject) -> bool { Self::contains(object.address()) }

    pub unsafe fn sandbox_safe_contains(object: TaggedHeapObject) -> bool {
        MemoryChunk::sandbox_safe_in_read_only_space(MemoryChunk::from_heap_object_heap_object(object))
    }
}

impl ReadOnlyHeapObjectIterator {
    pub unsafe fn construct(this: *mut Self, ro_heap: *const ReadOnlyHeap) {
        Self::construct_from_read_only_space(this, ReadOnlyHeap::read_only_space(ro_heap));
    }

    pub unsafe fn construct_from_read_only_space(this: *mut Self, ro_space: *const ReadOnlySpace) {
        (*this).ro_space = ro_space;
        (*this).current_page = VectorReadOnlyPage::begin_const(ReadOnlySpace::pages(ro_space));
        ReadOnlyPageObjectIterator::construct(
            &raw mut (*this).page_iterator,
            if eq_wrap_iter_wrap_iter::<*mut ReadOnlyPage>(
                (*this).current_page,
                VectorReadOnlyPage::end_const(ReadOnlySpace::pages(ro_space)),
            ) {
                std::ptr::null_mut::<ReadOnlyPage>()
            } else {
                *(*this).current_page.deref()
            },
            SkipFreeSpaceOrFiller::Yes,
        );
    }

    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        while !eq_wrap_iter_wrap_iter::<*mut ReadOnlyPage>(
            (*this).current_page,
            VectorReadOnlyPage::end_const(ReadOnlySpace::pages((*this).ro_space)),
        ) {
            let obj = ReadOnlyPageObjectIterator::next(&raw mut (*this).page_iterator);
            if !obj.is_null() {
                return obj;
            }
            __wrap_iter::<*const *mut ReadOnlyPage>::inc(&raw mut (*this).current_page);
            if eq_wrap_iter_wrap_iter::<*mut ReadOnlyPage>(
                (*this).current_page,
                VectorReadOnlyPage::end_const(ReadOnlySpace::pages((*this).ro_space)),
            ) {
                return TaggedHeapObject::new();
            }
            ReadOnlyPageObjectIterator::reset(&raw mut (*this).page_iterator, *(*this).current_page.deref());
        }
        TaggedHeapObject::new()
    }
}

impl ReadOnlyPageObjectIterator {
    pub unsafe fn construct(
        this: *mut Self,
        page: *const ReadOnlyPage,
        skip_free_space_or_filler: SkipFreeSpaceOrFiller,
    ) {
        Self::construct_with_current_addr(
            this,
            page,
            if page.is_null() { NULL_ADDRESS } else { ReadOnlyPage::get_area_start(page) },
            skip_free_space_or_filler,
        );
    }

    pub unsafe fn construct_with_current_addr(
        this: *mut Self,
        page: *const ReadOnlyPage,
        current_addr: usize,
        skip_free_space_or_filler: SkipFreeSpaceOrFiller,
    ) {
        (*this).page = page;
        (*this).current_addr = current_addr;
        (*this).skip_free_space_or_filler = skip_free_space_or_filler;
    }

    pub unsafe fn next(this: *mut Self) -> TaggedHeapObject {
        if (*this).page.is_null() {
            return TaggedHeapObject::new();
        }
        let end = ReadOnlyPage::get_area_start((*this).page)
            .wrapping_add(BasePage::area_size((*this).page as *const BasePage));
        loop {
            if (*this).current_addr == end {
                return TaggedHeapObject::new();
            }
            let object = HeapObject::from_address((*this).current_addr);
            if is_wasm_null_heap_object(object) {
                (*this).current_addr = (*this).current_addr.wrapping_add(WasmNull::SIZE as usize);
                return object;
            }
            let object_size =
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut HeapObject::safe_size(object.arrow()));
            (*this).current_addr = (*this).current_addr.wrapping_add(object_size as usize);
            if matches!((*this).skip_free_space_or_filler, SkipFreeSpaceOrFiller::Yes)
                && is_free_space_or_filler(object)
            {
                continue;
            }
            return object;
        }
    }

    pub unsafe fn reset(this: *mut Self, page: *const ReadOnlyPage) {
        (*this).page = page;
        (*this).current_addr = ReadOnlyPage::get_area_start(page);
    }
}
