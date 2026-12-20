// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-heap-inl.h, src/heap/read-only-heap.cc, src/heap/read-only-heap.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_platform::PageAllocator_vtable;
use crate::include::v8_statistics::SharedMemoryStatistics;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_ReadOnlyHeap;
use crate::lib::__vector::vector::vector_ReadOnlyPage_ptr;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::memcopy::MemCopy;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, complete_sweeping_reason, heap_sweeping_forced_finalization_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, ReadOnlyPage, ReadOnlySpace};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::heap_object::{HeapObject, IsFreeSpaceOrFiller};
use crate::src::objects::hole::Hole;
use crate::src::objects::oddball_predicates::IsWasmNull_Tagged_HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::roots::roots::{EarlyReadOnlyRoots, ReadOnlyRoots, RootsTable, root_index};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::snapshot::read_only_deserializer::ReadOnlyDeserializer;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::trap_handler::handler_outside::{RegisterCoveredMemory, UnregisterCoveredMemory};
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_objects::WasmNull;

impl ReadOnlyHeap {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn EarlyGetReadOnlyRoots(object: Tagged_HeapObject) -> EarlyReadOnlyRoots {
        let shared_ro_heap = IsolateGroup::shared_read_only_heap(IsolateGroup::current());
        if !shared_ro_heap.is_null() && Self::roots_init_complete(shared_ro_heap) {
            return EarlyReadOnlyRoots::new(ReadOnlyRoots::new_usize_ptr(
                &raw mut (*shared_ro_heap).read_only_roots_ as *mut usize,
            ));
        }
        EarlyReadOnlyRoots::new(ReadOnlyRoots::new_Isolate_ptr(Isolate::Current()))
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).wasm_null_ != kNullAddress {
            UnregisterCoveredMemory((*this).wasm_null_, WasmNull::kSize as usize);
        }
    }

    /// If necessary creates read-only heap and initializes its artifacts (if the
    /// deserializer is provided). Then attaches the read-only heap to the isolate.
    /// If the deserializer is not provided, then the read-only heap will be only
    /// finish initializing when initial heap object creation in the Isolate is
    /// completed, which is signalled by calling OnCreateHeapObjectsComplete.
    /// A lock will be held until that method is called.
    /// TODO(v8:7464): Ideally we'd create this without needing a heap.
    pub unsafe fn SetUp(isolate: *mut Isolate, read_only_snapshot_data: *mut SnapshotData, can_rehash: bool) {
        let group = Isolate::isolate_group(isolate);
        if !read_only_snapshot_data.is_null() {
            let mut read_only_heap_created = false;
            let mut artifacts = IsolateGroup::read_only_artifacts(group);
            if artifacts.is_null() {
                artifacts = IsolateGroup::InitializeReadOnlyArtifacts(group);
                ReadOnlyArtifacts::InitializeChecksum(artifacts, read_only_snapshot_data);
                Self::CreateInitialHeapForBootstrapping(isolate, artifacts);
                Self::DeserializeIntoIsolate(
                    ReadOnlyArtifacts::read_only_heap(artifacts),
                    isolate,
                    read_only_snapshot_data,
                    can_rehash,
                );
                Self::DecommitGuardRegions(ReadOnlyArtifacts::read_only_heap(artifacts), isolate);
                ReadOnlyArtifacts::set_initial_next_unique_sfi_id(artifacts, Isolate::next_unique_sfi_id(isolate));
                read_only_heap_created = true;
            } else {
                Isolate::SetUpFromReadOnlyArtifacts(isolate, artifacts);
                ExternalPointerTable::SetUpFromReadOnlyArtifacts(
                    Isolate::external_pointer_table(isolate),
                    Heap::read_only_external_pointer_space(Isolate::heap(isolate)),
                    artifacts,
                );
                TrustedPointerTable::SetUpFromReadOnlyArtifacts(
                    Isolate::trusted_pointer_table(isolate),
                    Heap::read_only_trusted_pointer_space(Isolate::heap(isolate)),
                    artifacts,
                );
                Self::InitializeIsolateRootsAndBuiltins(ReadOnlyArtifacts::read_only_heap(artifacts), isolate);
            }
            ReadOnlyArtifacts::VerifyChecksum(artifacts, read_only_snapshot_data, read_only_heap_created);
        } else {
            // This path should only be taken in mksnapshot, should only be run once
            // before tearing down the Isolate that holds this ReadOnlyArtifacts and
            // is not thread-safe.
            let mut artifacts = IsolateGroup::read_only_artifacts(group);
            rt::check!(artifacts.is_null(), V8_Fatal, c"!artifacts");
            artifacts = IsolateGroup::InitializeReadOnlyArtifacts(group);
            Self::CreateInitialHeapForBootstrapping(isolate, artifacts);
            // Ensure the first read-only page ends up first in the cage.
            ReadOnlySpace::EnsurePage(Self::read_only_space(ReadOnlyArtifacts::read_only_heap(artifacts)));
            ReadOnlyArtifacts::VerifyChecksum(artifacts, read_only_snapshot_data, true);
        }
    }

    /// Runs the read-only deserializer and calls InitFromIsolate to complete
    /// read-only heap initialization.
    pub unsafe fn DeserializeIntoIsolate(
        this: *mut Self,
        isolate: *mut Isolate,
        read_only_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) {
        rt::local!(des, ReadOnlyDeserializer);
        ReadOnlyDeserializer::ctor(des, isolate, read_only_snapshot_data, can_rehash);
        let _des = rt::guard(des);
        ReadOnlyDeserializer::DeserializeIntoIsolate(des);
        Self::OnCreateRootsComplete(this, isolate);
        if (*v8_flags.p()).extensible_ro_snapshot.to_bool() && Isolate::serializer_enabled(isolate) {
            // If this isolate will be serialized, leave RO space unfinalized and
            // allocatable s.t. it can be extended (e.g. by future Context::New calls).
            // We reach this scenario when creating custom snapshots - these initially
            // create the isolate from the default V8 snapshot, create new customized
            // contexts, and finally reserialize.
        } else {
            Self::InitFromIsolate(this, isolate);
        }
    }

    /// Decommits the payloads of WasmNull and the holes so that any access to
    /// them faults. The pages are shared by all isolates of the group, so this
    /// only needs to happen once per read-only heap.
    pub unsafe fn DecommitGuardRegions(this: *mut Self, isolate: *mut Isolate) {
        // Protect wasm null.
        let this_1 = Isolate::page_allocator(isolate);
        if !((**(this_1 as *const *const PageAllocator_vtable)).DecommitPages)(
            this_1,
            HeapObject::address(
                FactoryBase::<Factory>::internal_wasm_null_b62c8(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const HeapObject,
            ) as *mut rt::c_void,
            WasmNull::kSize as usize,
        ) {
            V8::FatalProcessOutOfMemory(isolate, c"decommitting WasmNull payload".as_ptr(), V8_kNoOOMDetails.p());
        }
        if (*v8_flags.p()).unmap_holes.to_bool() {
            let this_2 = Isolate::page_allocator(isolate);
            if !((**(this_2 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_2,
                &raw mut (*FactoryBase::<Factory>::internal_the_hole_value_53af7(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(isolate, c"decommitting TheHole payload".as_ptr(), V8_kNoOOMDetails.p());
            }
            let this_3 = Isolate::page_allocator(isolate);
            if !((**(this_3 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_3,
                &raw mut (*FactoryBase::<Factory>::internal_property_cell_hole_value_befc0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting PropertyCellHole payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_4 = Isolate::page_allocator(isolate);
            if !((**(this_4 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_4,
                &raw mut (*FactoryBase::<Factory>::internal_hash_table_hole_value_ee685(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting HashTableHole payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_5 = Isolate::page_allocator(isolate);
            if !((**(this_5 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_5,
                &raw mut (*FactoryBase::<Factory>::internal_promise_hole_value_874c4(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting PromiseHole payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_6 = Isolate::page_allocator(isolate);
            if !((**(this_6 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_6,
                &raw mut (*FactoryBase::<Factory>::internal_tdz_hole_value_5b974(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(isolate, c"decommitting TdzHole payload".as_ptr(), V8_kNoOOMDetails.p());
            }
            let this_7 = Isolate::page_allocator(isolate);
            if !((**(this_7 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_7,
                &raw mut (*FactoryBase::<Factory>::internal_exception_429a6(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting ExceptionHole payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_8 = Isolate::page_allocator(isolate);
            if !((**(this_8 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_8,
                &raw mut (*FactoryBase::<Factory>::internal_termination_exception_f5fc8(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting TerminationException payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_9 = Isolate::page_allocator(isolate);
            if !((**(this_9 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_9,
                &raw mut (*FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting UninitializedHole payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_10 = Isolate::page_allocator(isolate);
            if !((**(this_10 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_10,
                &raw mut (*FactoryBase::<Factory>::internal_arguments_marker_9d954(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting ArgumentsMarker payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_11 = Isolate::page_allocator(isolate);
            if !((**(this_11 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_11,
                &raw mut (*FactoryBase::<Factory>::internal_optimized_out_aef14(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting OptimizedOut payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_12 = Isolate::page_allocator(isolate);
            if !((**(this_12 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_12,
                &raw mut (*FactoryBase::<Factory>::internal_stale_register_98bc0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting StaleRegister payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_13 = Isolate::page_allocator(isolate);
            if !((**(this_13 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_13,
                &raw mut (*FactoryBase::<Factory>::internal_self_reference_marker_19a64(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting SelfReferenceMarker payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let this_14 = Isolate::page_allocator(isolate);
            if !((**(this_14 as *const *const PageAllocator_vtable)).DecommitPages)(
                this_14,
                &raw mut (*FactoryBase::<Factory>::internal_basic_block_counters_marker_4b8b7(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )
                .internal_op_arrow_const_e867b()
                .op_arrow())
                .base
                .payload_ as *mut rt::c_void,
                Hole::kPayloadSize as usize,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"decommitting BasicBlockCountersMarker payload".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
        }
    }

    /// Indicates that all objects reachable by the read only roots table have been
    /// set up.
    pub unsafe fn OnCreateRootsComplete(this: *mut Self, isolate: *mut Isolate) {
        Self::InitializeFromIsolateRoots(this, isolate);
        (*this).roots_init_complete_ = true;
    }

    pub unsafe fn OnCreateHeapObjectsComplete(this: *mut Self, isolate: *mut Isolate) {
        // InitFromIsolate mutates MemoryChunk flags which would race with any
        // concurrently-running sweeper tasks. Ensure that sweeping has been
        // completed, i.e. no sweeper tasks are currently running.
        Heap::EnsureSweepingCompleted(
            Isolate::heap(isolate),
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kReadOnly,
        );
        // Fix the free space maps, for free spaces that were created before the map
        // existed.
        ReadOnlySpace::RepairFreeSpacesBeforeSerialization(Self::read_only_space(this));
        Self::InitFromIsolate(this, isolate);
    }

    /// Creates a new read-only heap and attaches it to the provided isolate. Only
    /// used the first time when creating a ReadOnlyHeap for sharing.
    pub unsafe fn CreateInitialHeapForBootstrapping(isolate: *mut Isolate, artifacts: *mut ReadOnlyArtifacts) {
        let ro_space = Malloced::op_new(size_of::<ReadOnlySpace>()) as *mut ReadOnlySpace;
        ReadOnlySpace::ctor(ro_space, Isolate::heap(isolate));
        let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_2, ro_space);
        let mut shared_ro_heap = unique_ptr_ReadOnlyHeap::new_165(p_2);
        let _shared_ro_heap = rt::guard(&raw mut shared_ro_heap);
        IsolateGroup::set_shared_read_only_heap(Isolate::isolate_group(isolate), shared_ro_heap.get());
        ReadOnlyArtifacts::set_read_only_heap(artifacts, unique_ptr_ReadOnlyHeap::new(&raw mut shared_ro_heap));
        Isolate::SetUpFromReadOnlyArtifacts(isolate, artifacts);
    }

    pub unsafe fn InitializeIsolateRootsAndBuiltins(this: *mut Self, isolate: *mut Isolate) {
        let isolate_ro_roots =
            RootsTable::read_only_roots_begin(Isolate::roots_table(isolate)).base.location() as *mut rt::c_void;
        MemCopy(
            isolate_ro_roots,
            &raw mut (*this).read_only_roots_ as *const rt::c_void,
            Self::kEntriesCount * size_of::<usize>(),
        );
        if Builtins::kCodeObjectsAreInROSpace {
            MemCopy(
                Isolate::builtin_table(isolate) as *mut rt::c_void,
                &raw mut (*this).read_only_builtins_ as *const rt::c_void,
                crate::builtin_definitions::COUNT as usize * size_of::<usize>(),
            );
            Builtins::MarkInitialized(Isolate::builtins(isolate));
        }
    }

    pub unsafe fn InitializeFromIsolateRoots(this: *mut Self, isolate: *mut Isolate) {
        let isolate_ro_roots =
            RootsTable::read_only_roots_begin(Isolate::roots_table(isolate)).base.location() as *mut rt::c_void;
        MemCopy(
            &raw mut (*this).read_only_roots_ as *mut rt::c_void,
            isolate_ro_roots,
            Self::kEntriesCount * size_of::<usize>(),
        );
    }

    /// Initializes read-only heap from an already set-up isolate, copying
    /// read-only roots from the isolate. This then seals the space off from
    /// further writes, marks it as read-only and detaches it from the heap
    /// (unless sharing is disabled).
    pub unsafe fn InitFromIsolate(this: *mut Self, isolate: *mut Isolate) {
        if Builtins::kCodeObjectsAreInROSpace {
            // Builtins are copied here rather than in InitializeFromIsolateRoots
            // because in mksnapshot they are compiled and promoted to RO space after
            // OnCreateRootsComplete.
            MemCopy(
                &raw mut (*this).read_only_builtins_ as *mut rt::c_void,
                Isolate::builtin_table(isolate) as *const rt::c_void,
                crate::builtin_definitions::COUNT as usize * size_of::<usize>(),
            );
        }
        ReadOnlySpace::ShrinkPages((*this).read_only_space_);
        if IsTrapHandlerEnabled() {
            let _cmp = CmpEQImpl_usize_usize((*this).wasm_null_, kNullAddress);
            rt::check!(_cmp, V8_Fatal, c"wasm_null_ == kNullAddress");
            (*this).wasm_null_ = HeapObject::address(
                FactoryBase::<Factory>::internal_wasm_null_b62c8(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const HeapObject,
            );
            rt::check!(
                RegisterCoveredMemory((*this).wasm_null_, WasmNull::kSize as usize),
                V8_Fatal,
                c"trap_handler::RegisterCoveredMemory(wasm_null_, WasmNull::kSize)"
            );
        }
        let artifacts = IsolateGroup::read_only_artifacts(Isolate::isolate_group(isolate));
        ReadOnlySpace::DetachPagesAndAddToArtifacts(Self::read_only_space(this), artifacts);
        ReadOnlyArtifacts::ReinstallReadOnlySpace(artifacts, isolate);
        (*this).read_only_space_ = ReadOnlyArtifacts::shared_read_only_space(artifacts) as *mut ReadOnlySpace;
    }

    pub unsafe fn ctor(this: *mut Self, ro_space: *mut ReadOnlySpace) {
        (*this).roots_init_complete_ = false;
        (*this).read_only_space_ = ro_space;
        (*this).wasm_null_ = kNullAddress;
    }

    /// If the read-only heap is shared, then populate |statistics| with its stats,
    /// otherwise the read-only heap stats are set to 0.
    pub unsafe fn PopulateReadOnlySpaceStatistics(statistics: *mut SharedMemoryStatistics) {
        (*statistics).read_only_space_size_ = 0;
        (*statistics).read_only_space_used_size_ = 0;
        (*statistics).read_only_space_physical_size_ = 0;
        let artifacts = IsolateGroup::read_only_artifacts(IsolateGroup::current());
        if !artifacts.is_null() {
            let ro_space = ReadOnlyArtifacts::shared_read_only_space(artifacts);
            (*statistics).read_only_space_size_ = BaseSpace::CommittedMemory(ro_space as *const BaseSpace);
            (*statistics).read_only_space_used_size_ = ReadOnlySpace::Size(ro_space as *const ReadOnlySpace);
            (*statistics).read_only_space_physical_size_ =
                ReadOnlySpace::CommittedPhysicalMemory(ro_space as *const ReadOnlySpace);
        }
    }

    pub unsafe fn Contains(address: usize) -> bool { MemoryChunk::InReadOnlySpace(MemoryChunk::FromAddress(address)) }

    pub unsafe fn Contains_Tagged_HeapObject(object: Tagged_HeapObject) -> bool { Self::Contains(object.address()) }

    pub unsafe fn SandboxSafeContains(object: Tagged_HeapObject) -> bool {
        MemoryChunk::SandboxSafeInReadOnlySpace(MemoryChunk::FromHeapObject_HeapObject(object))
    }
}

impl ReadOnlyHeapObjectIterator {
    pub unsafe fn ctor(this: *mut Self, ro_heap: *const ReadOnlyHeap) {
        Self::ctor_ReadOnlySpace_ptr(this, ReadOnlyHeap::read_only_space(ro_heap));
    }

    pub unsafe fn ctor_ReadOnlySpace_ptr(this: *mut Self, ro_space: *const ReadOnlySpace) {
        (*this).ro_space_ = ro_space;
        (*this).current_page_ = vector_ReadOnlyPage_ptr::begin_const(ReadOnlySpace::pages(ro_space));
        ReadOnlyPageObjectIterator::ctor(
            &raw mut (*this).page_iterator_,
            if __Cr_op_eq_T_T_1f82b::<*mut ReadOnlyPage>(
                (*this).current_page_,
                vector_ReadOnlyPage_ptr::end_const(ReadOnlySpace::pages(ro_space)),
            ) {
                std::ptr::null_mut::<ReadOnlyPage>()
            } else {
                *(*this).current_page_.op_deref()
            },
            skip_free_space_or_filler::kYes,
        );
    }

    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        while !__Cr_op_eq_T_T_1f82b::<*mut ReadOnlyPage>(
            (*this).current_page_,
            vector_ReadOnlyPage_ptr::end_const(ReadOnlySpace::pages((*this).ro_space_)),
        ) {
            let obj = ReadOnlyPageObjectIterator::Next(&raw mut (*this).page_iterator_);
            if !obj.is_null() {
                return obj;
            }
            __wrap_iter::<*const *mut ReadOnlyPage>::__Cr_op_inc_9f5ff(&raw mut (*this).current_page_);
            if __Cr_op_eq_T_T_1f82b::<*mut ReadOnlyPage>(
                (*this).current_page_,
                vector_ReadOnlyPage_ptr::end_const(ReadOnlySpace::pages((*this).ro_space_)),
            ) {
                return Tagged_HeapObject::new();
            }
            ReadOnlyPageObjectIterator::Reset(&raw mut (*this).page_iterator_, *(*this).current_page_.op_deref());
        }
        Tagged_HeapObject::new()
    }
}

impl ReadOnlyPageObjectIterator {
    pub unsafe fn ctor(this: *mut Self, page: *const ReadOnlyPage, skip_free_space_or_filler: SkipFreeSpaceOrFiller) {
        Self::ctor_usize(
            this,
            page,
            if page.is_null() { kNullAddress } else { ReadOnlyPage::GetAreaStart(page) },
            skip_free_space_or_filler,
        );
    }

    pub unsafe fn ctor_usize(
        this: *mut Self,
        page: *const ReadOnlyPage,
        current_addr: usize,
        skip_free_space_or_filler: SkipFreeSpaceOrFiller,
    ) {
        (*this).page_ = page;
        (*this).current_addr_ = current_addr;
        (*this).skip_free_space_or_filler_ = skip_free_space_or_filler;
    }

    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        if (*this).page_.is_null() {
            return Tagged_HeapObject::new();
        }
        let end = ReadOnlyPage::GetAreaStart((*this).page_)
            .wrapping_add(BasePage::area_size((*this).page_ as *const BasePage));
        loop {
            if (*this).current_addr_ == end {
                return Tagged_HeapObject::new();
            }
            let object = HeapObject::FromAddress((*this).current_addr_);
            if IsWasmNull_Tagged_HeapObject(object) {
                (*this).current_addr_ = (*this).current_addr_.wrapping_add(WasmNull::kSize as usize);
                return object;
            }
            let object_size =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut HeapObject::SafeSize(object.op_arrow()));
            (*this).current_addr_ = (*this).current_addr_.wrapping_add(object_size as usize);
            if (*this).skip_free_space_or_filler_ == skip_free_space_or_filler::kYes && IsFreeSpaceOrFiller(object) {
                continue;
            }
            return object;
        }
    }

    pub unsafe fn Reset(this: *mut Self, page: *const ReadOnlyPage) {
        (*this).page_ = page;
        (*this).current_addr_ = ReadOnlyPage::GetAreaStart(page);
    }
}

/// This class transparently manages read-only space, roots and cache creation
/// and destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeap {
    pub roots_init_complete_: bool,
    pub read_only_space_: *mut ReadOnlySpace,
    pub wasm_null_: usize,
    pub read_only_roots_: [usize; ReadOnlyHeap::kEntriesCount],
    pub read_only_builtins_: [usize; crate::builtin_definitions::COUNT as usize],
}

impl ReadOnlyHeap {
    pub const kEntriesCount: usize = root_index::kReadOnlyRootsCount as usize;

    #[inline]
    pub unsafe fn read_only_space(this: *const Self) -> *mut ReadOnlySpace { (*this).read_only_space_ }

    #[inline]
    pub unsafe fn roots_init_complete(this: *const Self) -> bool { (*this).roots_init_complete_ }
}

pub type SkipFreeSpaceOrFiller = i32;
pub mod skip_free_space_or_filler {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

/// This class enables iterating over all read-only heap objects on a
/// ReadOnlyPage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPageObjectIterator {
    pub page_: *const ReadOnlyPage,
    pub current_addr_: usize,
    pub skip_free_space_or_filler_: SkipFreeSpaceOrFiller,
}

/// This class enables iterating over all read-only heap objects in the
/// ReadOnlyHeap/ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyHeapObjectIterator {
    pub ro_space_: *const ReadOnlySpace,
    pub current_page_: __wrap_iter<*const *mut ReadOnlyPage>,
    pub page_iterator_: ReadOnlyPageObjectIterator,
}
