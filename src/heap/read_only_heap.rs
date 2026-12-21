// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-heap-inl.h, src/heap/read-only-heap.cc, src/heap/read-only-heap.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_statistics::SharedMemoryStatistics;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::memcopy::mem_copy;
use crate::src::builtins::builtins::Builtins;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{CompleteSweepingReason, SweepingForcedFinalizationMode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, ReadOnlyPage, ReadOnlySpace};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::hole::Hole;
use crate::src::objects::oddball_predicates::is_wasm_null_heap_object;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::{EarlyReadOnlyRoots, ReadOnlyRoots, RootIndex};
use crate::src::snapshot::read_only_deserializer::ReadOnlyDeserializer;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::trap_handler::handler_outside::{register_covered_memory, unregister_covered_memory};
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_objects::WasmNull;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_REGULAR_HEAP_OBJECT_SIZE, src::heap::base_page::BasePage};

/// This class transparently manages read-only space, roots and cache creation
/// and destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeap {
    pub roots_init_complete: bool,
    pub read_only_space: Ptr<ReadOnlySpace>,
    pub wasm_null: usize,
    pub read_only_roots: [usize; ReadOnlyHeap::ENTRIES_COUNT],
    pub read_only_builtins: [usize; crate::builtin_definitions::COUNT as usize],
}

impl ReadOnlyHeap {
    pub const ENTRIES_COUNT: usize = RootIndex::READ_ONLY_ROOTS_COUNT as usize;

    #[inline]
    pub unsafe fn read_only_space(&self) -> Ptr<ReadOnlySpace> { self.read_only_space }

    #[inline]
    pub unsafe fn roots_init_complete(&self) -> bool { self.roots_init_complete }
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
    pub page: Ptr<ReadOnlyPage>,
    pub current_addr: usize,
    pub skip_free_space_or_filler: SkipFreeSpaceOrFiller,
}

/// This class enables iterating over all read-only heap objects in the
/// ReadOnlyHeap/ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapObjectIterator {
    pub ro_space: Ptr<ReadOnlySpace>,
    pub current_page: __wrap_iter<Ptr<Ptr<ReadOnlyPage>>>,
    pub page_iterator: ReadOnlyPageObjectIterator,
}

impl ReadOnlyHeap {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn early_get_read_only_roots(object: TaggedHeapObject) -> EarlyReadOnlyRoots {
        let shared_ro_heap = IsolateGroup::current().shared_read_only_heap();
        if !shared_ro_heap.is_null() && shared_ro_heap.roots_init_complete() {
            return EarlyReadOnlyRoots::new(ReadOnlyRoots::new(shared_ro_heap.read_only_roots.p().cast()));
        }
        EarlyReadOnlyRoots::new(ReadOnlyRoots::from_isolate(Isolate::Current()))
    }

    pub unsafe fn destroy(&self) {
        if self.wasm_null != NULL_ADDRESS {
            unregister_covered_memory(self.wasm_null, WasmNull::SIZE as usize);
        }
    }

    /// If necessary creates read-only heap and initializes its artifacts (if the
    /// deserializer is provided). Then attaches the read-only heap to the isolate.
    /// If the deserializer is not provided, then the read-only heap will be only
    /// finish initializing when initial heap object creation in the Isolate is
    /// completed, which is signalled by calling on_create_heap_objects_complete.
    /// A lock will be held until that method is called.
    /// TODO(v8:7464): Ideally we'd create this without needing a heap.
    pub unsafe fn set_up(isolate: Ptr<Isolate>, read_only_snapshot_data: Ptr<SnapshotData>, can_rehash: bool) {
        rt::dcheck!(!isolate.is_null());
        let group = isolate.isolate_group();
        if !read_only_snapshot_data.is_null() {
            let mut read_only_heap_created = false;
            let mut artifacts = group.read_only_artifacts();
            if artifacts.is_null() {
                artifacts = group.initialize_read_only_artifacts();
                artifacts.initialize_checksum(read_only_snapshot_data);
                Self::create_initial_heap_for_bootstrapping(isolate, artifacts);
                artifacts.read_only_heap().deserialize_into_isolate(isolate, read_only_snapshot_data, can_rehash);
                artifacts.read_only_heap().decommit_guard_regions(isolate);
                artifacts.set_initial_next_unique_sfi_id(isolate.next_unique_sfi_id());
                read_only_heap_created = true;
            } else {
                isolate.set_up_from_read_only_artifacts(artifacts);
                isolate
                    .external_pointer_table()
                    .set_up_from_read_only_artifacts(isolate.heap_mut().read_only_external_pointer_space(), artifacts);
                isolate
                    .trusted_pointer_table()
                    .set_up_from_read_only_artifacts(isolate.heap_mut().read_only_trusted_pointer_space(), artifacts);
                artifacts.read_only_heap().initialize_isolate_roots_and_builtins(isolate);
            }
            artifacts.verify_checksum(read_only_snapshot_data, read_only_heap_created);
        } else {
            // This path should only be taken in mksnapshot, should only be run once
            // before tearing down the Isolate that holds this ReadOnlyArtifacts and
            // is not thread-safe.
            let mut artifacts = group.read_only_artifacts();
            check!(artifacts.is_null(), c"!artifacts");
            artifacts = group.initialize_read_only_artifacts();
            Self::create_initial_heap_for_bootstrapping(isolate, artifacts);
            // Ensure the first read-only page ends up first in the cage.
            artifacts.read_only_heap().read_only_space().ensure_page();
            artifacts.verify_checksum(read_only_snapshot_data, true);
        }
    }

    /// Runs the read-only deserializer and calls init_from_isolate to complete
    /// read-only heap initialization.
    pub unsafe fn deserialize_into_isolate(
        &self,
        isolate: Ptr<Isolate>,
        read_only_snapshot_data: Ptr<SnapshotData>,
        can_rehash: bool,
    ) {
        rt::dcheck!(!read_only_snapshot_data.is_null());
        rt::object!(des = ReadOnlyDeserializer::construct(isolate, read_only_snapshot_data, can_rehash));
        des.deserialize_into_isolate();
        self.on_create_roots_complete(isolate);
        if V8_FLAGS.extensible_ro_snapshot.to_value() && isolate.serializer_enabled() {
            // If this isolate will be serialized, leave RO space unfinalized and
            // allocatable s.t. it can be extended (e.g. by future Context::New calls).
            // We reach this scenario when creating custom snapshots - these initially
            // create the isolate from the default V8 snapshot, create new customized
            // contexts, and finally reserialize.
        } else {
            self.init_from_isolate(isolate);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Decommits the payloads of WasmNull and the holes so that any access to
    /// them faults. The pages are shared by all isolates of the group, so this
    /// only needs to happen once per read-only heap.
    pub unsafe fn decommit_guard_regions(&self, isolate: Ptr<Isolate>) {
        // Protect wasm null.
        if !isolate.page_allocator().decommit_pages(
            Ptr::new(isolate.factory().wasm_null().address() as *mut rt::c_void),
            WasmNull::SIZE as usize,
        ) {
            V8::fatal_process_out_of_memory(isolate, c"decommitting WasmNull payload".p(), NO_OOM_DETAILS.p());
        }
        if V8_FLAGS.unmap_holes.to_value() {
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().the_hole_value().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TheHole payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate.page_allocator().decommit_pages(
                isolate.factory().property_cell_hole_value().payload.p().cast(),
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting PropertyCellHole payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            if !isolate.page_allocator().decommit_pages(
                isolate.factory().hash_table_hole_value().payload.p().cast(),
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting HashTableHole payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().promise_hole_value().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(isolate, c"decommitting PromiseHole payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().tdz_hole_value().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TdzHole payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().exception().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(isolate, c"decommitting ExceptionHole payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate.page_allocator().decommit_pages(
                isolate.factory().termination_exception().payload.p().cast(),
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting TerminationException payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().uninitialized_value().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting UninitializedHole payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().arguments_marker().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting ArgumentsMarker payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().optimized_out().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(isolate, c"decommitting OptimizedOut payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate
                .page_allocator()
                .decommit_pages(isolate.factory().stale_register().payload.p().cast(), Hole::PAYLOAD_SIZE as usize)
            {
                V8::fatal_process_out_of_memory(isolate, c"decommitting StaleRegister payload".p(), NO_OOM_DETAILS.p());
            }
            if !isolate.page_allocator().decommit_pages(
                isolate.factory().self_reference_marker().payload.p().cast(),
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting SelfReferenceMarker payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            if !isolate.page_allocator().decommit_pages(
                isolate.factory().basic_block_counters_marker().payload.p().cast(),
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting BasicBlockCountersMarker payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
    }

    /// Indicates that all objects reachable by the read only roots table have been
    /// set up.
    pub unsafe fn on_create_roots_complete(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(!isolate.is_null());
        rt::dcheck!(!self.roots_init_complete);
        self.initialize_from_isolate_roots(isolate);
        self.m().roots_init_complete = true;
    }

    pub unsafe fn on_create_heap_objects_complete(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(!isolate.is_null());
        // init_from_isolate mutates MemoryChunk flags which would race with any
        // concurrently-running sweeper tasks. Ensure that sweeping has been
        // completed, i.e. no sweeper tasks are currently running.
        isolate
            .heap_mut()
            .ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::ReadOnly);
        // Fix the free space maps, for free spaces that were created before the map
        // existed.
        self.read_only_space().repair_free_spaces_before_serialization();
        self.init_from_isolate(isolate);
    }

    /// Creates a new read-only heap and attaches it to the provided isolate. Only
    /// used the first time when creating a ReadOnlyHeap for sharing.
    pub unsafe fn create_initial_heap_for_bootstrapping(isolate: Ptr<Isolate>, artifacts: Ptr<ReadOnlyArtifacts>) {
        let ro_space = Malloced::operator_new(size_of::<ReadOnlySpace>()).cast::<ReadOnlySpace>();
        ro_space.construct(isolate.heap_mut());
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(ro_space);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, shared_ro_heap = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        isolate.isolate_group().set_shared_read_only_heap(shared_ro_heap.get());
        artifacts.set_read_only_heap(unique_ptr::new_move(shared_ro_heap.p()));
        isolate.set_up_from_read_only_artifacts(artifacts);
    }

    pub unsafe fn initialize_isolate_roots_and_builtins(&self, isolate: Ptr<Isolate>) {
        let isolate_ro_roots = isolate.roots_table().read_only_roots_begin().location().cast::<rt::c_void>();
        mem_copy(isolate_ro_roots, self.read_only_roots.p().cast(), Self::ENTRIES_COUNT * size_of::<usize>());
        if Builtins::kCodeObjectsAreInROSpace {
            mem_copy(
                isolate.builtin_table().cast(),
                self.read_only_builtins.p().cast(),
                crate::builtin_definitions::COUNT as usize * size_of::<usize>(),
            );
            isolate.builtins().MarkInitialized();
        }
    }

    pub unsafe fn initialize_from_isolate_roots(&self, isolate: Ptr<Isolate>) {
        let isolate_ro_roots = isolate.roots_table().read_only_roots_begin().location().cast::<rt::c_void>();
        mem_copy(self.read_only_roots.p().cast(), isolate_ro_roots, Self::ENTRIES_COUNT * size_of::<usize>());
    }

    /// Initializes read-only heap from an already set-up isolate, copying
    /// read-only roots from the isolate. This then seals the space off from
    /// further writes, marks it as read-only and detaches it from the heap
    /// (unless sharing is disabled).
    pub unsafe fn init_from_isolate(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(self.roots_init_complete);
        if Builtins::kCodeObjectsAreInROSpace {
            // Builtins are copied here rather than in initialize_from_isolate_roots
            // because in mksnapshot they are compiled and promoted to RO space after
            // on_create_roots_complete.
            mem_copy(
                self.read_only_builtins.p().cast(),
                isolate.builtin_table().cast(),
                crate::builtin_definitions::COUNT as usize * size_of::<usize>(),
            );
        }
        self.read_only_space.shrink_pages();
        if is_trap_handler_enabled() {
            let _cmp = self.wasm_null == NULL_ADDRESS;
            rt::check!(_cmp, v8_fatal, c"wasm_null_ == kNullAddress");
            self.m().wasm_null = isolate.factory().wasm_null().address();
            check!(
                register_covered_memory(self.wasm_null, WasmNull::SIZE as usize),
                c"trap_handler::RegisterCoveredMemory(wasm_null_, WasmNull::kSize)"
            );
        }
        let artifacts = isolate.isolate_group().read_only_artifacts();
        self.read_only_space().detach_pages_and_add_to_artifacts(artifacts);
        artifacts.reinstall_read_only_space(isolate);
        self.m().read_only_space = artifacts.shared_read_only_space().cast();
    }

    pub unsafe fn construct(&self, ro_space: Ptr<ReadOnlySpace>) {
        self.m().roots_init_complete = false;
        self.m().read_only_space = ro_space;
        self.m().wasm_null = NULL_ADDRESS;
    }

    /// If the read-only heap is shared, then populate |statistics| with its stats,
    /// otherwise the read-only heap stats are set to 0.
    pub unsafe fn populate_read_only_space_statistics(statistics: Ptr<SharedMemoryStatistics>) {
        statistics.m().read_only_space_size = 0;
        statistics.m().read_only_space_used_size = 0;
        statistics.m().read_only_space_physical_size = 0;
        let artifacts = IsolateGroup::current().read_only_artifacts();
        if !artifacts.is_null() {
            let ro_space = artifacts.shared_read_only_space();
            statistics.m().read_only_space_size = ro_space.committed_memory();
            statistics.m().read_only_space_used_size = ro_space.size();
            statistics.m().read_only_space_physical_size = ro_space.committed_physical_memory();
        }
    }

    pub unsafe fn contains(address: usize) -> bool { MemoryChunk::from_address(address).in_read_only_space() }

    pub unsafe fn contains_heap_object(object: TaggedHeapObject) -> bool { Self::contains(object.address()) }

    pub unsafe fn sandbox_safe_contains(object: TaggedHeapObject) -> bool {
        MemoryChunk::from_heap_object_heap_object(object).sandbox_safe_in_read_only_space()
    }
}

impl ReadOnlyHeapObjectIterator {
    pub unsafe fn construct(&self, ro_heap: Ptr<ReadOnlyHeap>) {
        self.construct_from_read_only_space(ro_heap.read_only_space());
    }

    pub unsafe fn construct_from_read_only_space(&self, ro_space: Ptr<ReadOnlySpace>) {
        self.m().ro_space = ro_space;
        self.m().current_page = ro_space.pages().begin();
        self.page_iterator.construct(
            if eq_wrap_iter(self.current_page, ro_space.pages().end()) {
                Ptr::null()
            } else {
                *self.current_page.deref()
            },
            SkipFreeSpaceOrFiller::Yes,
        );
    }

    pub unsafe fn next(&self) -> TaggedHeapObject {
        while !eq_wrap_iter(self.current_page, self.ro_space.pages().end()) {
            let obj = self.page_iterator.next();
            if !obj.is_null() {
                return obj;
            }
            self.current_page.inc();
            if eq_wrap_iter(self.current_page, self.ro_space.pages().end()) {
                return TaggedHeapObject::new();
            }
            self.page_iterator.reset(*self.current_page.deref());
        }
        // DCHECK_EQ(current_page, ro_space->pages().end());
        TaggedHeapObject::new()
    }
}

impl ReadOnlyPageObjectIterator {
    pub unsafe fn construct(&self, page: Ptr<ReadOnlyPage>, skip_free_space_or_filler: SkipFreeSpaceOrFiller) {
        self.construct_with_current_addr(
            page,
            if page.is_null() { NULL_ADDRESS } else { page.get_area_start() },
            skip_free_space_or_filler,
        );
    }

    pub unsafe fn construct_with_current_addr(
        &self,
        page: Ptr<ReadOnlyPage>,
        current_addr: usize,
        skip_free_space_or_filler: SkipFreeSpaceOrFiller,
    ) {
        self.m().page = page;
        self.m().current_addr = current_addr;
        self.m().skip_free_space_or_filler = skip_free_space_or_filler;
        rt::dcheck!(current_addr >= page.get_area_start());
        rt::dcheck!(current_addr < page.get_area_start().wrapping_add(BasePage::area_size(&*page)));
    }

    pub unsafe fn next(&self) -> TaggedHeapObject {
        if self.page.is_null() {
            return TaggedHeapObject::new();
        }
        let end = self.page.get_area_start().wrapping_add(self.page.area_size());
        loop {
            rt::dcheck!(self.current_addr <= end);
            if self.current_addr == end {
                return TaggedHeapObject::new();
            }
            let object = HeapObject::from_address(self.current_addr);
            if is_wasm_null_heap_object(object) {
                self.m().current_addr = self.current_addr.wrapping_add(WasmNull::SIZE as usize);
                return object;
            }
            let object_size = *Ptr::to(&mut object.safe_size()).value_move();
            self.m().current_addr = self.current_addr.wrapping_add(object_size as usize);
            if matches!(self.skip_free_space_or_filler, SkipFreeSpaceOrFiller::Yes) && is_free_space_or_filler(object) {
                continue;
            }
            rt::dcheck!(0 < object_size && object_size <= MAX_REGULAR_HEAP_OBJECT_SIZE as u32);
            return object;
        }
    }

    pub unsafe fn reset(&self, page: Ptr<ReadOnlyPage>) {
        self.m().page = page;
        self.m().current_addr = page.get_area_start();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/read_only_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
