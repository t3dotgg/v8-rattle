// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mark-compact-inl.h, src/heap/mark-compact.cc, src/heap/mark-compact.h

use crate::builtin_definitions::builtin;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_internal::{KB, MB, TagRange, kNullAddress};
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, Platform_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::copy_if::copy_if_PageIterator_39a8;
use crate::lib::__algorithm::sort::sort_49a0;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0, __atomic_base_i32_0,
    __atomic_base_usize_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__functional::function::{__Cr_function_fn_06830, __Cr_function_fn_667c0};
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Local_3566e, __Cr_unique_ptr_Local_e0e41, make_unique_T_712,
    unique_ptr_JobHandle, unique_ptr_MainMarkingVisitor, unique_ptr_ObjectIterator, unique_ptr_ParallelClearingJob,
    unique_ptr_ParallelItem,
};
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_function_fn_0_1039c, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_ProfilingMigrationObserver_0, __optional_move_base_RwxMemoryWriteScope_0, optional_MutexGuard,
};
use crate::lib::__tuple::ignore::ignore_;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{
    __Cr_vector_NormalPage_ptr_f8e8a, vector_ElementOfImplCorpusType, vector_Handle_NativeContext,
    vector_LargePage_ptr, vector_MigrationObserver_ptr, vector_ParallelItem_ptr, vector_Tagged_WeakArrayList,
    vector_b750, vector_pair_usize_NormalPage_ptr, vector_unique_ptr_Evacuator, vector_unique_ptr_ParallelItem,
    vector_unique_ptr_UpdatingItem,
};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_1184b, __Cr_source_location___impl_value_17b7d,
    __Cr_source_location___impl_value_7c60e, source_location,
};
use crate::lib::sstream::stringstream;
use crate::lib::tuple::tuple___ignore_type_ref_usize_ref;
use crate::lib::unordered_map::unordered_map_5a3f;
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{
    SmallVector_ParallelItem_ptr_4, SmallVector_Tagged_HeapObject_1, base_kInlineSize_b0ac7,
};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::AllowDeoptimization;
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    AllocationSpace, CODE_SPACE, GarbageCollector, LO_SPACE, NEW_LO_SPACE, NEW_SPACE, OLD_SPACE, PtrComprCageBase,
    SHARED_LO_SPACE, SHARED_SPACE, TRUSTED_SPACE, ToString_AllocationSpace, TrustedPointerMode, code_flush_mode,
    compaction_space_kind, garbage_collector, kAcquireLoad, kNullJSDispatchHandle, kRelaxedLoad, kRelaxedStore,
    kReleaseStore, kZapValue, thread_kind,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_10e4, make_unique_5c65, make_unique_Evacuator_0, make_unique_Local_0, make_unique_Local_da1e,
    make_unique_MainMarkingVisitor_0, make_unique_ParallelClearingJob_0, make_unique_ParallelItem_18c2,
};
use crate::src::copies::lib::tuple::tie_const___ignore_type_usize;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_d8b2;
use crate::src::deoptimizer::deoptimize_reason::lazy_deoptimize_reason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{InnerPointerToCodeCache, StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::HandleScope;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferSweeper, array_buffer_sweeper_sweeping_type, array_buffer_sweeper_treat_all_young_as_promoted,
};
use crate::src::heap::base::basic_slot_set::{
    FREE_EMPTY_BUCKETS, KEEP_EMPTY_BUCKETS, KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult,
};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::{
    Worklist, Worklist_HeapObjectAndSlot_64_Local, Worklist_Local, Worklist_Tagged_EphemeronHashTable_64_Local,
    Worklist_Tagged_JSFunction_64_Local, Worklist_Tagged_JSWeakRef_64_Local,
    Worklist_Tagged_SharedFunctionInfo_64_Local, Worklist_Tagged_TransitionArray_64_Local,
    Worklist_Tagged_WeakCell_64_Local, Worklist_TrustedObjectAndSlot_64_Local,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::cppgc_internal::heap_config::collection_type;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::{kDoNotLinkCategory, kLinkCategory};
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope};
use crate::src::heap::heap::{
    Heap, Heap_ExternalStringTable, WeakObjectRetainer, heap_iterate_roots_mode, heap_stack_scan_mode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::HeapVisitor;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, LargeObjectSpace_vtable, NewLargeObjectSpace, OldLargeObjectSpace,
    SharedLargeObjectSpace, SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::live_object_range::{LiveObjectRange, LiveObjectRange_iterator};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_sweep_utilities::{ExternalStringTableCleanerVisitor, IsCppHeapMarkingFinished};
use crate::src::heap::marking::{
    MarkBit, MarkingBitmap, MarkingHelper, MarkingHelper_WorklistTarget, marking_helper_liveness_mode,
    marking_helper_worklist_target,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase, NonAtomicMarkingState};
use crate::src::heap::marking_visitor::{FullMarkingVisitorBase, MarkingVisitorBase};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryAllocator_FreeMode, memory_allocator_free_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::memory_measurement::{MemoryMeasurement, NativeContextInferrer, NativeContextStats};
use crate::src::heap::mutable_page::{
    MutablePage, OLD_TO_NEW, OLD_TO_OLD, OLD_TO_SHARED, TRUSTED_TO_CODE, TRUSTED_TO_SHARED_TRUSTED, TRUSTED_TO_TRUSTED,
};
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable, PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_stats::{ObjectStats, ObjectStatsCollector};
use crate::src::heap::paged_spaces::{
    CodeSpace, HeapObjectRange, HeapObjectRange_iterator, OldGenerationMemoryChunkIterator, OldSpace, PagedSpace,
    PagedSpaceBase, PagedSpaceBase_vtable, SharedSpace, SharedTrustedSpace, StickySpace, TrustedSpace,
};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::src::heap::slot_set::{SlotType, slot_type};
use crate::src::heap::spaces::{MemoryChunkIterator, ObjectIterator_vtable, PageIteratorImpl, Space};
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlotPOD, WeakObjects, WeakObjects_Local,
};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapBlock};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::Logger;
use crate::src::logging::tracing_flags::{TracingFlags, TracingFlags_gc_stats};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Is_BytecodeArray_HeapObject, SbxCast_LargePage_MutablePage,
    SbxCast_MutablePage_BasePage, SbxCast_NormalPage_BasePage, SbxCast_NormalPage_MutablePage,
    SbxCast_UncompiledData_d888, SbxCast_const_MutablePage_const_BasePage, TrustedCast_Tagged_HeapObject,
    internal_Cast_T_SourceLocation_520_97cd9, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb, internal_UncheckedCast_Tagged_Object_244_56155,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot,
    ProtectedMaybeObjectSlot,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::{
    HeapObject, IsDescriptorArray_Tagged_HeapObject, IsExternalString_Tagged_HeapObject, IsFreeSpaceOrFiller, IsMap,
    IsUncompiledData_Tagged_HeapObject,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::map::{Map, kVisitThinString};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{ClearedTrustedValue, ClearedValue};
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    Object_Hasher, Object_KeyEqualSafe, SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::objects_body_descriptors::InstructionStream_BodyDescriptor;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::kInvalidEnumCacheSentinel;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, UncompiledData, UncompiledDataWithoutPreparseData};
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, MemsetTagged_T, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8, SlotBase_OffHeapObjectSlot_u32_4,
    TrustedPointerSlot, WriteProtectedSlot, WriteProtectedSlot_ProtectedPointerSlot, internal_kSlotDataSize_4d82c,
    internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, String_, ThinString};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_MaybeObject, Tagged_Object,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{HeapObjectReference, Union_Symbol_JSReceiver_Undefined};
use crate::src::objects::visitors::{
    ClientObjectVisitor, ClientRootVisitor, ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor,
    RootVisitor_vtable, VisitorSynchronization_SyncTag, root,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_Space;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTable_Space,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::kBytecodeArrayTrustedPointerTag;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::{PrintF, PrintIsolate, TimedScope};
use crate::src::wasm::wasm_code_pointer_table::{
    GetProcessWideWasmCodePointerTable, WasmCodePointerTable, WasmCodePointerTableEntry,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map_3705};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_NormalPage_ptr_31cc};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_op_ne_iterator_ref_iterator_ref_c0f7f,
    container_internal_raw_hash_set_60269, raw_hash_set_3740, raw_hash_set_3740_iterator,
    raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator,
};
use rt::offset_of;

impl MarkCompactCollector {
    // Include the non-inl header before the rest of the headers.

    /// Marks the object and adds it to the worklist.
    #[inline(always)]
    pub unsafe fn MarkObject(this: *mut Self, obj: Tagged_HeapObject, target_worklist: MarkingHelper_WorklistTarget) {
        MarkingHelper::TryMarkAndPush_MarkingState(
            (*this).heap_,
            (*this).local_marking_worklists_.get(),
            (*this).marking_state_,
            target_worklist,
            obj,
        );
    }

    /// Marks the root object and adds it to the worklist.
    #[inline(always)]
    pub unsafe fn MarkRootObject(
        this: *mut Self,
        root: Root,
        obj: Tagged_HeapObject,
        target_worklist: MarkingHelper_WorklistTarget,
    ) {
        MarkingHelper::TryMarkAndPush_MarkingState(
            (*this).heap_,
            (*this).local_marking_worklists_.get(),
            (*this).marking_state_,
            target_worklist,
            obj,
        );
        if (*this).in_conservative_stack_scanning_ {
            let chunk = MemoryChunk::FromHeapObject_HeapObject(obj);
            let page = SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(chunk), SourceLocation::CurrentIfDebug());
            if BasePage::is_evacuation_candidate(page as *const BasePage) {
                Self::ReportAbortedEvacuationCandidateDueToFlags(
                    this,
                    SbxCast_NormalPage_MutablePage(page, SourceLocation::CurrentIfDebug()),
                );
            } else if BasePage::owner_identity(page as *const BasePage) == NEW_SPACE {
                if !BasePage::is_quarantined(page as *const BasePage) {
                    BasePage::set_is_quarantined(page as *mut BasePage, true);
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_CompressedHeapObjectSlot_0(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedHeapObjectSlot_1_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_CompressedHeapObjectSlot_1(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_CompressedObjectSlot_0(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedObjectSlot_1_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_CompressedObjectSlot_1(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_ProtectedMaybeObjectSlot_0_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_ProtectedMaybeObjectSlot_0(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_Tagged_HeapObject<T: Copy>(
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot::<T>(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot<T: Copy>(
        host_chunk: *mut MemoryChunk,
        slot: OffHeapCompressedObjectSlot<T>,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value) as *const MemoryChunk;
        if !MemoryChunk::IsEvacuationCandidate(value_chunk) {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        let value_page = SbxCast_const_MutablePage_const_BasePage(
            MemoryChunk::Metadata_Isolate_ptr_const(value_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_e484f::<4>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.base.address()),
            );
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_e484f::<5>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.base.address()),
            );
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_e484f::<2>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.base.address()),
            );
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedHeapObjectSlot_0(
        host_chunk: *mut MemoryChunk,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value) as *const MemoryChunk;
        if !MemoryChunk::IsEvacuationCandidate(value_chunk) {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        let value_page = SbxCast_const_MutablePage_const_BasePage(
            MemoryChunk::Metadata_Isolate_ptr_const(value_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_e484f::<4>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_e484f::<5>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_e484f::<2>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedHeapObjectSlot_1(
        host_chunk: *mut MemoryChunk,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value) as *const MemoryChunk;
        if !MemoryChunk::IsEvacuationCandidate(value_chunk)
            && !HeapLayout::InYoungGeneration_MemoryChunk_ptr(value_chunk, value)
        {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        let value_page = SbxCast_const_MutablePage_const_BasePage(
            MemoryChunk::Metadata_Isolate_ptr_const(value_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        if HeapLayout::InYoungGeneration_MemoryChunk_ptr(value_chunk, value) {
            RememberedSet::<1>::internal_Insert_MutablePage_ptr_usize_95_e484f::<1>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_e484f::<4>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_e484f::<5>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_e484f::<2>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedObjectSlot_0(
        host_chunk: *mut MemoryChunk,
        slot: CompressedObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value) as *const MemoryChunk;
        if !MemoryChunk::IsEvacuationCandidate(value_chunk) {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        let value_page = SbxCast_const_MutablePage_const_BasePage(
            MemoryChunk::Metadata_Isolate_ptr_const(value_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_e484f::<4>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_e484f::<5>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_e484f::<2>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_CompressedObjectSlot_1(
        host_chunk: *mut MemoryChunk,
        slot: CompressedObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value) as *const MemoryChunk;
        if !MemoryChunk::IsEvacuationCandidate(value_chunk)
            && !HeapLayout::InYoungGeneration_MemoryChunk_ptr(value_chunk, value)
        {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        let value_page = SbxCast_const_MutablePage_const_BasePage(
            MemoryChunk::Metadata_Isolate_ptr_const(value_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        if HeapLayout::InYoungGeneration_MemoryChunk_ptr(value_chunk, value) {
            RememberedSet::<1>::internal_Insert_MutablePage_ptr_usize_95_e484f::<1>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_e484f::<4>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_e484f::<5>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_e484f::<2>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.address()),
            );
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_ProtectedMaybeObjectSlot_0(
        host_chunk: *mut MemoryChunk,
        slot: ProtectedMaybeObjectSlot,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value) as *const MemoryChunk;
        if !MemoryChunk::IsEvacuationCandidate(value_chunk) {
            return;
        }
        let isolate = Isolate::Current() as *const Isolate;
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        let value_page = SbxCast_const_MutablePage_const_BasePage(
            MemoryChunk::Metadata_Isolate_ptr_const(value_chunk, isolate),
            SourceLocation::CurrentIfDebug(),
        );
        if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_e484f::<4>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.base.address()),
            );
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_e484f::<5>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.base.address()),
            );
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_e484f::<2>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot.base.base.address()),
            );
        } else {
            // The only case that we do not record are local->shared references from
            // client heaps, see the following DCHECKs.
        }
    }

    #[inline(always)]
    pub unsafe fn AddTransitionArray(
        this: *mut Self,
        array: internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>,
    ) {
        Worklist_Tagged_TransitionArray_64_Local::Push(
            &raw mut (*Self::local_weak_objects(this)).transition_arrays_local,
            array,
        );
    }

    #[inline]
    pub unsafe fn IsOnEvacuationCandidate(obj: Tagged_MaybeObject) -> bool {
        MemoryChunk::IsEvacuationCandidate(MemoryChunk::FromAddress(obj.base.ptr()))
    }
}

impl RootMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::MarkObjectByPointer(this, root, p);
    }

    #[inline(always)]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::MarkObjectByPointer(this, root, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline(always)]
    pub unsafe fn MarkObjectByPointer(this: *mut Self, root: Root, p: FullObjectSlot) {
        let object = p.op_deref();
        if !IsHeapObject(object) {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let target_worklist =
            MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector_), heap_object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        MarkCompactCollector::MarkRootObject(
            (*this).collector_,
            root,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
    }
}

// ==================================================================
// MarkCompactCollector
// ==================================================================

pub unsafe fn NumberOfAvailableCores() -> i32 {
    if NumberOfAvailableCores_num_cores_guard.begin() {
        let this_1 = V8::GetCurrentPlatform();
        *NumberOfAvailableCores_num_cores.p() =
            ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1).wrapping_add(1);
        NumberOfAvailableCores_num_cores_guard.end();
    }
    // This number of cores should be greater than zero and never change.
    *NumberOfAvailableCores_num_cores.p()
}

pub static NumberOfAvailableCores_num_cores: rt::Global<i32> = rt::Global::zeroed();

pub static NumberOfAvailableCores_num_cores_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn NumberOfParallelCompactionTasks(heap: *mut Heap) -> i32 {
    let mut tasks: i32 = if (*v8_flags.p()).parallel_compaction.to_bool() { NumberOfAvailableCores() } else { 1 };
    if !Heap::CanPromoteYoungAndExpandOldGeneration(heap, tasks.wrapping_mul(NormalPage::kPageSize) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

/// This visitor is used for marking on the main thread. It is cheaper than
/// the concurrent marking visitor because it does not snapshot JSObjects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainMarkingVisitor {
    pub base: FullMarkingVisitorBase<MainMarkingVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut MainMarkingVisitor),
    pub delete: unsafe fn(*mut MainMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut MainMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut MainMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut MainMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut MainMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut MainMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut MainMarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut MainMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut MainMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut MainMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut MainMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut MainMarkingVisitor, usize),
}

pub static MainMarkingVisitor_VTABLE: rt::Const<(rt::VTable<MainMarkingVisitor_vtable>,)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MainMarkingVisitor_vtable {
            destroy: MainMarkingVisitor::dtor,
            delete: |p0| unsafe {
                MainMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_4b202(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_d47ab(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitCustomWeakPointers(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_e919d(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_2fb80(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_594a5(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitTrustedPointer(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                )
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_77a5f(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_9ad4e(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitTrustedPointerTableEntry(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitJSDispatchTableEntry(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_9cb1f(
                    p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },
));

impl MainMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FullMarkingVisitorBase::<Self>::internal_dtor_9dc8e(this as *mut FullMarkingVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        FullMarkingVisitorBase::<Self>::internal_ctor_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_c5da1(
            this as *mut FullMarkingVisitorBase<Self>,
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) = &raw const MainMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
    }

    // Functions required by MarkingVisitorBase.

    #[inline]
    pub unsafe fn RecordSlot_CompressedHeapObjectSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_CompressedObjectSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_CompressedObjectSlot_1(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_1_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_ProtectedMaybeObjectSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_ProtectedMaybeObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot<T: Copy>(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_Tagged_HeapObject::<T>(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordRelocSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordRelocSlot(host, rinfo, target);
    }
}

impl MarkCompactCollector {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        Mutex::ctor(&raw mut (*this).mutex_);
        Semaphore::ctor(&raw mut (*this).page_parallel_job_semaphore_, 0);
        (*this).uses_shared_heap_ = Isolate::has_shared_space(Heap::isolate((*this).heap_));
        (*this).is_shared_space_isolate_ = Isolate::is_shared_space_isolate(Heap::isolate((*this).heap_));
        (*this).compacting_ = false;
        (*this).black_allocation_ = false;
        (*this).have_code_to_deoptimize_ = false;
        (*this).parallel_marking_ = false;
        MarkingWorklists::ctor(&raw mut (*this).marking_worklists_);
        (*this).local_marking_worklists_ = __Cr_unique_ptr_Local_3566e::new_157();
        WeakObjects::ctor(&raw mut (*this).weak_objects_);
        (*this).marking_visitor_ = unique_ptr_MainMarkingVisitor::new_157();
        (*this).local_weak_objects_ = __Cr_unique_ptr_Local_e0e41::new_157();
        (*this).native_context_stats_ = NativeContextStats::new();
        (*this).evacuation_candidates_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).old_space_evacuation_pages_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).new_space_evacuation_pages_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).aborted_evacuation_candidates_due_to_oom_ = vector_pair_usize_NormalPage_ptr::new();
        (*this).aborted_evacuation_candidates_due_to_flags_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).promoted_large_pages_ = vector_LargePage_ptr::new();
        (*this).aborted_evacuation_candidates_due_to_running_code_ =
            flat_hash_set_NormalPage_ptr_31cc::absl_new_5aaa5();
        (*this).key_to_values_ = flat_hash_map_3705::absl_new_e2136();
        (*this).marking_state_ = Heap::marking_state((*this).heap_);
        (*this).non_atomic_marking_state_ = Heap::non_atomic_marking_state((*this).heap_);
        (*this).sweeper_ = Heap::sweeper((*this).heap_);
        (*this).epoch_ = 0;
        (*this).code_flush_mode_ = EnumSet::<i32, i32>::base_new_a428f();
        (*this).empty_new_space_pages_to_be_swept_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).use_background_threads_in_cycle_ = false;
        (*this).in_conservative_stack_scanning_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).empty_new_space_pages_to_be_swept_);
        flat_hash_map_3705::absl_dtor_2a93b(&raw mut (*this).key_to_values_);
        flat_hash_set_NormalPage_ptr_31cc::absl_dtor_9d6e1(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_,
        );
        vector_LargePage_ptr::__Cr_dtor_6810b(&raw mut (*this).promoted_large_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).aborted_evacuation_candidates_due_to_flags_);
        vector_pair_usize_NormalPage_ptr::__Cr_dtor_6810b(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).new_space_evacuation_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).old_space_evacuation_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).evacuation_candidates_);
        NativeContextStats::dtor(&raw mut (*this).native_context_stats_);
        __Cr_unique_ptr_Local_e0e41::__Cr_dtor_61deb(&raw mut (*this).local_weak_objects_);
        unique_ptr_MainMarkingVisitor::__Cr_dtor_6268d(&raw mut (*this).marking_visitor_);
        WeakObjects::dtor(&raw mut (*this).weak_objects_);
        __Cr_unique_ptr_Local_3566e::__Cr_dtor_12a3c(&raw mut (*this).local_marking_worklists_);
        MarkingWorklists::dtor(&raw mut (*this).marking_worklists_);
        Semaphore::dtor(&raw mut (*this).page_parallel_job_semaphore_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn TearDown(this: *mut Self) {
        if IncrementalMarking::IsMajorMarking(Heap::incremental_marking((*this).heap_)) {
            MarkingWorklists_Local::Publish((*this).local_marking_worklists_.op_arrow());
            MarkingBarrier::PublishIfNeeded(LocalHeap::marking_barrier((*(*this).heap_).main_thread_local_heap_));
            // Marking barriers of LocalHeaps will be published in their destructors.
            MarkingWorklists::Clear(&raw mut (*this).marking_worklists_);
            WeakObjects_Local::Publish(Self::local_weak_objects(this));
            WeakObjects::Clear(Self::weak_objects(this));
        }
    }

    pub unsafe fn AddEvacuationCandidate(this: *mut Self, p: *mut NormalPage) {
        if (*v8_flags.p()).trace_evacuation_candidates.to_bool() {
            PrintIsolate(
                Heap::isolate((*this).heap_) as *mut rt::c_void,
                c"Evacuation candidate: Free bytes: %6zu. Free Lists length: %4d.\n".as_ptr(),
                rt::va!(
                    BasePage::area_size(p as *const BasePage)
                        .wrapping_sub(BasePage::allocated_bytes(p as *const BasePage)),
                    MutablePage::ComputeFreeListsLength(p as *mut MutablePage)
                ),
            );
        }
        NormalPage::MarkEvacuationCandidate(p);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_7444b(&raw mut (*this).evacuation_candidates_, p);
    }
}

pub unsafe fn TraceFragmentation(space: *mut PagedSpace) {
    let number_of_pages = PagedSpaceBase::CountTotalPages(space as *const PagedSpaceBase);
    let reserved = number_of_pages.wrapping_mul(PagedSpaceBase::AreaSize(space as *const PagedSpaceBase)) as isize;
    let free = reserved.wrapping_sub(Space::SizeOfObjects(space as *const Space) as isize);
    PrintF(
        c"[%s]: %d pages, %d (%.1f%%) free\n".as_ptr(),
        rt::va!(
            ToString_AllocationSpace(BaseSpace::identity(space as *const BaseSpace)),
            number_of_pages,
            free as i32,
            free as f64 * 1e02 / reserved as f64
        ),
    );
}

impl MarkCompactCollector {
    /// Returns whether compaction is running.
    pub unsafe fn StartCompaction(this: *mut Self, mode: MarkCompactCollector_StartCompactionMode) -> bool {
        // Bailouts for completely disabled compaction.
        if !(*v8_flags.p()).compact.to_bool() || Isolate::serializer_enabled(Heap::isolate((*this).heap_)) {
            return false;
        }
        // We perform compaction when any of the following conditions are met:
        // 1) The 'compaction_on_regular_gcs' flag is enabled.
        // 2) A compaction testing or stress mode is enabled.
        // 3) We are in a memory reduction garbage collection.
        // 4) We should optimize for memory usage.
        if !(*v8_flags.p()).compaction_on_regular_gcs.to_bool()
            && !(*v8_flags.p()).compact_on_every_full_gc.to_bool()
            && !(*v8_flags.p()).stress_compaction.to_bool()
            && !(*v8_flags.p()).stress_compaction_random.to_bool()
            && !(*v8_flags.p()).manual_evacuation_candidates_selection.to_bool()
            && !Heap::ShouldReduceMemory((*this).heap_)
            && !Heap::ShouldOptimizeForMemoryUsage((*this).heap_)
        {
            return false;
        }
        // For --no-compact-with-stack we can bail out for atomic GCs with a stack
        // present. For non-atomic GCs the final atomic pause could still be triggered
        // from a task.
        if !(*v8_flags.p()).compact_with_stack.to_bool()
            && mode == mark_compact_collector_start_compaction_mode::kAtomic
            && Heap::IsGCWithStack((*this).heap_)
        {
            return false;
        }
        Self::CollectEvacuationCandidates(this, Heap::old_space((*this).heap_) as *mut PagedSpace);
        // Don't compact shared space when CSS is enabled, since there may be
        // DirectHandles on stacks of client isolates.
        if Heap::ConservativeStackScanningModeForMajorGC((*this).heap_) != heap_stack_scan_mode::kFull
            && !Heap::shared_space((*this).heap_).is_null()
        {
            Self::CollectEvacuationCandidates(this, Heap::shared_space((*this).heap_) as *mut PagedSpace);
        }
        Self::CollectEvacuationCandidates(this, Heap::trusted_space((*this).heap_) as *mut PagedSpace);
        if Isolate::AllowsCodeCompaction(Heap::isolate((*this).heap_)) {
            Self::CollectEvacuationCandidates(this, Heap::code_space((*this).heap_) as *mut PagedSpace);
        } else if (*v8_flags.p()).trace_fragmentation.to_bool() {
            TraceFragmentation(Heap::code_space((*this).heap_) as *mut PagedSpace);
        }
        (*this).compacting_ = !__Cr_vector_NormalPage_ptr_f8e8a::empty(&raw const (*this).evacuation_candidates_);
        (*this).compacting_
    }
}

/// Helper function to get the bytecode flushing mode based on the flags. This
/// is required because it is not safe to access flags in concurrent marker.
pub unsafe fn GetCodeFlushMode(isolate: *mut Isolate) -> EnumSet<i32, i32> {
    if Isolate::disable_bytecode_flushing(isolate) {
        return EnumSet::<i32, i32>::base_new_a428f();
    }
    let mut code_flush_mode = EnumSet::<i32, i32>::base_new_a428f();
    if (*v8_flags.p()).flush_bytecode.to_bool() {
        EnumSet::<i32, i32>::base_Add_T_6b3dd(&raw mut code_flush_mode, code_flush_mode::kFlushBytecode);
    }
    if (*v8_flags.p()).flush_baseline_code.to_bool() {
        EnumSet::<i32, i32>::base_Add_T_6b3dd(&raw mut code_flush_mode, code_flush_mode::kFlushBaselineCode);
    }
    if (*v8_flags.p()).stress_flush_code.to_bool() {
        // This is to check tests accidentally don't miss out on adding either flush
        // bytecode or flush code along with stress flush code. stress_flush_code
        // doesn't do anything if either one of them isn't enabled.
        EnumSet::<i32, i32>::base_Add_T_6b3dd(&raw mut code_flush_mode, code_flush_mode::kForceFlush);
    }
    if Heap::IsLastResortGC(Isolate::heap(isolate)) {
        EnumSet::<i32, i32>::base_Add_T_6b3dd(&raw mut code_flush_mode, code_flush_mode::kForceFlush);
    }
    code_flush_mode
}

impl MarkCompactCollector {
    pub unsafe fn StartMarking(
        this: *mut Self,
        mut schedule: shared_ptr<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>,
    ) {
        let _schedule = rt::guard(&raw mut schedule);
        // The state for background thread is saved here and maintained for the whole
        // GC cycle. Both CppHeap and regular V8 heap will refer to this flag.
        (*this).use_background_threads_in_cycle_ = Heap::ShouldUseBackgroundThreads((*this).heap_);
        if FlagValues::sticky_mark_bits.to_bool() {
            Heap::Unmark(Self::heap(this));
        }
        // We can clear this remembered set once we start incremental marking. During
        // incremental marking the markers will record ephemeron keys in OLD_TO_NEW
        // instead.
        unordered_map_5a3f::__Cr_clear_0eba2(EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set(
            (*this).heap_,
        )));
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_12022 },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
        >(Heap::young_external_pointer_space((*this).heap_)
            as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>);
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_12022 },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
        >(Heap::old_external_pointer_space((*this).heap_)
            as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>);
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_c40f8 },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntrySize_8e0f6 },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db },
        >(Heap::cpp_heap_pointer_space((*this).heap_)
            as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>);
        if Isolate::owns_shareable_data(Heap::isolate((*this).heap_)) {
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StartCompactingIfNeeded::<
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_12022 },
                { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
            >(Isolate::shared_external_pointer_space(Heap::isolate((*this).heap_))
                as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>);
        }
        // CppHeap's marker must be initialized before the V8 marker to allow
        // exchanging of worklists.
        {
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(Self::heap(this)),
                GCTracer_Scope::MC_MARK_EMBEDDER_PROLOGUE,
                thread_kind::kMain,
            ));
            CppHeap::InitializeMarking(
                CppHeap::From(Heap::cpp_heap((*this).heap_)),
                collection_type::kMajor,
                shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::__Cr_new_T_d58d3(schedule),
                Flags::<u8, u8>::base_new_T_a7beb(CppHeap::kNoFlags),
            );
        }
        rt::local!(contexts, vector_ElementOfImplCorpusType);
        MemoryMeasurement::StartProcessing(contexts, Heap::memory_measurement((*this).heap_));
        let _contexts = rt::guard(contexts);
        if (*v8_flags.p()).stress_per_context_marking_worklist.to_bool() {
            vector_ElementOfImplCorpusType::__Cr_clear_b473f(contexts);
            let _handle_scope = rt::scoped(HandleScope::new(Heap::isolate((*this).heap_)));
            {
                rt::local!(range_1, vector_Handle_NativeContext);
                Heap::FindAllNativeContexts(range_1, (*this).heap_);
                let _range_1 = rt::guard(range_1);
                for context in rt::values(
                    vector_Handle_NativeContext::begin(range_1).__i_,
                    vector_Handle_NativeContext::end(range_1).__i_,
                ) {
                    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(
                        contexts,
                        HeapObject::ptr(context.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                    );
                }
            }
        }
        GCTracer::NotifyMarkingStart(Heap::tracer((*this).heap_));
        (*this).code_flush_mode_ = GetCodeFlushMode(Heap::isolate((*this).heap_));
        MarkingWorklists::CreateContextWorklists(&raw mut (*this).marking_worklists_, contexts);
        __Cr_unique_ptr_Local_3566e::__Cr_op_assign_unique_ptr_Local_ref_b63d2(
            &raw mut (*this).local_marking_worklists_,
            &mut rt::scoped(make_unique_Local_da1e(
                &raw mut (*this).marking_worklists_,
                &mut rt::scoped(CppHeap::CreateCppMarkingStateForMutatorThread(CppHeap::From(
                    (*(*this).heap_).cpp_heap_,
                )))
                .0,
            ))
            .0,
        );
        __Cr_unique_ptr_Local_e0e41::__Cr_op_assign_unique_ptr_Local_ref_70cdc(
            &raw mut (*this).local_weak_objects_,
            &mut rt::scoped(make_unique_Local_0(Self::weak_objects(this))).0,
        );
        unique_ptr_MainMarkingVisitor::op_assign_unique_ptr_MainMarkingVisitor_ref(
            &raw mut (*this).marking_visitor_,
            &mut rt::scoped(make_unique_MainMarkingVisitor_0(
                (*this).local_marking_worklists_.get(),
                (*this).local_weak_objects_.get(),
                (*this).heap_,
                Self::epoch(this),
                Self::code_flush_mode(this),
                Heap::ShouldCurrentGCKeepAgesUnchanged((*this).heap_),
                GCTracer::CodeFlushingIncrease(Heap::tracer((*this).heap_)),
            ))
            .0,
        );
        // This method evicts SFIs with flushed bytecode from the cache before
        // iterating the compilation cache as part of the root set. SFIs that get
        // flushed in this GC cycle will get evicted out of the cache in the next GC
        // cycle. The SFI will remain in the cache until then and may remain in the
        // cache even longer in case the SFI is re-compiled.
        CompilationCache::MarkCompactPrologue(Isolate::compilation_cache(Heap::isolate((*this).heap_)));
    }

    pub unsafe fn MaybeEnableBackgroundThreadsInCycle(this: *mut Self, origin: MarkCompactCollector_CallOrigin) {
        if (*v8_flags.p()).concurrent_marking.to_bool() && !(*this).use_background_threads_in_cycle_ {
            // With --parallel_pause_for_gc_in_background we force background threads in
            // the atomic pause.
            let force_background_threads = (*v8_flags.p()).parallel_pause_for_gc_in_background.to_bool()
                && origin == mark_compact_collector_call_origin::kAtomicGC;
            (*this).use_background_threads_in_cycle_ =
                force_background_threads || Heap::ShouldUseBackgroundThreads(Self::heap(this));
            if (*this).use_background_threads_in_cycle_ {
                ConcurrentMarking::RescheduleJobIfNeeded(
                    Heap::concurrent_marking((*this).heap_),
                    garbage_collector::MARK_COMPACTOR,
                    task_priority::kUserVisible,
                );
                CppHeap::ReEnableConcurrentMarking(CppHeap::From((*(*this).heap_).cpp_heap_));
            }
        }
    }

    /// Performs a global garbage collection.
    pub unsafe fn CollectGarbage(this: *mut Self) {
        // Make sure that Prepare() has been called. The individual steps below will
        // update the state as they proceed.
        Self::MaybeEnableBackgroundThreadsInCycle(this, mark_compact_collector_call_origin::kAtomicGC);
        Self::MarkLiveObjects(this);
        CppHeap::ProcessCrossThreadWeakness(CppHeap::From((*(*this).heap_).cpp_heap_));
        // This will walk dead object graphs and so requires that all references are
        // still intact.
        Self::RecordObjectStats(this);
        Self::ClearNonLiveReferences(this);
        Self::VerifyMarking(this);
        CppHeap::FinishMarkingAndProcessWeakness(CppHeap::From((*(*this).heap_).cpp_heap_));
        MemoryMeasurement::FinishProcessing(
            Heap::memory_measurement((*this).heap_),
            &raw const (*this).native_context_stats_,
        );
        Self::Sweep(this);
        Self::Evacuate(this);
        Self::Finish(this);
    }

    pub unsafe fn ComputeEvacuationHeuristics(
        this: *mut Self,
        area_size: usize,
        target_fragmentation_percent: *mut i32,
        max_evacuated_bytes: *mut usize,
    ) {
        // For memory reducing and optimize for memory mode we directly define both
        // constants.
        let kTargetFragmentationPercentForReduceMemory =
            (*v8_flags.p()).compaction_target_fragmentation_percent_for_reduce_memory.to_i32();
        let kMaxEvacuatedBytesForReduceMemory =
            (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory.to_i32().wrapping_mul(MB) as usize;
        let kTargetFragmentationPercentForOptimizeMemory =
            (*v8_flags.p()).compaction_target_fragmentation_percent_for_optimize_memory.to_i32();
        let kMaxEvacuatedBytesForOptimizeMemory =
            (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_optimize_memory.to_i32().wrapping_mul(MB) as usize;
        // For regular mode (which is latency critical) we define less aggressive
        // defaults to start and switch to a trace-based (using compaction speed)
        // approach as soon as we have enough samples.
        let kTargetFragmentationPercent: i32 = 70;
        let kMaxEvacuatedBytes = (*v8_flags.p()).compaction_max_evacuated_bytes_mb.to_i32().wrapping_mul(MB) as usize;
        // Time to take for a single area (=payload of page). Used as soon as there
        // exist enough compaction speed samples.
        let kTargetMsPerArea = 0.5f64 as f32;
        if Heap::ShouldReduceMemory((*this).heap_) {
            *target_fragmentation_percent = kTargetFragmentationPercentForReduceMemory;
            *max_evacuated_bytes = kMaxEvacuatedBytesForReduceMemory;
        } else if Heap::ShouldOptimizeForMemoryUsage((*this).heap_) {
            *target_fragmentation_percent = kTargetFragmentationPercentForOptimizeMemory;
            *max_evacuated_bytes = kMaxEvacuatedBytesForOptimizeMemory;
        } else {
            let estimated_compaction_speed =
                GCTracer::CompactionSpeedInBytesPerMillisecond(Heap::tracer((*this).heap_));
            if estimated_compaction_speed.base.base.base.base.base.__Cr_has_value_const_bef97() {
                // Estimate the target fragmentation based on traced compaction speed
                // and a goal for a single page.
                let estimated_ms_per_area: f64 = 1.0
                    + area_size as f64
                        / *__Cr_optional_15d95::<f64>::__Cr_op_deref_const_d5249(&raw const estimated_compaction_speed);
                *target_fragmentation_percent =
                    rt::f64_to_i32(1e02 - (1e02 * kTargetMsPerArea) as f64 / estimated_ms_per_area);
                if *target_fragmentation_percent < kTargetFragmentationPercentForReduceMemory {
                    *target_fragmentation_percent = kTargetFragmentationPercentForReduceMemory;
                }
            } else {
                *target_fragmentation_percent = kTargetFragmentationPercent;
            }
            *max_evacuated_bytes = kMaxEvacuatedBytes;
        }
    }

    pub unsafe fn CollectEvacuationCandidates(this: *mut Self, space: *mut PagedSpace) {
        let number_of_pages = PagedSpaceBase::CountTotalPages(space as *const PagedSpaceBase);
        let area_size = PagedSpaceBase::AreaSize(space as *const PagedSpaceBase) as usize;
        let in_standard_path = !((*v8_flags.p()).manual_evacuation_candidates_selection.to_bool()
            || (*v8_flags.p()).stress_compaction_random.to_bool()
            || (*v8_flags.p()).stress_compaction.to_bool()
            || (*v8_flags.p()).compact_on_every_full_gc.to_bool());
        // Those variables will only be initialized if |in_standard_path|, and are not
        // used otherwise.
        let mut max_evacuated_bytes: usize = 0;
        let mut target_fragmentation_percent: i32 = 0;
        let mut free_bytes_threshold: usize = 0;
        if in_standard_path {
            // We use two conditions to decide whether a page qualifies as an evacuation
            // candidate, or not:
            // * Target fragmentation: How fragmented is a page, i.e., how is the ratio
            //   between live bytes and capacity of this page (= area).
            // * Evacuation quota: A global quota determining how much bytes should be
            //   compacted.
            Self::ComputeEvacuationHeuristics(
                this,
                area_size,
                &raw mut target_fragmentation_percent,
                &raw mut max_evacuated_bytes,
            );
            free_bytes_threshold = (target_fragmentation_percent as usize).wrapping_mul(area_size / 100);
        }
        // Pairs of (live_bytes_in_page, page).
        let mut pages = vector_pair_usize_NormalPage_ptr::new();
        let _pages = rt::guard(&raw mut pages);
        vector_pair_usize_NormalPage_ptr::__Cr_reserve_usize_4df19(&raw mut pages, number_of_pages as usize);
        let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            'next: {
                let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
                if BasePage::never_evacuate(p as *const BasePage) || !BasePage::CanAllocateOnChunk(p as *const BasePage)
                {
                    break 'next;
                }
                if BasePage::is_pinned_for_testing(p as *const BasePage) {
                    break 'next;
                }
                // Invariant: Evacuation candidates are just created when marking is
                // started. This means that sweeping has finished. Furthermore, at the end
                // of a GC all evacuation candidates are cleared and their slot buffers are
                // released.
                rt::check!(
                    !BasePage::is_evacuation_candidate(p as *const BasePage),
                    V8_Fatal,
                    c"!p->is_evacuation_candidate()"
                );
                rt::check!(
                    MutablePage::internal_slot_set_127_3b083::<2>(p as *mut MutablePage).is_null(),
                    V8_Fatal,
                    c"(p->slot_set<OLD_TO_OLD>()) == nullptr"
                );
                rt::check!(
                    MutablePage::internal_typed_slot_set_140_b3f8d::<2>(p as *mut MutablePage).is_null(),
                    V8_Fatal,
                    c"(p->typed_slot_set<OLD_TO_OLD>()) == nullptr"
                );
                rt::check!(MutablePage::SweepingDone(p as *const MutablePage), V8_Fatal, c"p->SweepingDone()");
                if in_standard_path {
                    // Only the pages with at more than |free_bytes_threshold| free bytes are
                    // considered for evacuation.
                    if area_size.wrapping_sub(BasePage::allocated_bytes(p as *const BasePage)) >= free_bytes_threshold {
                        vector_pair_usize_NormalPage_ptr::__Cr_push_back_T_780bf(
                            &raw mut pages,
                            __Cr_make_pair_T_T_525_9be21::<usize, *mut NormalPage>(
                                BasePage::allocated_bytes(p as *const BasePage),
                                p,
                            ),
                        );
                    }
                } else {
                    vector_pair_usize_NormalPage_ptr::__Cr_push_back_T_780bf(
                        &raw mut pages,
                        __Cr_make_pair_T_T_525_9be21::<usize, *mut NormalPage>(
                            BasePage::allocated_bytes(p as *const BasePage),
                            p,
                        ),
                    );
                }
            }
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        let mut candidate_count: i32 = 0;
        let mut total_live_bytes: usize = 0;
        let reduce_memory = Heap::ShouldReduceMemory((*this).heap_);
        if (*v8_flags.p()).manual_evacuation_candidates_selection.to_bool() {
            let mut i: usize = 0;
            while i < vector_pair_usize_NormalPage_ptr::size(&raw const pages) {
                let p = (*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).second;
                if BasePage::is_forced_evacuation_candidate_for_testing(p as *const BasePage) {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes = total_live_bytes
                        .wrapping_add((*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).first);
                    BasePage::set_forced_evacuation_candidate_for_testing(p as *mut BasePage, false);
                    Self::AddEvacuationCandidate(this, p);
                }
                i = i.wrapping_add(1);
            }
        } else if (*v8_flags.p()).stress_compaction_random.to_bool() {
            let fraction = RandomNumberGenerator::NextDouble(Isolate::fuzzer_rng(Heap::isolate((*this).heap_)));
            let pages_to_mark_count: usize = rt::f64_to_usize(
                fraction * vector_pair_usize_NormalPage_ptr::size(&raw const pages).wrapping_add(1) as f64,
            );
            {
                rt::local!(range_2, vector_ElementOfImplCorpusType);
                RandomNumberGenerator::NextSample(
                    range_2,
                    Isolate::fuzzer_rng(Heap::isolate((*this).heap_)),
                    vector_pair_usize_NormalPage_ptr::size(&raw const pages),
                    pages_to_mark_count,
                );
                let _range_2 = rt::guard(range_2);
                for i in rt::values(
                    vector_ElementOfImplCorpusType::begin(range_2).__i_,
                    vector_ElementOfImplCorpusType::end(range_2).__i_,
                ) {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes = total_live_bytes
                        .wrapping_add((*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).first);
                    Self::AddEvacuationCandidate(
                        this,
                        (*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).second,
                    );
                }
            }
        } else if (*v8_flags.p()).stress_compaction.to_bool() {
            let mut i: usize = 0;
            while i < vector_pair_usize_NormalPage_ptr::size(&raw const pages) {
                let p = (*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).second;
                candidate_count = candidate_count.wrapping_add(1);
                total_live_bytes = total_live_bytes
                    .wrapping_add((*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).first);
                Self::AddEvacuationCandidate(this, p);
                i = i.wrapping_add(1);
            }
        } else {
            // The following approach determines the pages that should be evacuated.
            //
            // Sort pages from the most free to the least free, then select
            // the first n pages for evacuation such that:
            // - the total size of evacuated objects does not exceed the specified
            // limit.
            // - fragmentation of (n+1)-th page does not exceed the specified limit.
            sort_49a0(
                vector_pair_usize_NormalPage_ptr::begin(&raw mut pages),
                vector_pair_usize_NormalPage_ptr::end(&raw mut pages),
                MarkCompactCollector_CollectEvacuationCandidates_Lambda { _empty: 0 },
            );
            let mut i: usize = 0;
            while i < vector_pair_usize_NormalPage_ptr::size(&raw const pages) {
                let live_bytes = (*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i)).first;
                if (*v8_flags.p()).compact_on_every_full_gc.to_bool()
                    || total_live_bytes.wrapping_add(live_bytes) <= max_evacuated_bytes
                {
                    candidate_count = candidate_count.wrapping_add(1);
                    total_live_bytes = total_live_bytes.wrapping_add(live_bytes);
                }
                if (*v8_flags.p()).trace_fragmentation_verbose.to_bool() {
                    PrintIsolate(Heap::isolate((*this).heap_) as *mut rt::c_void, c"compaction-selection-page: space=%s free_bytes_page=%zu fragmentation_limit_kb=%zu fragmentation_limit_percent=%d sum_compaction_kb=%zu compaction_limit_kb=%zu\n".as_ptr(), rt::va!(ToString_AllocationSpace(BaseSpace::identity(space as *const BaseSpace)), area_size.wrapping_sub(live_bytes) / KB as usize, free_bytes_threshold / KB as usize, target_fragmentation_percent, total_live_bytes / KB as usize, max_evacuated_bytes / KB as usize));
                }
                i = i.wrapping_add(1);
            }
            // How many pages we will allocated for the evacuated objects
            // in the worst case: ceil(total_live_bytes / area_size)
            let estimated_new_pages =
                rt::div(total_live_bytes.wrapping_add(area_size).wrapping_sub(1), area_size) as i32;
            let estimated_released_pages = candidate_count.wrapping_sub(estimated_new_pages);
            // Avoid (compact -> expand) cycles.
            if estimated_released_pages == 0 && !(*v8_flags.p()).compact_on_every_full_gc.to_bool() {
                candidate_count = 0;
            }
            for i in 0..candidate_count {
                Self::AddEvacuationCandidate(
                    this,
                    (*vector_pair_usize_NormalPage_ptr::op_index(&raw mut pages, i as usize)).second,
                );
            }
        }
        if (*v8_flags.p()).trace_fragmentation.to_bool() {
            PrintIsolate(
                Heap::isolate((*this).heap_) as *mut rt::c_void,
                c"compaction-selection: space=%s reduce_memory=%d pages=%d total_live_bytes=%zu\n".as_ptr(),
                rt::va!(
                    ToString_AllocationSpace(BaseSpace::identity(space as *const BaseSpace)),
                    reduce_memory as i32,
                    candidate_count,
                    total_live_bytes / KB as usize
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_CollectEvacuationCandidates_Lambda {
    pub _empty: u8,
}

impl MarkCompactCollector_CollectEvacuationCandidates_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: pair<usize, *mut NormalPage>, b: pair<usize, *mut NormalPage>) -> bool {
        a.first < b.first
    }
}

impl MarkCompactCollector {
    /// Prepares for GC by resetting relocation info in old and map spaces and
    /// choosing spaces to compact.
    pub unsafe fn Prepare(this: *mut Self) {
        if !IncrementalMarking::IsMarking(Heap::incremental_marking((*this).heap_)) {
            Self::StartCompaction(this, mark_compact_collector_start_compaction_mode::kAtomic);
            Self::StartMarking(
                this,
                shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::__Cr_new_2f63b(),
            );
            {
                let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::MC_MARK_EMBEDDER_PROLOGUE,
                    thread_kind::kMain,
                ));
                // `StartMarking()` immediately starts marking which requires V8 worklists
                // to be set up.
                CppHeap::StartMarking(CppHeap::From((*(*this).heap_).cpp_heap_));
            }
        }
        let new_space = Heap::new_space((*this).heap_);
        if !new_space.is_null() {
            ((**(new_space as *const *const NewSpace_vtable)).GarbageCollectionPrologue)(new_space);
        }
    }

    /// Stop concurrent marking (either by preempting it right away or waiting for
    /// it to complete as requested by |stop_request|).
    pub unsafe fn FinishConcurrentMarking(this: *mut Self) {
        // FinishConcurrentMarking is called for both, concurrent and parallel,
        // marking. It is safe to call this function when tasks are already finished.
        if (*v8_flags.p()).parallel_marking.to_bool() || (*v8_flags.p()).concurrent_marking.to_bool() {
            ConcurrentMarking::Join(Heap::concurrent_marking((*this).heap_));
            ConcurrentMarking::FlushMemoryChunkData(Heap::concurrent_marking((*this).heap_));
            ConcurrentMarking::FlushNativeContexts(
                Heap::concurrent_marking((*this).heap_),
                &raw mut (*this).native_context_stats_,
            );
        }
        CppHeap::FinishConcurrentMarkingIfNeeded(CppHeap::From((*(*this).heap_).cpp_heap_));
    }

    pub unsafe fn VerifyMarking(this: *mut Self) {
        rt::check!(
            MarkingWorklists_Local::IsEmpty((*this).local_marking_worklists_.op_arrow()),
            V8_Fatal,
            c"local_marking_worklists_->IsEmpty()"
        );
    }
}

pub unsafe fn ShrinkPagesToObjectSizes(heap: *mut Heap, space: *mut OldLargeObjectSpace) {
    let mut surviving_object_size: usize = 0;
    let mut it = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
    while it.internal_op_ne_T_const_55b61(LargeObjectSpace::end(space as *mut LargeObjectSpace)) {
        let current =
            PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(
                &mut PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_post_inc_i32_b3744(&raw mut it, 0),
            );
        let object = LargePage::GetObject(current);
        let object_size = HeapObject::Size(object.op_arrow()) as usize;
        LargeObjectSpace::ShrinkPageToObjectSize(space as *mut LargeObjectSpace, current, object, object_size);
        surviving_object_size = surviving_object_size.wrapping_add(object_size);
    }
    LargeObjectSpace::set_objects_size(space as *mut LargeObjectSpace, surviving_object_size);
}

impl MarkCompactCollector {
    /// Finishes GC, performs heap verification if enabled.
    pub unsafe fn Finish(this: *mut Self) {
        {
            let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP,
                thread_kind::kMain,
            ));
            // Delay releasing empty new space pages and dead new large object pages
            // until after pointer updating is done because dead old space objects may
            // have slots pointing to these pages and will need to be updated.
            if !__Cr_vector_NormalPage_ptr_f8e8a::empty(&raw const (*this).empty_new_space_pages_to_be_swept_) {
                let _sweep_scope = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::MC_SWEEP_NEW,
                    thread_kind::kMain,
                ));
                for p in rt::values(
                    __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).empty_new_space_pages_to_be_swept_).__i_,
                    __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).empty_new_space_pages_to_be_swept_).__i_,
                ) {
                    // Sweeping empty pages already relinks them to the freelist.
                    Sweeper::SweepEmptyNewSpacePage((*this).sweeper_, p);
                }
                __Cr_vector_NormalPage_ptr_f8e8a::__Cr_clear_b473f(&raw mut (*this).empty_new_space_pages_to_be_swept_);
            }
            if !Heap::new_lo_space((*this).heap_).is_null() {
                let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::MC_SWEEP_NEW_LO,
                    thread_kind::kMain,
                ));
                Self::SweepLargeSpace(this, Heap::new_lo_space((*this).heap_) as *mut LargeObjectSpace);
            }
        }
        if !Heap::new_space((*this).heap_).is_null() {
            let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE,
                thread_kind::kMain,
            ));
            let _gc_tracer_scope5 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_REBALANCE,
                thread_kind::kMain,
            ));
            Heap::ResizeNewSpace((*this).heap_);
        }
        let _gc_tracer_scope6 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), GCTracer_Scope::MC_FINISH, thread_kind::kMain));
        if !Heap::new_space((*this).heap_).is_null() {
            let this_1 = Heap::new_space((*this).heap_);
            ((**(this_1 as *const *const NewSpace_vtable)).GarbageCollectionEpilogue)(this_1);
        }
        let isolate = Heap::isolate((*this).heap_);
        GlobalHandles::ClearListOfYoungNodes(Isolate::global_handles(isolate));
        Self::SweepArrayBufferExtensions(this);
        unique_ptr_MainMarkingVisitor::reset_MainMarkingVisitor_ptr(
            &raw mut (*this).marking_visitor_,
            std::ptr::null_mut::<MainMarkingVisitor>(),
        );
        __Cr_unique_ptr_Local_3566e::__Cr_reset_Local_ptr_9d447(
            &raw mut (*this).local_marking_worklists_,
            std::ptr::null_mut::<MarkingWorklists_Local>(),
        );
        MarkingWorklists::ReleaseContextWorklists(&raw mut (*this).marking_worklists_);
        NativeContextStats::Clear(&raw mut (*this).native_context_stats_);
        raw_hash_set_3740::container_internal_clear_720fe(&raw mut (*this).key_to_values_.base.base);
        rt::check!(
            Worklist::<Ephemeron, 64>::IsEmpty(&raw const (*this).weak_objects_.current_ephemerons),
            V8_Fatal,
            c"weak_objects_.current_ephemerons.IsEmpty()"
        );
        Worklist_Local::<Ephemeron, 64>::Publish(
            &raw mut (*(*this).local_weak_objects_.op_arrow()).next_ephemerons_local,
        );
        __Cr_unique_ptr_Local_e0e41::__Cr_reset_Local_ptr_bfa65(
            &raw mut (*this).local_weak_objects_,
            std::ptr::null_mut::<WeakObjects_Local>(),
        );
        Worklist::<Ephemeron, 64>::Clear(&raw mut (*this).weak_objects_.next_ephemerons);
        Sweeper::StartMajorSweeperTasks((*this).sweeper_);
        // Release delayed pages now that the pointer-update phase is done.
        MemoryAllocator::ReleaseDelayedPages(Heap::memory_allocator((*this).heap_));
        // Shrink pages if possible after processing and filtering slots.
        ShrinkPagesToObjectSizes((*this).heap_, Heap::lo_space((*this).heap_));
        // Ensure that the GC and the incremental marking phase keep this remembered
        // set empty.
        if (*this).have_code_to_deoptimize_ {
            // Some code objects were marked for deoptimization during the GC.
            Deoptimizer::DeoptimizeMarkedCode(isolate);
            (*this).have_code_to_deoptimize_ = false;
        }
    }

    /// Free unmarked ArrayBufferExtensions.
    pub unsafe fn SweepArrayBufferExtensions(this: *mut Self) {
        ArrayBufferSweeper::RequestSweep(
            Heap::array_buffer_sweeper((*this).heap_),
            array_buffer_sweeper_sweeping_type::kFull,
            array_buffer_sweeper_treat_all_young_as_promoted::kYes,
        );
    }
}

/// This visitor is used to visit the body of special objects held alive by
/// other roots.
///
/// It is currently used for
/// - InstructionStream held alive by the top optimized frame. This code cannot
/// be deoptimized and thus have to be kept alive in an isolate way, i.e., it
/// should not keep alive other code objects reachable through the weak list but
/// they should keep alive its embedded pointers (which would otherwise be
/// dropped).
/// - Prefix of the string table.
/// - If V8_COMPRESS_POINTERS, client Isolates' waiter queue node
/// ExternalPointer_t in shared Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_CustomRootBodyMarkingVisitor {
    pub base: ObjectVisitorWithCageBases,
    pub collector_: *mut MarkCompactCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_CustomRootBodyMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor),
    pub delete: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference:
        unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference:
        unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer:
        unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(
        *mut MarkCompactCollector_CustomRootBodyMarkingVisitor,
        usize,
        TrustedPointerSlot,
        TrustedPointerMode,
    ),
    pub VisitProtectedPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut MarkCompactCollector_CustomRootBodyMarkingVisitor, usize),
}

pub static MarkCompactCollector_CustomRootBodyMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkCompactCollector_CustomRootBodyMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactCollector_CustomRootBodyMarkingVisitor_vtable {
        destroy: MarkCompactCollector_CustomRootBodyMarkingVisitor::dtor,
        delete: |p0| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitInstructionStreamPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitCustomWeakPointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitCodeTarget: |p0, p1, p2| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitExternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitExternalPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitJSDispatchTableEntry(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkCompactCollector_CustomRootBodyMarkingVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
        },
    },
},));

impl MarkCompactCollector_CustomRootBodyMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitorWithCageBases::dtor(this as *mut ObjectVisitorWithCageBases); }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::new_Isolate_ptr(Heap::isolate((*collector).heap_)),
            collector_: collector,
        };
        this.base.base.vptr =
            &raw const MarkCompactCollector_CustomRootBodyMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::MarkObject(
            this,
            p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases)),
        );
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        Self::MarkObject(this, Tagged_Object::new_TaggedImpl_1_usize(HeapObject::map(host.op_arrow()).base.base));
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            Self::MarkObject(
                this,
                p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(
                    this as *const ObjectVisitorWithCageBases,
                )),
            );
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        Self::MarkObject(
            this,
            slot.base.internal_load_PtrComprCageBase_const_d5823(ObjectVisitorWithCageBases::code_cage_base(
                this as *const ObjectVisitorWithCageBases,
            )),
        );
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        // At the moment, custom roots cannot contain weak pointers.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        Self::MarkObject(this, Tagged_Object::new_TaggedImpl_1_usize(target.base.base));
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        Self::MarkObject(this, Tagged_Object::new_TaggedImpl_1_usize(RelocInfo::target_object(rinfo).base));
    }

    #[inline]
    pub unsafe fn VisitJSDispatchTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        let jdt = Isolate::js_dispatch_table(Heap::isolate(MarkCompactCollector::heap((*this).collector_)));
        JSDispatchTable::Mark(jdt, handle);
        if !base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            Self::MarkObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(JSDispatchTable::GetCode(jdt, handle).base.base),
            );
        } else {
            // The only case we are allowed to see a zero handle installed here is if
            // the code is already marked deoptimized for cleared weak references.
        }
    }

    #[inline(always)]
    pub unsafe fn MarkObject(this: *mut Self, object: Tagged_Object) {
        if !IsHeapObject(object) {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let target_worklist =
            MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector_), heap_object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        MarkCompactCollector::MarkObject(
            (*this).collector_,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_SharedHeapObjectVisitor {
    pub base: HeapVisitor<MarkCompactCollector_SharedHeapObjectVisitor>,
    pub collector_: *mut MarkCompactCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_SharedHeapObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor),
    pub delete: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor),
    pub VisitPointers: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut MarkCompactCollector_SharedHeapObjectVisitor, usize),
}

pub static MarkCompactCollector_SharedHeapObjectVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkCompactCollector_SharedHeapObjectVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkCompactCollector_SharedHeapObjectVisitor_vtable {
        destroy: MarkCompactCollector_SharedHeapObjectVisitor::dtor,
        delete: |p0| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitInstructionStreamPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitCustomWeakPointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitCodeTarget: |p0, p1, p2| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitExternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitExternalPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
        },
    },
},));

impl MarkCompactCollector_SharedHeapObjectVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapVisitor::<Self>::internal_dtor_65c84(this as *mut HeapVisitor<Self>); }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self {
            base: HeapVisitor::<Self>::internal_new_Isolate_ptr_867e8(Heap::isolate((*collector).heap_)),
            collector_: collector,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MarkCompactCollector_SharedHeapObjectVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::CheckForSharedObject(
            this,
            host,
            p,
            p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        let object = p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base));
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            Self::CheckForSharedObject(
                this,
                host,
                CompressedObjectSlot::new_T::<CompressedMaybeObjectSlot>(p.base),
                Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        Self::CheckForSharedObject(
            this,
            host,
            HeapObject::map_slot(host.op_arrow()),
            Tagged_Object::new_TaggedImpl_1_usize(HeapObject::map(host.op_arrow()).base.base),
        );
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            Self::CheckForSharedObject(
                this,
                host,
                p,
                p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            );
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            // The map slot should be handled in VisitMapPointer.
            Self::VisitPointer_CompressedMaybeObjectSlot(this, host, p);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn CheckForSharedObject(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        object: Tagged_Object,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if !object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            return;
        }
        if !HeapLayout::InWritableSharedSpace(heap_object) {
            return;
        }
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        let host_page =
            SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(host_chunk), SourceLocation::CurrentIfDebug());
        // Temporarily record new-to-shared slots in the old-to-shared remembered
        // set so we don't need to iterate the page again later for updating the
        // references.
        RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_beedb::<3>(
            host_page,
            MemoryChunk::Offset(host_chunk, slot.base.address()),
        );
        if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector_), heap_object)
            .__Cr_to_bool_const_b2e93()
        {
            MarkCompactCollector::MarkRootObject(
                (*this).collector_,
                root::kClientHeap,
                heap_object,
                marking_helper_worklist_target::kRegular,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringTableCleaner {
    pub base: RootVisitor,
    pub heap_: *mut Heap,
    pub pointers_removed_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringTableCleaner_vtable {
    pub destroy: unsafe fn(*mut InternalizedStringTableCleaner),
    pub delete: unsafe fn(*mut InternalizedStringTableCleaner),
    pub VisitRootPointers: unsafe fn(*mut InternalizedStringTableCleaner, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut InternalizedStringTableCleaner, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut InternalizedStringTableCleaner, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut InternalizedStringTableCleaner, usize, usize),
    pub Synchronize: unsafe fn(*mut InternalizedStringTableCleaner, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const InternalizedStringTableCleaner) -> GarbageCollector,
}

pub static InternalizedStringTableCleaner_VTABLE: rt::Const<(rt::VTable<InternalizedStringTableCleaner_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InternalizedStringTableCleaner_vtable {
            destroy: InternalizedStringTableCleaner::dtor,
            delete: |p0| unsafe {
                InternalizedStringTableCleaner::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                InternalizedStringTableCleaner::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                InternalizedStringTableCleaner::VisitCompressedRootPointers(
                    p0,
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
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl InternalizedStringTableCleaner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap_: heap, pointers_removed_: 0 };
        this.base.vptr = &raw const InternalizedStringTableCleaner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        // Visit all HeapObject pointers in [start, end).
        let isolate = Heap::isolate((*this).heap_);
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            let o = p.base.internal_load_PtrComprCageBase_const_df077(PtrComprCageBase::new_Isolate_ptr(isolate));
            if IsHeapObject(o) {
                let heap_object = Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug());
                if MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
                    (*this).heap_,
                    Heap::marking_state((*this).heap_),
                    heap_object,
                ) {
                    (*this).pointers_removed_ = (*this).pointers_removed_.wrapping_add(1);
                    p.base.store(Tagged_Object::new_TaggedImpl_1_usize(StringTable::deleted_element().base));
                }
            }
            SlotBase_OffHeapObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base.base);
        }
    }

    #[inline]
    pub unsafe fn PointersRemoved(this: *const Self) -> i32 { (*this).pointers_removed_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTable {
    pub base: RootVisitor,
    pub visitor: MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTable_vtable {
    pub destroy: unsafe fn(*mut MarkExternalPointerFromExternalStringTable),
    pub delete: unsafe fn(*mut MarkExternalPointerFromExternalStringTable),
    pub VisitRootPointers: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, Root, *const i8, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, usize, usize),
    pub Synchronize: unsafe fn(*mut MarkExternalPointerFromExternalStringTable, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const MarkExternalPointerFromExternalStringTable) -> GarbageCollector,
}

pub static MarkExternalPointerFromExternalStringTable_VTABLE: rt::Const<(
    rt::VTable<MarkExternalPointerFromExternalStringTable_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkExternalPointerFromExternalStringTable_vtable {
        destroy: MarkExternalPointerFromExternalStringTable::dtor,
        delete: |p0| unsafe {
            MarkExternalPointerFromExternalStringTable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            MarkExternalPointerFromExternalStringTable::VisitRootPointers(
                p0,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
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
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
    },
},));

impl MarkExternalPointerFromExternalStringTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::dtor(&raw mut (*this).visitor);
        RootVisitor::dtor(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn new(shared_table: *mut ExternalPointerTable, space: *mut ExternalPointerTable_Space) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            visitor: MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::new(
                shared_table,
                space,
            ),
        };
        this.base.vptr = &raw const MarkExternalPointerFromExternalStringTable_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Visit all HeapObject pointers in [start, end).
        let mut p = start;
        while p.base.op_lt(end.base) {
            let o = p.op_deref();
            if IsHeapObject(o) {
                let heap_object = Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug());
                if IsExternalString_Tagged_HeapObject(heap_object) {
                    let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    );
                    ExternalString::VisitExternalPointers(
                        string.op_arrow(),
                        &raw mut (*this).visitor as *mut ObjectVisitor,
                    );
                } else {
                    // The original external string may have been internalized.
                }
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor {
    pub base: ObjectVisitor,
    pub table_: *mut ExternalPointerTable,
    pub space_: *mut ExternalPointerTable_Space,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor_vtable {
    pub destroy: unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor),
    pub delete: unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor),
    pub VisitPointers:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize, usize),
    pub VisitPointers_2:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitCustomWeakPointers:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize, usize),
    pub VisitPointer:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitPointer_2:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitCustomWeakPointer:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        i32,
        usize,
        usize,
    ),
    pub VisitCodeTarget: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        *mut RelocInfo,
    ),
    pub VisitEmbeddedPointer: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        *mut RelocInfo,
    ),
    pub VisitExternalReference: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        *mut RelocInfo,
    ),
    pub VisitInternalReference: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        *mut RelocInfo,
    ),
    pub VisitOffHeapTarget: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        *mut RelocInfo,
    ),
    pub VisitExternalPointer: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        ExternalPointerSlot,
    ),
    pub VisitCppHeapPointer:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        TrustedPointerSlot,
        TrustedPointerMode,
    ),
    pub VisitProtectedPointer:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitProtectedPointer_2:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(
        *mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor,
        usize,
        TrustedPointerSlot,
    ),
    pub VisitJSDispatchTableEntry:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize, u32),
    pub VisitMapPointer:
        unsafe fn(*mut MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor, usize),
}

pub static MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor_vtable {
        destroy: MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::dtor,
        delete: |p0| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::VisitPointers_CompressedMaybeObjectSlot(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::VisitInstructionStreamPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitCustomWeakPointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitCodeTarget: |p0, p1, p2| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::VisitCodeTarget(
                p0,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::VisitEmbeddedPointer(
                p0,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitExternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitExternalPointer: |p0, p1, p2| unsafe {
            MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor::VisitExternalPointer(
                p0,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            ObjectVisitor::VisitMapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
        },
    },
},));

impl MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitor::dtor(this as *mut ObjectVisitor); }

    #[inline]
    pub unsafe fn new(table: *mut ExternalPointerTable, space: *mut ExternalPointerTable_Space) -> Self {
        let mut this = Self { base: ObjectVisitor::new(), table_: table, space_: space };
        this.base.vptr =
            &raw const MarkExternalPointerFromExternalStringTable_MarkExternalPointerTableVisitor_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let handle = slot.Relaxed_LoadHandle();
        ExternalPointerTable::Mark((*this).table_, (*this).space_, handle, slot.base.address(), slot.tag_range());
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// Implementation of WeakObjectRetainer for mark compact GCs. All marked objects
/// are retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactWeakObjectRetainer {
    pub base: WeakObjectRetainer,
    pub mark_compact_collector_: *const MarkCompactCollector,
    pub heap_: *const Heap,
    pub marking_state_: *mut MarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactWeakObjectRetainer_vtable {
    pub destroy: unsafe fn(*mut MarkCompactWeakObjectRetainer),
    pub delete: unsafe fn(*mut MarkCompactWeakObjectRetainer),
    pub RetainAs: unsafe fn(*mut MarkCompactWeakObjectRetainer, usize) -> Tagged_Object,
    pub ShouldRecordSlots: unsafe fn(*const MarkCompactWeakObjectRetainer) -> bool,
    pub RecordSlot: unsafe fn(*mut MarkCompactWeakObjectRetainer, usize, usize, usize),
}

pub static MarkCompactWeakObjectRetainer_VTABLE: rt::Const<(rt::VTable<MarkCompactWeakObjectRetainer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkCompactWeakObjectRetainer_vtable {
            destroy: MarkCompactWeakObjectRetainer::dtor,
            delete: |p0| unsafe {
                MarkCompactWeakObjectRetainer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RetainAs: |p0, p1| unsafe { MarkCompactWeakObjectRetainer::RetainAs(p0, rt::same_bytes(p1)) },
            ShouldRecordSlots: MarkCompactWeakObjectRetainer::ShouldRecordSlots,
            RecordSlot: |p0, p1, p2, p3| unsafe {
                MarkCompactWeakObjectRetainer::RecordSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
        },
    },));

impl MarkCompactWeakObjectRetainer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakObjectRetainer::dtor(this as *mut WeakObjectRetainer); }

    #[inline]
    pub unsafe fn new(mark_compact_collector: *mut MarkCompactCollector, marking_state: *mut MarkingState) -> Self {
        let mut this = Self {
            base: WeakObjectRetainer::new(),
            mark_compact_collector_: mark_compact_collector,
            heap_: std::ptr::null::<Heap>(),
            marking_state_: std::ptr::null_mut::<MarkingState>(),
        };
        this.base.vptr = &raw const MarkCompactWeakObjectRetainer_VTABLE.0.0.slots as *const rt::Table;
        this.heap_ = MarkCompactCollector::heap_const(this.mark_compact_collector_);
        this.marking_state_ = marking_state;
        this
    }

    #[inline]
    pub unsafe fn RetainAs(this: *mut Self, object: Tagged_Object) -> Tagged_Object {
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState((*this).heap_, (*this).marking_state_, heap_object) {
            object
        } else {
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base)
        }
    }

    #[inline]
    pub unsafe fn ShouldRecordSlots(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn RecordSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        object: Tagged_HeapObject,
    ) {
        // `VisitWeakList` doesn't call write barriers. If `host` is old and
        // `object` is young, which may be possible for JSFinalizationRegistries,
        // record the slot for old-to-new.
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_1_Tagged_HeapObject(host, slot, object);
    }
}

/// Visitor that can handle all recording of slots. In additon to regular slots
/// recording for MarkCompact this includes:
/// - Full handling of old to shared pointers.
/// - Handling of aborted pages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordMigratedSlotVisitor {
    pub base: HeapVisitor<RecordMigratedSlotVisitor>,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordMigratedSlotVisitor_vtable {
    pub destroy: unsafe fn(*mut RecordMigratedSlotVisitor),
    pub delete: unsafe fn(*mut RecordMigratedSlotVisitor),
    pub VisitPointers: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut RecordMigratedSlotVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut RecordMigratedSlotVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut RecordMigratedSlotVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut RecordMigratedSlotVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut RecordMigratedSlotVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut RecordMigratedSlotVisitor, usize),
}

pub static RecordMigratedSlotVisitor_VTABLE: rt::Const<(rt::VTable<RecordMigratedSlotVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RecordMigratedSlotVisitor_vtable {
            destroy: RecordMigratedSlotVisitor::dtor,
            delete: |p0| unsafe {
                RecordMigratedSlotVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                RecordMigratedSlotVisitor::VisitPointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                RecordMigratedSlotVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                RecordMigratedSlotVisitor::VisitEphemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitExternalReference(p0, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitInternalReference(p0, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                RecordMigratedSlotVisitor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitProtectedPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                RecordMigratedSlotVisitor::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe { RecordMigratedSlotVisitor::VisitMapPointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl RecordMigratedSlotVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapVisitor::<Self>::internal_dtor_b4b4a(this as *mut HeapVisitor<Self>); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this =
            Self { base: HeapVisitor::<Self>::internal_new_Isolate_ptr_cc343(Heap::isolate(heap)), heap_: heap };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const RecordMigratedSlotVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn UsePrecomputedObjectSize() -> bool { true }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::RecordMigratedSlot(
            this,
            host,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
                p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            ),
            p.base.address(),
        );
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        Self::VisitPointer(this, host, HeapObject::map_slot(host.op_arrow()));
    }

    #[inline]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::RecordMigratedSlot(
            this,
            host,
            p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            p.base.address(),
        );
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        while start.base.op_lt(end.base) {
            Self::VisitPointer(this, host, start);
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut start.base);
        }
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        while start.base.op_lt(end.base) {
            Self::VisitPointer_CompressedMaybeObjectSlot(this, host, start);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut start.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        // This code is similar to the implementation of VisitPointer() modulo
        // new kind of slot.
        let code = slot.base.internal_load_PtrComprCageBase_const_d5823(ObjectVisitorWithCageBases::code_cage_base(
            &raw const (*this).base.base,
        ));
        Self::RecordMigratedSlot(
            this,
            host.base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(code),
            slot.base.base.address(),
        );
    }

    #[inline]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        host: Tagged_HeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        // Simply record ephemeron keys in OLD_TO_NEW if it points into the young
        // generation instead of recording it in ephemeron_remembered_set here for
        // migrated objects. OLD_TO_NEW is per page and we can therefore easily
        // record in OLD_TO_NEW on different pages in parallel without merging. Both
        // sets are anyways guaranteed to be empty after a full GC.
        Self::VisitPointer(this, host, key);
        Self::VisitPointer(this, host, value);
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        // The target is always in old space, we don't have to record the slot in
        // the old-to-new remembered set.
        Self::RecordRelocSlot(this, host, rinfo, target.base);
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let object = RelocInfo::target_object(rinfo);
        WriteBarrier::GenerationalForRelocInfo(host, rinfo, object);
        WriteBarrier::SharedForRelocInfo(host, rinfo, object);
        Self::RecordRelocSlot(this, host, rinfo, object);
    }

    /// Entries that are skipped for recording.
    #[inline]
    pub unsafe fn VisitExternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitInternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
    }

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {}

    #[inline]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
    }

    #[inline]
    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {}

    #[inline]
    pub unsafe fn VisitProtectedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        Self::RecordMigratedSlot(
            this,
            host.base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(slot.base.internal_load_const_7596f()),
            slot.base.base.address(),
        );
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        Self::RecordMigratedSlot(this, host.base, slot.base.internal_load_const_fedb2(), slot.base.base.address());
    }

    #[inline]
    pub unsafe fn RecordRelocSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
        if !MemoryChunk::IsEvacuationCandidate(value_chunk) {
            return;
        }
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, value);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        let mut opt_guard = optional_MutexGuard::__Cr_new_5e35f();
        let _opt_guard = rt::guard(&raw mut opt_guard);
        if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
            optional_MutexGuard::emplace_Mutex_ref_0(&raw mut opt_guard, MutablePage::mutex(info.page_metadata));
        }
        RememberedSet::<2>::InsertTyped::<2>(info.page_metadata, info.slot_type, info.offset);
    }

    #[inline]
    pub unsafe fn RecordMigratedSlot(this: *mut Self, host: Tagged_HeapObject, value: Tagged_MaybeObject, slot: usize) {
        if !value.base.IsStrongOrWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return;
        }
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        let value_chunk = MemoryChunk::FromAddress(value.base.ptr());
        if HeapLayout::InYoungGeneration_Tagged_MaybeObject(value) {
            let host_page =
                SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(host_chunk), SourceLocation::CurrentIfDebug());
            RememberedSet::<0>::internal_Insert_MutablePage_ptr_usize_95_beedb::<0>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot),
            );
            return;
        }
        if MemoryChunk::IsEvacuationCandidate(value_chunk) {
            let host_page = SbxCast_MutablePage_BasePage(
                MemoryChunk::Metadata_Isolate_ptr(host_chunk, Heap::isolate((*this).heap_)),
                SourceLocation::CurrentIfDebug(),
            );
            let value_page = SbxCast_MutablePage_BasePage(
                MemoryChunk::Metadata_Isolate_ptr(value_chunk, Heap::isolate((*this).heap_)),
                SourceLocation::CurrentIfDebug(),
            ) as *const MutablePage;
            if BasePage::is_executable(value_page as *const BasePage) {
                RememberedSet::<4>::internal_Insert_MutablePage_ptr_usize_95_beedb::<4>(
                    host_page,
                    MemoryChunk::Offset(host_chunk, slot),
                );
            } else if BasePage::is_trusted(value_page as *const BasePage)
                && BasePage::is_trusted(host_page as *const BasePage)
            {
                // When the sandbox is disabled, we use plain tagged pointers to
                // reference trusted objects from untrusted ones. However, for these
                // references we want to use the OLD_TO_OLD remembered set, so here
                // we need to check that both the value chunk and the host chunk are
                // trusted space chunks.
                if BasePage::is_writable_shared(value_page as *const BasePage) {
                    RememberedSet::<6>::internal_Insert_MutablePage_ptr_usize_95_beedb::<6>(
                        host_page,
                        MemoryChunk::Offset(host_chunk, slot),
                    );
                } else {
                    RememberedSet::<5>::internal_Insert_MutablePage_ptr_usize_95_beedb::<5>(
                        host_page,
                        MemoryChunk::Offset(host_chunk, slot),
                    );
                }
            } else {
                RememberedSet::<2>::internal_Insert_MutablePage_ptr_usize_95_beedb::<2>(
                    host_page,
                    MemoryChunk::Offset(host_chunk, slot),
                );
            }
            return;
        }
        let host_page = MemoryChunk::Metadata_Isolate_ptr(host_chunk, Heap::isolate((*this).heap_));
        let value_page =
            MemoryChunk::Metadata_Isolate_ptr(value_chunk, Heap::isolate((*this).heap_)) as *const BasePage;
        if BasePage::is_writable_shared(value_page) && !BasePage::is_writable_shared(host_page) {
            if BasePage::is_trusted(value_page) && BasePage::is_trusted(host_page) {
                RememberedSet::<6>::internal_Insert_MutablePage_ptr_usize_95_beedb::<6>(
                    SbxCast_MutablePage_BasePage(host_page, SourceLocation::CurrentIfDebug()),
                    MemoryChunk::Offset(host_chunk, slot),
                );
            } else {
                RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_beedb::<3>(
                    SbxCast_MutablePage_BasePage(host_page, SourceLocation::CurrentIfDebug()),
                    MemoryChunk::Offset(host_chunk, slot),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MigrationObserver_vtable {
    pub destroy: unsafe fn(*mut MigrationObserver),
    pub delete: unsafe fn(*mut MigrationObserver),
    pub Move: unsafe fn(*mut MigrationObserver, AllocationSpace, usize, usize, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MigrationObserver {
    pub vptr: *const rt::Table,
    pub heap_: *mut Heap,
}

pub static MigrationObserver_VTABLE: rt::Const<(rt::VTable<MigrationObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MigrationObserver_vtable {
            destroy: MigrationObserver::dtor,
            delete: |p0| unsafe {
                MigrationObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Move: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl MigrationObserver {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self { vptr: &raw const MigrationObserver_VTABLE.0.0.slots as *const rt::Table, heap_: heap }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingMigrationObserver {
    pub base: MigrationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingMigrationObserver_vtable {
    pub destroy: unsafe fn(*mut ProfilingMigrationObserver),
    pub delete: unsafe fn(*mut ProfilingMigrationObserver),
    pub Move: unsafe fn(*mut ProfilingMigrationObserver, AllocationSpace, usize, usize, i32),
}

pub static ProfilingMigrationObserver_VTABLE: rt::Const<(rt::VTable<ProfilingMigrationObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilingMigrationObserver_vtable {
            destroy: ProfilingMigrationObserver::dtor,
            delete: |p0| unsafe {
                ProfilingMigrationObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Move: |p0, p1, p2, p3, p4| unsafe {
                ProfilingMigrationObserver::Move(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4)
            },
        },
    },));

impl ProfilingMigrationObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MigrationObserver::dtor(this as *mut MigrationObserver); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: MigrationObserver::new(heap) };
        this.base.vptr = &raw const ProfilingMigrationObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Move(
        this: *mut Self,
        dest: AllocationSpace,
        src: Tagged_HeapObject,
        dst: Tagged_HeapObject,
        size: i32,
    ) {
        // Note this method is called in a concurrent setting. The current object
        // (src and dst) is somewhat safe to access without precautions, but other
        // objects may be subject to concurrent modification.
        if dest == CODE_SPACE {
            Logger::CodeMoveEvent(
                Isolate::logger(Heap::isolate((*this).base.heap_)),
                TrustedCast_Tagged_HeapObject::<InstructionStream>(src, SourceLocation::CurrentIfDebug()),
                TrustedCast_Tagged_HeapObject::<InstructionStream>(dst, SourceLocation::CurrentIfDebug()),
            );
        } else if dest == OLD_SPACE || dest == TRUSTED_SPACE {
            if Is_BytecodeArray_HeapObject(dst) {
                let bytecode_array =
                    TrustedCast_Tagged_HeapObject::<BytecodeArray>(dst, SourceLocation::CurrentIfDebug());
                // TODO(saelo): remove `dest == OLD_SPACE` once BytecodeArrays are
                // allocated in trusted space.
                Logger::BytecodeMoveEvent(
                    Isolate::logger(Heap::isolate((*this).base.heap_)),
                    TrustedCast_Tagged_HeapObject::<BytecodeArray>(src, SourceLocation::CurrentIfDebug()),
                    bytecode_array,
                );
            }
        }
        Heap::OnMoveEvent((*this).base.heap_, src, dst, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut HeapObjectVisitor),
    pub delete: unsafe fn(*mut HeapObjectVisitor),
    pub Visit: unsafe fn(*mut HeapObjectVisitor, usize, u32) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectVisitor {
    pub vptr: *const rt::Table,
}

pub static HeapObjectVisitor_VTABLE: rt::Const<(rt::VTable<HeapObjectVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectVisitor_vtable {
            destroy: HeapObjectVisitor::dtor,
            delete: |p0| unsafe {
                HeapObjectVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl HeapObjectVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HeapObjectVisitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateVisitorBase {
    pub base: HeapObjectVisitor,
    pub heap_: *mut Heap,
    pub local_allocator_: *mut EvacuationAllocator,
    pub record_visitor_: *mut RecordMigratedSlotVisitor,
    pub observers_: vector_MigrationObserver_ptr,
    pub migration_function_: Option<unsafe fn(*mut EvacuateVisitorBase, usize, usize, u32, AllocationSpace)>,
    pub shared_string_table_: bool,
    pub rng_: __Cr_optional_15d95<RandomNumberGenerator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateVisitorBase_vtable {
    pub destroy: unsafe fn(*mut EvacuateVisitorBase),
    pub delete: unsafe fn(*mut EvacuateVisitorBase),
    pub Visit: unsafe fn(*mut EvacuateVisitorBase, usize, u32) -> bool,
}

pub static EvacuateVisitorBase_VTABLE: rt::Const<(rt::VTable<EvacuateVisitorBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvacuateVisitorBase_vtable {
            destroy: EvacuateVisitorBase::dtor,
            delete: |p0| unsafe {
                EvacuateVisitorBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Visit: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl EvacuateVisitorBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const EvacuateVisitorBase_VTABLE.0.0.slots as *const rt::Table;
        vector_MigrationObserver_ptr::__Cr_dtor_6810b(&raw mut (*this).observers_);
        HeapObjectVisitor::dtor(this as *mut HeapObjectVisitor);
    }

    #[inline]
    pub unsafe fn AddObserver(this: *mut Self, observer: *mut MigrationObserver) {
        (*this).migration_function_ = Some(Self::RawMigrateObject_1_plain);
        vector_MigrationObserver_ptr::__Cr_push_back_T_7444b(&raw mut (*this).observers_, observer);
    }
}

pub type EvacuateVisitorBase_MigrationMode = u32;
impl EvacuateVisitorBase {
    pub const kFast: EvacuateVisitorBase_MigrationMode = 0;
    pub const kObserved: EvacuateVisitorBase_MigrationMode = 1;

    #[inline]
    pub unsafe fn RawMigrateObject<const MODE: u32>(
        base: *mut Self,
        dst: Tagged_HeapObject,
        src: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        dest: AllocationSpace,
    ) {
        let size = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size);
        let dst_addr = dst.address();
        let src_addr = src.address();
        if dest != CODE_SPACE {
            Heap::CopyBlock(dst_addr, src_addr, object_size);
            if MODE != Self::kFast {
                Self::ExecuteMigrationObservers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor::<RecordMigratedSlotVisitor>::Visit_Tagged_Map_Tagged_HeapObject_i32(
                (*base).record_visitor_ as *mut HeapVisitor<RecordMigratedSlotVisitor>,
                HeapObject::map(dst.op_arrow()),
                dst,
                size as i32,
            );
            HeapObject::set_map_word_forwarded(src.op_arrow(), dst, kRelaxedStore);
        } else {
            {
                rt::local!(writable_allocation, WritableJitAllocation);
                ThreadIsolation::RegisterInstructionStreamAllocation(
                    writable_allocation,
                    dst_addr,
                    size as usize,
                    false,
                );
                let _writable_allocation = rt::guard(writable_allocation);
                WritableJitAllocation::CopyData(
                    writable_allocation,
                    0,
                    src_addr as *mut u8,
                    InstructionStream::kHeaderSize as usize,
                );
                WritableJitAllocation::CopyCode(
                    writable_allocation,
                    InstructionStream::kHeaderSize as usize,
                    src_addr.wrapping_add(InstructionStream::kHeaderSize as usize) as *mut u8,
                    size.wrapping_sub(InstructionStream::kHeaderSize) as usize,
                );
                let istream = TrustedCast_Tagged_HeapObject::<InstructionStream>(dst, SourceLocation::CurrentIfDebug());
                InstructionStream::Relocate(
                    istream.op_arrow(),
                    writable_allocation,
                    dst_addr.wrapping_sub(src_addr) as isize,
                );
            }
            if MODE != Self::kFast {
                Self::ExecuteMigrationObservers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor::<RecordMigratedSlotVisitor>::Visit_Tagged_Map_Tagged_HeapObject_i32(
                (*base).record_visitor_ as *mut HeapVisitor<RecordMigratedSlotVisitor>,
                HeapObject::map(dst.op_arrow()),
                dst,
                size as i32,
            );
            rt::local!(jit_allocation, WritableJitAllocation);
            WritableJitAllocation::ForInstructionStream(
                jit_allocation,
                TrustedCast_Tagged_HeapObject::<InstructionStream>(src, SourceLocation::CurrentIfDebug()),
            );
            let _jit_allocation = rt::guard(jit_allocation);
            WritableJitAllocation::WriteHeaderSlot_MapWord_0(jit_allocation, MapWord::FromForwardingAddress(src, dst));
        }
    }

    pub unsafe fn RawMigrateObject_0_plain(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: AllocationSpace) {
        Self::RawMigrateObject::<0>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    pub unsafe fn RawMigrateObject_1_plain(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: AllocationSpace) {
        Self::RawMigrateObject::<1>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        local_allocator: *mut EvacuationAllocator,
        record_visitor: *mut RecordMigratedSlotVisitor,
    ) {
        *(this as *mut HeapObjectVisitor) = HeapObjectVisitor::new();
        (*this).base.vptr = &raw const EvacuateVisitorBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).local_allocator_ = local_allocator;
        (*this).record_visitor_ = record_visitor;
        (*this).observers_ = vector_MigrationObserver_ptr::new();
        (*this).shared_string_table_ =
            FlagValues::shared_string_table.to_bool() && Isolate::has_shared_space(Heap::isolate(heap));
        (*this).rng_ = __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_new_0c043();
        (*this).migration_function_ = Some(Self::RawMigrateObject_0_plain);
    }

    #[inline]
    pub unsafe fn TryEvacuateObject(
        this: *mut Self,
        target_space: AllocationSpace,
        object: Tagged_HeapObject,
        size: StrongAlias<HeapObjectSizeTag, u32>,
        target_object: *mut Tagged_HeapObject,
    ) -> bool {
        // GCMole suppression: TryEvacuateObject runs inside GC compaction and
        // cannot trigger re-entrant GC.
        let map = HeapObject::map(object.op_arrow());
        let allocation: AllocationResult = if target_space == OLD_SPACE && Self::ShouldPromoteIntoSharedHeap(this, map)
        {
            let alignment = HeapObject::RequiredAlignment_AllocationSpace(SHARED_SPACE, map);
            EvacuationAllocator::Allocate((*this).local_allocator_, SHARED_SPACE, size, alignment)
        } else {
            let alignment = HeapObject::RequiredAlignment_AllocationSpace(target_space, map);
            EvacuationAllocator::Allocate((*this).local_allocator_, target_space, size, alignment)
        };
        if allocation.To_HeapObject(target_object) {
            Self::MigrateObject(this, *target_object, object, size, target_space);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn ShouldPromoteIntoSharedHeap(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> bool {
        if (*this).shared_string_table_ {
            return String_::IsInPlaceInternalizableExcludingExternal(Map::instance_type(map.op_arrow()));
        }
        false
    }

    #[inline]
    pub unsafe fn ExecuteMigrationObservers(
        this: *mut Self,
        dest: AllocationSpace,
        src: Tagged_HeapObject,
        dst: Tagged_HeapObject,
        size: i32,
    ) {
        for obs in rt::values(
            vector_MigrationObserver_ptr::begin(&raw mut (*this).observers_).__i_,
            vector_MigrationObserver_ptr::end(&raw mut (*this).observers_).__i_,
        ) {
            ProfilingMigrationObserver::Move(obs as *mut ProfilingMigrationObserver, dest, src, dst, size);
        }
    }

    #[inline]
    pub unsafe fn MigrateObject(
        this: *mut Self,
        dst: Tagged_HeapObject,
        src: Tagged_HeapObject,
        size: StrongAlias<HeapObjectSizeTag, u32>,
        dest: AllocationSpace,
    ) {
        rt::known((*this).migration_function_)(
            this,
            rt::same_bytes(dst),
            rt::same_bytes(src),
            rt::same_bytes(size),
            dest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewSpaceVisitor {
    pub base: EvacuateVisitorBase,
    pub promoted_size_: isize,
    pub is_incremental_marking_: bool,
    pub shortcut_strings_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewSpaceVisitor_vtable {
    pub destroy: unsafe fn(*mut EvacuateNewSpaceVisitor),
    pub delete: unsafe fn(*mut EvacuateNewSpaceVisitor),
    pub Visit: unsafe fn(*mut EvacuateNewSpaceVisitor, usize, u32) -> bool,
}

pub static EvacuateNewSpaceVisitor_VTABLE: rt::Const<(rt::VTable<EvacuateNewSpaceVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvacuateNewSpaceVisitor_vtable {
            destroy: EvacuateNewSpaceVisitor::dtor,
            delete: |p0| unsafe {
                EvacuateNewSpaceVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Visit: |p0, p1, p2| unsafe { EvacuateNewSpaceVisitor::Visit(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

impl EvacuateNewSpaceVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EvacuateVisitorBase::dtor(this as *mut EvacuateVisitorBase); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        local_allocator: *mut EvacuationAllocator,
        record_visitor: *mut RecordMigratedSlotVisitor,
    ) {
        EvacuateVisitorBase::ctor(this as *mut EvacuateVisitorBase, heap, local_allocator, record_visitor);
        (*this).base.base.vptr = &raw const EvacuateNewSpaceVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).promoted_size_ = 0;
        (*this).is_incremental_marking_ = IncrementalMarking::IsMarking(Heap::incremental_marking(heap));
        (*this).shortcut_strings_ =
            !Heap::IsGCWithStack((*this).base.heap_) || (*v8_flags.p()).shortcut_strings_with_stack.to_bool();
    }

    #[inline]
    pub unsafe fn Visit(
        this: *mut Self,
        object: Tagged_HeapObject,
        mut size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> bool {
        if Self::TryEvacuateWithoutCopy(this, object) {
            return true;
        }
        let mut target_object = Tagged_HeapObject::new();
        if !EvacuateVisitorBase::TryEvacuateObject(
            this as *mut EvacuateVisitorBase,
            OLD_SPACE,
            object,
            size,
            &raw mut target_object,
        ) {
            if !(*v8_flags.p()).page_promotion_on_evacuation_failure.to_bool() {
                Heap::FatalProcessOutOfMemory(
                    (*this).base.heap_,
                    c"MarkCompactCollector: young object promotion failed".as_ptr(),
                );
            }
            return false;
        }
        (*this).promoted_size_ = (*this)
            .promoted_size_
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size) as isize);
        true
    }

    #[inline]
    pub unsafe fn promoted_size(this: *mut Self) -> isize { (*this).promoted_size_ }

    #[inline]
    pub unsafe fn TryEvacuateWithoutCopy(this: *mut Self, object: Tagged_HeapObject) -> bool {
        if !(*this).shortcut_strings_ {
            return false;
        }
        let map = HeapObject::map(object.op_arrow());
        // Some objects can be evacuated without creating a copy.
        if Map::visitor_id(map.op_arrow()) == kVisitThinString {
            let actual = ThinString::unchecked_actual(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ThinString>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            if MarkCompactCollector::IsOnEvacuationCandidate(Tagged_MaybeObject::new_HeapObject(actual)) {
                return false;
            }
            HeapObject::set_map_word_forwarded(object.op_arrow(), actual, kRelaxedStore);
            return true;
        }
        // TODO(mlippautz): Handle ConsString.

        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewToOldSpacePageVisitor {
    pub base: HeapObjectVisitor,
    pub record_visitor_: *mut RecordMigratedSlotVisitor,
    pub moved_bytes_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateNewToOldSpacePageVisitor_vtable {
    pub destroy: unsafe fn(*mut EvacuateNewToOldSpacePageVisitor),
    pub delete: unsafe fn(*mut EvacuateNewToOldSpacePageVisitor),
    pub Visit: unsafe fn(*mut EvacuateNewToOldSpacePageVisitor, usize, u32) -> bool,
}

pub static EvacuateNewToOldSpacePageVisitor_VTABLE: rt::Const<(rt::VTable<EvacuateNewToOldSpacePageVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvacuateNewToOldSpacePageVisitor_vtable {
            destroy: EvacuateNewToOldSpacePageVisitor::dtor,
            delete: |p0| unsafe {
                EvacuateNewToOldSpacePageVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Visit: |p0, p1, p2| unsafe {
                EvacuateNewToOldSpacePageVisitor::Visit(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl EvacuateNewToOldSpacePageVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapObjectVisitor::dtor(this as *mut HeapObjectVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap, record_visitor: *mut RecordMigratedSlotVisitor) -> Self {
        let mut this = Self { base: HeapObjectVisitor::new(), record_visitor_: record_visitor, moved_bytes_: 0 };
        this.base.vptr = &raw const EvacuateNewToOldSpacePageVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Move(page: *mut NormalPage) {
        BasePage::set_will_be_promoted(page as *mut BasePage, true);
        NewSpace::PromotePageToOldSpace(
            Heap::new_space(BasePage::heap(page as *const BasePage)),
            page,
            if (*v8_flags.p()).minor_ms.to_bool() { kDoNotLinkCategory } else { kLinkCategory },
        );
        // The flag is cleared on promoting the page but we need it to be set
        // throughout the cycle.
        BasePage::set_will_be_promoted(page as *mut BasePage, true);
    }

    #[inline]
    pub unsafe fn Visit(
        this: *mut Self,
        object: Tagged_HeapObject,
        mut size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> bool {
        HeapVisitor::<RecordMigratedSlotVisitor>::Visit_Tagged_Map_Tagged_HeapObject_i32(
            (*this).record_visitor_ as *mut HeapVisitor<RecordMigratedSlotVisitor>,
            HeapObject::map(object.op_arrow()),
            object,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size) as i32,
        );
        true
    }

    #[inline]
    pub unsafe fn moved_bytes(this: *mut Self) -> isize { (*this).moved_bytes_ }

    #[inline]
    pub unsafe fn account_moved_bytes(this: *mut Self, bytes: isize) {
        (*this).moved_bytes_ = (*this).moved_bytes_.wrapping_add(bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateOldSpaceVisitor {
    pub base: EvacuateVisitorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateOldSpaceVisitor_vtable {
    pub destroy: unsafe fn(*mut EvacuateOldSpaceVisitor),
    pub delete: unsafe fn(*mut EvacuateOldSpaceVisitor),
    pub Visit: unsafe fn(*mut EvacuateOldSpaceVisitor, usize, u32) -> bool,
}

pub static EvacuateOldSpaceVisitor_VTABLE: rt::Const<(rt::VTable<EvacuateOldSpaceVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvacuateOldSpaceVisitor_vtable {
            destroy: EvacuateOldSpaceVisitor::dtor,
            delete: |p0| unsafe {
                EvacuateOldSpaceVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Visit: |p0, p1, p2| unsafe { EvacuateOldSpaceVisitor::Visit(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

impl EvacuateOldSpaceVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EvacuateVisitorBase::dtor(this as *mut EvacuateVisitorBase); }

    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        local_allocator: *mut EvacuationAllocator,
        record_visitor: *mut RecordMigratedSlotVisitor,
    ) -> Self {
        let mut this = Self { base: rt::room!(EvacuateVisitorBase) };
        EvacuateVisitorBase::ctor(&raw mut this as *mut EvacuateVisitorBase, heap, local_allocator, record_visitor);
        this.base.base.vptr = &raw const EvacuateOldSpaceVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, object: Tagged_HeapObject, size: StrongAlias<HeapObjectSizeTag, u32>) -> bool {
        let mut target_object = Tagged_HeapObject::new();
        if EvacuateVisitorBase::TryEvacuateObject(
            this as *mut EvacuateVisitorBase,
            BasePage::owner_identity(NormalPage::FromHeapObject(object) as *const BasePage),
            object,
            size,
            &raw mut target_object,
        ) {
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateRecordOnlyVisitor {
    pub base: HeapObjectVisitor,
    pub heap_: *mut Heap,
    pub cage_base_: PtrComprCageBase,
    pub live_object_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuateRecordOnlyVisitor_vtable {
    pub destroy: unsafe fn(*mut EvacuateRecordOnlyVisitor),
    pub delete: unsafe fn(*mut EvacuateRecordOnlyVisitor),
    pub Visit: unsafe fn(*mut EvacuateRecordOnlyVisitor, usize, u32) -> bool,
}

pub static EvacuateRecordOnlyVisitor_VTABLE: rt::Const<(rt::VTable<EvacuateRecordOnlyVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvacuateRecordOnlyVisitor_vtable {
            destroy: EvacuateRecordOnlyVisitor::dtor,
            delete: |p0| unsafe {
                EvacuateRecordOnlyVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Visit: |p0, p1, p2| unsafe { EvacuateRecordOnlyVisitor::Visit(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

impl EvacuateRecordOnlyVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapObjectVisitor::dtor(this as *mut HeapObjectVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self {
            base: HeapObjectVisitor::new(),
            heap_: heap,
            cage_base_: PtrComprCageBase::new_Isolate_ptr(Heap::isolate(heap)),
            live_object_size_: 0,
        };
        this.base.vptr = &raw const EvacuateRecordOnlyVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Visit(
        this: *mut Self,
        object: Tagged_HeapObject,
        mut size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> bool {
        let mut visitor = RecordMigratedSlotVisitor::new((*this).heap_);
        let map = HeapObject::map(object.op_arrow());
        // Instead of calling object.IterateFast(cage_base(), &visitor) here
        // we can shortcut and use the precomputed size value passed to the visitor.
        (*this).live_object_size_ = (*this)
            .live_object_size_
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size) as usize);
        HeapVisitor::<RecordMigratedSlotVisitor>::Visit_Tagged_Map_Tagged_HeapObject_i32(
            &raw mut visitor.base,
            map,
            object,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut size) as i32,
        );
        true
    }

    #[inline]
    pub unsafe fn live_object_size(this: *const Self) -> usize { (*this).live_object_size_ }
}

impl MarkCompactCollector {
    /// Callback function for telling whether the object *p is an unmarked
    /// heap object.
    pub unsafe fn IsUnmarkedHeapObject(heap: *mut Heap, p: FullObjectSlot) -> bool {
        let o = p.op_deref();
        if !IsHeapObject(o) {
            return false;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug());
        MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
            heap,
            Heap::non_atomic_marking_state(heap),
            heap_object,
        )
    }

    pub unsafe fn IsUnmarkedHeapObject_plain(p0: *mut Heap, p1: usize) -> bool {
        Self::IsUnmarkedHeapObject(p0, rt::same_bytes(p1))
    }

    pub unsafe fn IsUnmarkedSharedHeapObject(client_heap: *mut Heap, p: FullObjectSlot) -> bool {
        let o = p.op_deref();
        if !IsHeapObject(o) {
            return false;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug());
        let shared_space_heap = Isolate::heap(Isolate::shared_space_isolate(Heap::isolate(client_heap)));
        if !HeapLayout::InWritableSharedSpace(heap_object) {
            return false;
        }
        MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
            shared_space_heap,
            Heap::non_atomic_marking_state(shared_space_heap),
            heap_object,
        )
    }

    pub unsafe fn IsUnmarkedSharedHeapObject_plain(p0: *mut Heap, p1: usize) -> bool {
        Self::IsUnmarkedSharedHeapObject(p0, rt::same_bytes(p1))
    }

    /// Mark the heap roots and all objects reachable from them.
    pub unsafe fn MarkRoots(this: *mut Self, root_visitor: *mut RootVisitor) {
        let isolate = Heap::isolate((*this).heap_);
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        Heap::IterateRoots(
            (*this).heap_,
            root_visitor,
            EnumSet::<i32, i32> { bits_: 900, _of: std::marker::PhantomData },
            heap_iterate_roots_mode::kMainIsolate,
        );
        // Custom marking for top optimized frame.
        let mut custom_root_body_visitor = MarkCompactCollector_CustomRootBodyMarkingVisitor::new(this);
        Self::ProcessTopOptimizedFrame(this, &raw mut custom_root_body_visitor.base.base, isolate);
        if Isolate::is_shared_space_isolate(isolate) {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor);
            let mut client_custom_root_body_visitor =
                ClientObjectVisitor::new(&raw mut custom_root_body_visitor as *mut ObjectVisitorWithCageBases);
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_f5a95(
                Isolate::global_safepoint(isolate),
                MarkCompactCollector_MarkRoots_Lambda {
                    this_: this,
                    client_root_visitor: &raw mut client_root_visitor,
                    client_custom_root_body_visitor: &raw mut client_custom_root_body_visitor,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkRoots_Lambda {
    pub this_: *mut MarkCompactCollector,
    pub client_root_visitor: *mut ClientRootVisitor,
    pub client_custom_root_body_visitor: *mut ClientObjectVisitor,
}

impl MarkCompactCollector_MarkRoots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::IterateRoots(
            Isolate::heap(client),
            (*this).client_root_visitor as *mut RootVisitor,
            EnumSet::<i32, i32> { bits_: 896, _of: std::marker::PhantomData },
            heap_iterate_roots_mode::kMainIsolate,
        );
        MarkCompactCollector::ProcessTopOptimizedFrame(
            (*this).this_,
            &raw mut (*(*this).client_custom_root_body_visitor).base.base,
            client,
        );
    }
}

impl MarkCompactCollector {
    /// Mark the stack roots and all objects reachable from them.
    pub unsafe fn MarkRootsFromConservativeStack(this: *mut Self, root_visitor: *mut RootVisitor) {
        let _gc_tracer_scope7 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::CONSERVATIVE_STACK_SCANNING,
            thread_kind::kMain,
        ));
        (*this).in_conservative_stack_scanning_ = true;
        Heap::IterateConservativeStackRoots_RootVisitor_ptr(
            (*this).heap_,
            root_visitor,
            heap_iterate_roots_mode::kMainIsolate,
        );
        let isolate = Heap::isolate((*this).heap_);
        if Isolate::is_shared_space_isolate(isolate) {
            let mut client_root_visitor = ClientRootVisitor::new(root_visitor);
            // For client isolates, use the stack marker to conservatively scan the
            // stack.
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_dcb02(
                Isolate::global_safepoint(isolate),
                MarkCompactCollector_MarkRootsFromConservativeStack_Lambda { v: &raw mut client_root_visitor },
            );
        }
        (*this).in_conservative_stack_scanning_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkRootsFromConservativeStack_Lambda {
    pub v: *mut ClientRootVisitor,
}

impl MarkCompactCollector_MarkRootsFromConservativeStack_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::IterateConservativeStackRoots_RootVisitor_ptr(
            Isolate::heap(client),
            (*this).v as *mut RootVisitor,
            heap_iterate_roots_mode::kClientIsolate,
        );
    }
}

impl MarkCompactCollector {
    /// Mark all objects that are directly referenced from one of the clients
    /// heaps.
    pub unsafe fn MarkObjectsFromClientHeaps(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        if !Isolate::is_shared_space_isolate(isolate) {
            return;
        }
        GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_dfab8(
            Isolate::global_safepoint(isolate),
            MarkCompactCollector_MarkObjectsFromClientHeaps_Lambda { collector: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkObjectsFromClientHeaps_Lambda {
    pub collector: *mut MarkCompactCollector,
}

impl MarkCompactCollector_MarkObjectsFromClientHeaps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        MarkCompactCollector::MarkObjectsFromClientHeap((*this).collector, client);
    }
}

impl MarkCompactCollector {
    pub unsafe fn MarkObjectsFromClientHeap(this: *mut Self, client: *mut Isolate) {
        // There is no OLD_TO_SHARED remembered set for the young generation. We
        // therefore need to iterate each object and check whether it points into the
        // shared heap. As an optimization and to avoid a second heap iteration in the
        // "update pointers" phase, all pointers into the shared heap are recorded in
        // the OLD_TO_SHARED remembered set as well.
        let mut visitor = MarkCompactCollector_SharedHeapObjectVisitor::new(this);
        let cage_base = PtrComprCageBase::new_Isolate_ptr(client);
        let client_heap = Isolate::heap(client);
        // Finish sweeping quarantined pages for Scavenger's new space in order to
        // iterate objects in it.
        Heap::EnsureQuarantinedPagesSweepingCompleted(client_heap);
        // Finish sweeping for new space in order to iterate objects in it.
        Sweeper::FinishMinorJobs(Heap::sweeper(client_heap));
        // Finish sweeping for old generation in order to iterate OLD_TO_SHARED.
        Sweeper::FinishMajorJobs(Heap::sweeper(client_heap));
        let new_space = Heap::new_space(client_heap);
        if !new_space.is_null() {
            let mut begin_1: PageIteratorImpl<NormalPage, *mut NormalPage> =
                ((**(new_space as *const *const NewSpace_vtable)).begin)(new_space);
            let end_1: PageIteratorImpl<NormalPage, *mut NormalPage> =
                ((**(new_space as *const *const NewSpace_vtable)).end)(new_space);
            while begin_1.internal_op_ne_T_const_55b61(end_1) {
                let mut page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
                let mut range_2 = HeapObjectRange::new(page);
                let mut begin_2 = HeapObjectRange::begin(&raw mut range_2);
                let end_2 = HeapObjectRange::end(&raw mut range_2);
                while HeapObjectRange_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut obj = HeapObjectRange_iterator::op_deref(&raw mut begin_2);
                    HeapVisitor::<MarkCompactCollector_SharedHeapObjectVisitor>::internal_Visit_Tagged_HeapObject_364c6(
                        &raw mut visitor.base,
                        obj,
                    );
                    HeapObjectRange_iterator::op_inc(&raw mut begin_2);
                }
                PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
            }
        }
        if !Heap::new_lo_space(client_heap).is_null() {
            let this_1 = Heap::new_lo_space(client_heap) as *mut LargeObjectSpace;
            let mut iterator: unique_ptr_ObjectIterator = LargeObjectSpace::GetObjectIterator(this_1, client_heap);
            let _iterator = rt::guard(&raw mut iterator);
            let this_2 = iterator.op_arrow();
            let mut obj: Tagged_HeapObject = ((**(this_2 as *const *const ObjectIterator_vtable)).Next)(this_2);
            while !obj.is_null() {
                HeapVisitor::<MarkCompactCollector_SharedHeapObjectVisitor>::internal_Visit_Tagged_HeapObject_364c6(
                    &raw mut visitor.base,
                    obj,
                );
                let this_3 = iterator.op_arrow();
                obj = ((**(this_3 as *const *const ObjectIterator_vtable)).Next)(this_3);
            }
        }
        // In the old generation we can simply use the OLD_TO_SHARED remembered set to
        // find all incoming pointers into the shared heap.
        let mut page_iterator = OldGenerationMemoryChunkIterator::new(client_heap);
        // Tracking OLD_TO_SHARED requires the write barrier.
        let mut page = OldGenerationMemoryChunkIterator::next(&raw mut page_iterator);
        while !page.is_null() {
            let slot_count =
                RememberedSet::<3>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_f1778(
                    page,
                    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018 { collector: this, cage_base },
                    FREE_EMPTY_BUCKETS,
                );
            if slot_count == 0 {
                MutablePage::ReleaseSlotSet(page, OLD_TO_SHARED);
            }
            let typed_slot_count = RememberedSet::<3>::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_adc50(
                page,
                MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044 { collector: this, client_heap },
            );
            if typed_slot_count == 0 {
                MutablePage::ReleaseTypedSlotSet(page, OLD_TO_SHARED);
            }
            let protected_slot_count =
                RememberedSet::<6>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_118e0(
                    page,
                    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069 { collector: this },
                    FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                MutablePage::ReleaseSlotSet(page, TRUSTED_TO_SHARED_TRUSTED);
            }
            page = OldGenerationMemoryChunkIterator::next(&raw mut page_iterator);
        }
        // All ExternalString resources are stored in the shared external pointer
        // table. Mark entries from client heaps.
        let shared_table = Isolate::shared_external_pointer_table(client);
        let shared_space = Isolate::shared_external_pointer_space(client);
        let mut external_string_visitor = MarkExternalPointerFromExternalStringTable::new(shared_table, shared_space);
        Heap_ExternalStringTable::Iterate(
            &raw mut (*client_heap).external_string_table_,
            &raw mut external_string_visitor as *mut RootVisitor,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018 {
    pub collector: *mut MarkCompactCollector,
    pub cage_base: PtrComprCageBase,
}

impl MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let obj = slot.Relaxed_Load((*this).cage_base);
        let mut heap_object = Tagged_HeapObject::new();
        if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        ) && HeapLayout::InWritableSharedSpace(heap_object)
        {
            // If the object points to the black allocated shared page, don't
            // mark the object, but still keep the slot.
            if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector), heap_object)
                .__Cr_to_bool_const_b2e93()
            {
                MarkCompactCollector::MarkRootObject(
                    (*this).collector,
                    root::kClientHeap,
                    heap_object,
                    marking_helper_worklist_target::kRegular,
                );
            }
            KEEP_SLOT
        } else {
            REMOVE_SLOT
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044 {
    pub collector: *mut MarkCompactCollector,
    pub client_heap: *mut Heap,
}

impl MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot: usize) -> SlotCallbackResult {
        let heap_object = UpdateTypedSlotHelper::GetTargetObject((*this).client_heap, slot_type, slot);
        if HeapLayout::InWritableSharedSpace(heap_object) {
            // If the object points to the black allocated shared page, don't
            // mark the object, but still keep the slot.
            if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector), heap_object)
                .__Cr_to_bool_const_b2e93()
            {
                MarkCompactCollector::MarkRootObject(
                    (*this).collector,
                    root::kClientHeap,
                    heap_object,
                    marking_helper_worklist_target::kRegular,
                );
            }
            KEEP_SLOT
        } else {
            REMOVE_SLOT
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069 {
    pub collector: *mut MarkCompactCollector,
}

impl MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let protected_slot =
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot.base.address());
        let obj = Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
            protected_slot.base.internal_Relaxed_Load_const_f2243(),
        );
        let mut heap_object = Tagged_HeapObject::new();
        if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        ) && HeapLayout::InWritableSharedSpace(heap_object)
        {
            // If the object points to the black allocated shared page,
            // don't mark the object, but still keep the slot.
            if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector), heap_object)
                .__Cr_to_bool_const_b2e93()
            {
                MarkCompactCollector::MarkRootObject(
                    (*this).collector,
                    root::kClientHeap,
                    heap_object,
                    marking_helper_worklist_target::kRegular,
                );
            }
            KEEP_SLOT
        } else {
            REMOVE_SLOT
        }
    }
}

impl MarkCompactCollector {
    /// Drains the cppgc and V8 marking worklists in a loop until ephemeron
    /// processing reaches a fixpoint or a maximum number of iterations is reached.
    /// Returns true if the fixpoint was reached.
    /// It will also make use of parallel marking when enabled.
    pub unsafe fn MarkTransitiveClosureFixpoint(this: *mut Self) -> bool {
        let mut iterations: i32 = 0;
        let process_ephemerons_to_fixpoint =
            MarkCompactCollector_MarkTransitiveClosureFixpoint_Lambda { this_: this, iterations: &raw mut iterations };
        if !(*this).parallel_marking_ {
            return MarkCompactCollector_MarkTransitiveClosureFixpoint_Lambda::call(
                &raw const process_ephemerons_to_fixpoint,
            );
        }
        loop {
            ConcurrentMarking::RescheduleJobIfNeeded(
                Heap::concurrent_marking((*this).heap_),
                garbage_collector::MARK_COMPACTOR,
                task_priority::kUserBlocking,
            );
            // Drain marking worklist and process ephemerons in a loop until either a
            // fixpoint or the maximum number of iterations is reached.
            let reached_fixpoint = MarkCompactCollector_MarkTransitiveClosureFixpoint_Lambda::call(
                &raw const process_ephemerons_to_fixpoint,
            );
            Self::FinishConcurrentMarking(this);
            if !reached_fixpoint {
                return false;
            }
            // Because cppgc concurrent marking is finished after the one for V8, we
            // can have leftover V8 objects in the worklist. Check here whether this
            // is the case and run another iteration to avoid a potentially costly
            // single-threaded marking phase.
            if !(ConcurrentMarking::another_ephemeron_iteration(Heap::concurrent_marking((*this).heap_))
                || !MarkingWorklists_Local::IsEmpty((*this).local_marking_worklists_.op_arrow())
                || !IsCppHeapMarkingFinished((*this).heap_, (*this).local_marking_worklists_.get()))
            {
                break;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkTransitiveClosureFixpoint_Lambda {
    pub this_: *mut MarkCompactCollector,
    pub iterations: *mut i32,
}

impl MarkCompactCollector_MarkTransitiveClosureFixpoint_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let mut another_ephemeron_iteration_main_thread = false;
        loop {
            if *(*this).iterations >= (*v8_flags.p()).ephemeron_fixpoint_iterations.to_i32() {
                return false;
            }
            // Move ephemerons from next_ephemerons into current_ephemerons to
            // drain them in this iteration.
            Worklist::<Ephemeron, 64>::Merge(
                &raw mut (*(*this).this_).weak_objects_.current_ephemerons,
                &raw mut (*(*this).this_).weak_objects_.next_ephemerons,
            );
            ConcurrentMarking::set_another_ephemeron_iteration(Heap::concurrent_marking((*(*this).this_).heap_), false);
            another_ephemeron_iteration_main_thread = false;
            let mut ephemeron = Ephemeron::new();
            // Drain current_ephemerons and push ephemerons where key and value are
            // still unreachable into next_ephemerons.
            while Worklist_Local::<Ephemeron, 64>::Pop(
                &raw mut (*MarkCompactCollector::local_weak_objects((*this).this_)).current_ephemerons_local,
                &raw mut ephemeron,
            ) {
                if MarkCompactCollector::ProcessEphemeron((*this).this_, ephemeron.key, ephemeron.value) {
                    another_ephemeron_iteration_main_thread = true;
                }
            }
            {
                let _gc_tracer_scope8 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*(*this).this_).heap_),
                    GCTracer_Scope::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING,
                    thread_kind::kMain,
                ));
                // In case any V8 object got marked, we need to reprocess ephemerons.
                let did_work = MarkCompactCollector::ReachTransitiveClosureWithEmbedder_0((*this).this_);
                another_ephemeron_iteration_main_thread |= did_work;
            }
            // Flush local ephemerons for main task to global pool.
            Worklist_Tagged_EphemeronHashTable_64_Local::Publish(
                &raw mut (*MarkCompactCollector::local_weak_objects((*this).this_)).ephemeron_hash_tables_local,
            );
            Worklist_Local::<Ephemeron, 64>::Publish(
                &raw mut (*MarkCompactCollector::local_weak_objects((*this).this_)).next_ephemerons_local,
            );
            rt::check!(
                Worklist_Local::<Ephemeron, 64>::IsLocalAndGlobalEmpty(
                    &raw const (*MarkCompactCollector::local_weak_objects((*this).this_)).current_ephemerons_local
                ),
                V8_Fatal,
                c"local_weak_objects() ->current_ephemerons_local.IsLocalAndGlobalEmpty()"
            );
            rt::check!(
                Worklist_Local::<Ephemeron, 64>::IsLocalEmpty(
                    &raw const (*MarkCompactCollector::local_weak_objects((*this).this_)).next_ephemerons_local
                ),
                V8_Fatal,
                c"local_weak_objects()->next_ephemerons_local.IsLocalEmpty()"
            );
            *(*this).iterations = (*(*this).iterations).wrapping_add(1);
            if !(another_ephemeron_iteration_main_thread
                || ConcurrentMarking::another_ephemeron_iteration(Heap::concurrent_marking((*(*this).this_).heap_)))
            {
                break;
            }
        }
        true
    }
}

impl MarkCompactCollector {
    /// Drains marking worklists for both V8 and the embedder in a loop until the
    /// transitive closure is reached. Is used by both the fixpoint and linear-time
    /// algorithms for ephemeron processing.
    pub unsafe fn ReachTransitiveClosureWithEmbedder_0(this: *mut Self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            Self::ProcessCppHeapWorklist(this);
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let mut objects_processed: usize = 0;
            let mut t_2 = Self::ProcessMarkingWorklist_0(this, TimeDelta::Max(), usize::MAX);
            tuple___ignore_type_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_0248b(
                &mut tie_const___ignore_type_usize(ignore_.p(), &raw mut objects_processed),
                &raw mut t_2,
            );
            total_objects_processed = total_objects_processed.wrapping_add(objects_processed);
            if !(!MarkingWorklists_Local::IsEmpty((*this).local_marking_worklists_.op_arrow())
                || !IsCppHeapMarkingFinished((*this).heap_, (*this).local_marking_worklists_.get()))
            {
                break;
            }
        }
        total_objects_processed > 0
    }

    pub unsafe fn ReachTransitiveClosureWithEmbedder_1(this: *mut Self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            Self::ProcessCppHeapWorklist(this);
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let mut objects_processed: usize = 0;
            let mut t_2 = Self::ProcessMarkingWorklist_1(this, TimeDelta::Max(), usize::MAX);
            tuple___ignore_type_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_0248b(
                &mut tie_const___ignore_type_usize(ignore_.p(), &raw mut objects_processed),
                &raw mut t_2,
            );
            total_objects_processed = total_objects_processed.wrapping_add(objects_processed);
            if !(!MarkingWorklists_Local::IsEmpty((*this).local_marking_worklists_.op_arrow())
                || !IsCppHeapMarkingFinished((*this).heap_, (*this).local_marking_worklists_.get()))
            {
                break;
            }
        }
        total_objects_processed > 0
    }

    /// Runs the linear-time ephemeron processing algorithm. It builds the
    /// key_to_values_ map for ephemeron pairs and uses it when draining the cppgc
    /// and V8 marking worklists. This phase doesn't support parallel marking.
    pub unsafe fn MarkTransitiveClosureLinear(this: *mut Self) {
        let _gc_tracer_scope9 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR,
            thread_kind::kMain,
        ));
        // This phase doesn't support parallel marking.
        // Update visitor to directly add new ephemerons to key_to_values_.
        MarkingVisitorBase::<MainMarkingVisitor>::SetKeyToValues(
            (*this).marking_visitor_.op_arrow() as *mut MarkingVisitorBase<MainMarkingVisitor>,
            &raw mut (*this).key_to_values_,
        );
        let mut ephemeron = Ephemeron::new();
        while Worklist_Local::<Ephemeron, 64>::Pop(
            &raw mut (*Self::local_weak_objects(this)).next_ephemerons_local,
            &raw mut ephemeron,
        ) {
            if Self::ApplyEphemeronSemantics(this, ephemeron.key, ephemeron.value)
                == mark_compact_collector_ephemeron_result::kUnresolved
            {
                let it = raw_hash_map_d8b2::try_emplace_Tagged_HeapObject_0_0(
                    &raw mut (*this).key_to_values_.base,
                    &raw const ephemeron.key,
                )
                .first;
                SmallVector_Tagged_HeapObject_1::push_back(
                    &raw mut (*raw_hash_set_3740_iterator::op_arrow(&raw const it)).second,
                    ephemeron.value,
                );
            }
        }
        Self::ReachTransitiveClosureWithEmbedder_1(this);
        // Check post-conditions after reaching the final transitive closure.
        rt::check!(
            Worklist_Local::<Ephemeron, 64>::IsLocalAndGlobalEmpty(
                &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
            ),
            V8_Fatal,
            c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        rt::check!(
            Worklist_Local::<Ephemeron, 64>::IsLocalAndGlobalEmpty(
                &raw const (*Self::local_weak_objects(this)).next_ephemerons_local
            ),
            V8_Fatal,
            c"local_weak_objects()->next_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        rt::check!(
            MarkingWorklists_Local::IsEmpty((*this).local_marking_worklists_.op_arrow()),
            V8_Fatal,
            c"local_marking_worklists_->IsEmpty()"
        );
        // Flush local ephemerons for main task to global pool.
        Worklist_Tagged_EphemeronHashTable_64_Local::Publish(
            &raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local,
        );
    }

    /// Perform wrapper tracing if in use.
    pub unsafe fn ProcessCppHeapWorklist(this: *mut Self) {
        let _gc_tracer_scope10 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_MARK_EMBEDDER_TRACING,
            thread_kind::kMain,
        ));
        CppHeap::AdvanceMarking(
            CppHeap::From((*(*this).heap_).cpp_heap_),
            TimeDelta::Max(),
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(usize::MAX),
            embedder_stack_state::kMayContainHeapPointers,
        );
    }
}

pub const kDeadlineCheckInterval: usize = 128;

impl MarkCompactCollector {
    pub unsafe fn ProcessMarkingWorklist_0(
        this: *mut Self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair<usize, usize> {
        let mut object = Tagged_HeapObject::new();
        let mut bytes_processed: usize = 0;
        let mut objects_processed: usize = 0;
        let is_per_context_mode = MarkingWorklists_Local::IsPerContextMode((*this).local_marking_worklists_.op_arrow());
        let isolate = Heap::isolate((*this).heap_);
        let start = TimeTicks::Now();
        let cage_base = PtrComprCageBase::new_Isolate_ptr(isolate);
        if (*this).parallel_marking_ && Self::UseBackgroundThreadsInCycle(this) {
            ConcurrentMarking::RescheduleJobIfNeeded(
                Heap::concurrent_marking((*this).heap_),
                garbage_collector::MARK_COMPACTOR,
                task_priority::kUserBlocking,
            );
        }
        while MarkingWorklists_Local::Pop((*this).local_marking_worklists_.op_arrow(), &raw mut object)
            || MarkingWorklists_Local::PopOnHold((*this).local_marking_worklists_.op_arrow(), &raw mut object)
        {
            // The marking worklist should never contain filler objects.
            rt::check!(!IsFreeSpaceOrFiller(object), V8_Fatal, c"!IsFreeSpaceOrFiller(object)");
            let map = HeapObject::map(object.op_arrow());
            if is_per_context_mode {
                let mut context: usize = 0;
                if NativeContextInferrer::Infer(
                    &raw mut (*this).native_context_inferrer_,
                    cage_base,
                    map,
                    object,
                    &raw mut context,
                ) {
                    MarkingWorklists_Local::SwitchToContext((*this).local_marking_worklists_.op_arrow(), context);
                }
            }
            let visited_size = HeapVisitor::<MainMarkingVisitor>::internal_Visit_Tagged_Map_Tagged_HeapObject_6ce0e(
                (*this).marking_visitor_.op_arrow() as *mut HeapVisitor<MainMarkingVisitor>,
                map,
                object,
            );
            if visited_size != 0 {
                MutablePage::IncrementLiveBytesAtomically(
                    MutablePage::FromHeapObject(Heap::isolate((*this).heap_), object),
                    visited_size as isize,
                );
            }
            if is_per_context_mode {
                NativeContextStats::IncrementSize(
                    &raw mut (*this).native_context_stats_,
                    MarkingWorklists_Local::Context((*this).local_marking_worklists_.op_arrow()),
                    map,
                    object,
                    visited_size,
                );
            }
            bytes_processed = bytes_processed.wrapping_add(visited_size);
            objects_processed = objects_processed.wrapping_add(1);
            // The below check is an optimized version of
            // `(objects_processed % kDeadlineCheckInterval) == 0`
            if (objects_processed & (kDeadlineCheckInterval - 1)) == 0
                && __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                    TimeTicks::Now().base.op_sub_TimeTicks(start).op_cmp(max_duration),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                break;
            }
            if bytes_processed >= max_bytes_to_process {
                break;
            }
        }
        __Cr_make_pair_T_T_525_9be21::<usize, usize>(bytes_processed, objects_processed)
    }

    pub unsafe fn ProcessMarkingWorklist_1(
        this: *mut Self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair<usize, usize> {
        let mut object = Tagged_HeapObject::new();
        let mut bytes_processed: usize = 0;
        let mut objects_processed: usize = 0;
        let is_per_context_mode = MarkingWorklists_Local::IsPerContextMode((*this).local_marking_worklists_.op_arrow());
        let isolate = Heap::isolate((*this).heap_);
        let start = TimeTicks::Now();
        let cage_base = PtrComprCageBase::new_Isolate_ptr(isolate);
        if (*this).parallel_marking_ && Self::UseBackgroundThreadsInCycle(this) {
            ConcurrentMarking::RescheduleJobIfNeeded(
                Heap::concurrent_marking((*this).heap_),
                garbage_collector::MARK_COMPACTOR,
                task_priority::kUserBlocking,
            );
        }
        while MarkingWorklists_Local::Pop((*this).local_marking_worklists_.op_arrow(), &raw mut object)
            || MarkingWorklists_Local::PopOnHold((*this).local_marking_worklists_.op_arrow(), &raw mut object)
        {
            // The marking worklist should never contain filler objects.
            rt::check!(!IsFreeSpaceOrFiller(object), V8_Fatal, c"!IsFreeSpaceOrFiller(object)");
            let it =
                raw_hash_set_3740::find_Tagged_HeapObject(&raw mut (*this).key_to_values_.base.base, &raw const object);
            if container_internal_op_ne_iterator_ref_iterator_ref_c0f7f::<
                FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
                Object_Hasher,
                Object_KeyEqualSafe,
                map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
            >(
                &raw const it,
                &raw_hash_set_3740::end::<map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>>(
                    &raw mut (*this).key_to_values_.base.base,
                ),
            ) {
                let range_1 = &raw mut (*raw_hash_set_3740_iterator::op_arrow(&raw const it)).second;
                for value in rt::values(
                    SmallVector_Tagged_HeapObject_1::begin(range_1),
                    SmallVector_Tagged_HeapObject_1::end(range_1),
                ) {
                    let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
                    if target_worklist.__Cr_to_bool_const_b2e93() {
                        Self::MarkObject(
                            this,
                            value,
                            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                        );
                    }
                }
                raw_hash_set_3740::erase(&raw mut (*this).key_to_values_.base.base, it);
            }
            let map = HeapObject::map(object.op_arrow());
            if is_per_context_mode {
                let mut context: usize = 0;
                if NativeContextInferrer::Infer(
                    &raw mut (*this).native_context_inferrer_,
                    cage_base,
                    map,
                    object,
                    &raw mut context,
                ) {
                    MarkingWorklists_Local::SwitchToContext((*this).local_marking_worklists_.op_arrow(), context);
                }
            }
            let visited_size = HeapVisitor::<MainMarkingVisitor>::internal_Visit_Tagged_Map_Tagged_HeapObject_6ce0e(
                (*this).marking_visitor_.op_arrow() as *mut HeapVisitor<MainMarkingVisitor>,
                map,
                object,
            );
            if visited_size != 0 {
                MutablePage::IncrementLiveBytesAtomically(
                    MutablePage::FromHeapObject(Heap::isolate((*this).heap_), object),
                    visited_size as isize,
                );
            }
            if is_per_context_mode {
                NativeContextStats::IncrementSize(
                    &raw mut (*this).native_context_stats_,
                    MarkingWorklists_Local::Context((*this).local_marking_worklists_.op_arrow()),
                    map,
                    object,
                    visited_size,
                );
            }
            bytes_processed = bytes_processed.wrapping_add(visited_size);
            objects_processed = objects_processed.wrapping_add(1);
            // The below check is an optimized version of
            // `(objects_processed % kDeadlineCheckInterval) == 0`
            if (objects_processed & (kDeadlineCheckInterval - 1)) == 0
                && __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                    TimeTicks::Now().base.op_sub_TimeTicks(start).op_cmp(max_duration),
                    _CmpUnspecifiedParam { _empty: 0 },
                )
            {
                break;
            }
            if bytes_processed >= max_bytes_to_process {
                break;
            }
        }
        __Cr_make_pair_T_T_525_9be21::<usize, usize>(bytes_processed, objects_processed)
    }

    /// Wrapper around `ApplyEphemeronSemantics`. Pushes unresolved ephemerons
    /// into next_ephemerons. Returns true if the ephemeron value was warked by
    /// this method.
    pub unsafe fn ProcessEphemeron(this: *mut Self, key: Tagged_HeapObject, value: Tagged_HeapObject) -> bool {
        let result = Self::ApplyEphemeronSemantics(this, key, value);
        if result == mark_compact_collector_ephemeron_result::kUnresolved {
            Worklist_Local::<Ephemeron, 64>::Push(
                &raw mut (*Self::local_weak_objects(this)).next_ephemerons_local,
                Ephemeron { key, value },
            );
            return true;
        }
        result == mark_compact_collector_ephemeron_result::kMarkedValue
    }

    /// Implements ephemeron semantics: Marks value if key is already reachable.
    pub unsafe fn ApplyEphemeronSemantics(
        this: *mut Self,
        key: Tagged_HeapObject,
        value: Tagged_HeapObject,
    ) -> MarkCompactCollector_EphemeronResult {
        // Objects in the shared heap are prohibited from being used as keys in
        // WeakMaps and WeakSets and therefore cannot be ephemeron keys, because that
        // would enable thread local -> shared heap edges.
        // Usually values that should not be marked are not added to the ephemeron
        // worklist. However, minor collection during incremental marking may promote
        // strings from the younger generation into the shared heap. This
        // ShouldMarkObject call catches those cases.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            // The value doesn't need to be marked in this GC, so no need to track
            // ephemeron further.
            return mark_compact_collector_ephemeron_result::kResolved;
        }
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState((*this).heap_, (*this).marking_state_, key) {
            if MarkingHelper::TryMarkAndPush_MarkingState(
                (*this).heap_,
                (*this).local_marking_worklists_.get(),
                (*this).marking_state_,
                *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                value,
            ) {
                mark_compact_collector_ephemeron_result::kMarkedValue
            } else {
                mark_compact_collector_ephemeron_result::kResolved
            }
        } else if (*(*this).marking_state_).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(value) {
            mark_compact_collector_ephemeron_result::kResolved
        } else {
            mark_compact_collector_ephemeron_result::kUnresolved
        }
    }

    /// Verify that ephemeron marking works as expected.
    pub unsafe fn VerifyEphemeronMarking(this: *mut Self) {}

    /// If the call-site of the top optimized code was not prepared for
    /// deoptimization, then treat embedded pointers in the code as strong as
    /// otherwise they can die and try to deoptimize the underlying code.
    pub unsafe fn ProcessTopOptimizedFrame(this: *mut Self, visitor: *mut ObjectVisitor, isolate: *mut Isolate) {
        {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(it, isolate, Isolate::thread_local_top(isolate));
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                if StackFrame::is_unoptimized_js(StackFrameIterator::frame(it)) {
                    return;
                }
                if StackFrame::is_optimized_js(StackFrameIterator::frame(it)) {
                    let lookup_result = StackFrame::GcSafeLookupCode(StackFrameIterator::frame(it));
                    if !GcSafeCode::has_instruction_stream(lookup_result.op_arrow()) {
                        return;
                    }
                    if !GcSafeCode::CanDeoptAt(
                        lookup_result.op_arrow(),
                        isolate,
                        StackFrame::maybe_unauthenticated_pc(StackFrameIterator::frame(it)),
                    ) {
                        let istream = internal_UncheckedCast_Tagged_Object_244_56155::<InstructionStream>(
                            GcSafeCode::raw_instruction_stream(lookup_result.op_arrow()),
                        );
                        InstructionStream_BodyDescriptor::IterateBody_ObjectVisitor(
                            HeapObject::map(istream.op_arrow() as *const HeapObject),
                            istream.base,
                            visitor,
                        );
                    }
                    return;
                }
                StackFrameIterator::Advance(it);
            }
        }
    }

    pub unsafe fn RecordObjectStats(this: *mut Self) {
        if !TracingFlags::is_gc_stats_enabled() {
            return;
        }
        // Cannot run during bootstrapping due to incomplete objects.
        if Bootstrapper::IsActive(Isolate::bootstrapper(Heap::isolate((*this).heap_))) {
            return;
        }
        Heap::CreateObjectStats((*this).heap_);
        let mut collector = ObjectStatsCollector::new(
            (*this).heap_,
            (*(*this).heap_).live_object_stats_.get(),
            (*(*this).heap_).dead_object_stats_.get(),
        );
        ObjectStatsCollector::Collect(&raw mut collector);
        if (__atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_gc_stats.p()).base.base,
            memory_order_relaxed,
        ) & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {
            rt::local!(live, stringstream);
            stringstream::ctor(live);
            let _live = rt::guard(live);
            rt::local!(dead, stringstream);
            stringstream::ctor(dead);
            let _dead = rt::guard(dead);
            ObjectStats::Dump((*(*this).heap_).live_object_stats_.op_arrow(), live);
            ObjectStats::Dump((*(*this).heap_).dead_object_stats_.op_arrow(), dead);
        }
        if (*v8_flags.p()).trace_gc_object_stats.to_bool() {
            ObjectStats::PrintJSON((*(*this).heap_).live_object_stats_.op_arrow(), c"live".as_ptr());
            ObjectStats::PrintJSON((*(*this).heap_).dead_object_stats_.op_arrow(), c"dead".as_ptr());
        }
        ObjectStats::CheckpointObjectStats((*(*this).heap_).live_object_stats_.op_arrow());
        ObjectStats::ClearObjectStats((*(*this).heap_).dead_object_stats_.op_arrow(), false);
    }
}

pub unsafe fn ShouldRetainMap(
    heap: *mut Heap,
    marking_state: *mut MarkingState,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    age: i32,
) -> bool {
    if age == 0 {
        // The map has aged. Do not retain this map.
        return false;
    }
    let constructor = Map::GetConstructor(map.op_arrow());
    if !IsHeapObject(constructor)
        || MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
            heap,
            marking_state,
            Cast_HeapObject_Object_Tagged(constructor, SourceLocation::CurrentIfDebug()),
        )
    {
        // The constructor is dead, no new objects with this map can
        // be created. Do not retain this map.
        return false;
    }
    true
}

impl MarkCompactCollector {
    /// Retain dying maps for `v8_flags.retain_maps_for_n_gc` garbage collections
    /// to increase chances of reusing of map transition tree in future.
    pub unsafe fn RetainMaps(this: *mut Self) {
        // Retaining maps increases the chances of reusing map transitions at some
        // memory cost, hence disable it when trying to reduce memory footprint more
        // aggressively.
        let should_retain_maps =
            !Heap::ShouldReduceMemory((*this).heap_) && (*v8_flags.p()).retain_maps_for_n_gc.to_i32() != 0;
        {
            rt::local!(range_1, vector_Tagged_WeakArrayList);
            Heap::FindAllRetainedMaps(range_1, (*this).heap_);
            let _range_1 = rt::guard(range_1);
            for retained_maps in rt::values(
                vector_Tagged_WeakArrayList::begin(range_1).__i_,
                vector_Tagged_WeakArrayList::end(range_1).__i_,
            ) {
                let retained_maps_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut WeakArrayList::length(retained_maps.op_arrow()),
                );
                let mut i: u32 = 0;
                while i < retained_maps_len {
                    'next: {
                        let value = WeakArrayList::Get(retained_maps.op_arrow(), i);
                        let mut map_heap_object = Tagged_HeapObject::new();
                        if !value.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                            &raw mut map_heap_object,
                        ) {
                            break 'next;
                        }
                        let age = WeakArrayList::Get(retained_maps.op_arrow(), i.wrapping_add(1)).base.ToSmi().value();
                        let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                            map_heap_object,
                            SourceLocation::CurrentIfDebug(),
                        );
                        let new_age: i32 = if should_retain_maps
                            && MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
                                (*this).heap_,
                                (*this).marking_state_,
                                map.base,
                            ) {
                            if ShouldRetainMap((*this).heap_, (*this).marking_state_, map, age) {
                                if MarkingHelper::ShouldMarkObject((*this).heap_, map.base).__Cr_to_bool_const_b2e93() {
                                    MarkingHelper::TryMarkAndPush_MarkingState(
                                        (*this).heap_,
                                        (*this).local_marking_worklists_.get(),
                                        (*this).marking_state_,
                                        marking_helper_worklist_target::kRegular,
                                        map.base,
                                    );
                                }
                            }
                            if age > 0 { age.wrapping_sub(1) } else { 0 }
                        } else {
                            (*v8_flags.p()).retain_maps_for_n_gc.to_i32()
                        };
                        // Compact the array and update the age.
                        if new_age != age {
                            WeakArrayList::Set(retained_maps.op_arrow(), i.wrapping_add(1), Smi::FromInt(new_age));
                        }
                    }
                    i = i.wrapping_add(2);
                }
            }
        }
    }

    pub unsafe fn MarkLiveObjects(this: *mut Self) {
        let _gc_tracer_scope11 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), GCTracer_Scope::MC_MARK, thread_kind::kMain));
        let was_marked_incrementally = !IncrementalMarking::IsStopped(Heap::incremental_marking((*this).heap_));
        if was_marked_incrementally {
            let incremental_marking = Heap::incremental_marking((*this).heap_);
            let _gc_tracer_scope12 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_FINISH_INCREMENTAL,
                thread_kind::kMain,
            ));
            IncrementalMarking::Stop(incremental_marking);
            MarkingBarrier::PublishAll((*this).heap_);
            // Incremental marking might leave ephemerons in main task's local
            // buffer, flush it into global pool.
            Worklist_Local::<Ephemeron, 64>::Publish(&raw mut (*Self::local_weak_objects(this)).next_ephemerons_local);
        }
        CppHeap::EnterFinalPause(CppHeap::From((*(*this).heap_).cpp_heap_), (*(*this).heap_).embedder_stack_state_);
        rt::local!(root_visitor, RootMarkingVisitor);
        RootMarkingVisitor::ctor(root_visitor, this);
        let _root_visitor = rt::guard(root_visitor);
        {
            let _gc_tracer_scope13 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_ROOTS,
                thread_kind::kMain,
            ));
            Self::MarkRoots(this, root_visitor as *mut RootVisitor);
        }
        {
            let _gc_tracer_scope14 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_CLIENT_HEAPS,
                thread_kind::kMain,
            ));
            Self::MarkObjectsFromClientHeaps(this);
        }
        {
            let _gc_tracer_scope15 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_RETAIN_MAPS,
                thread_kind::kMain,
            ));
            Self::RetainMaps(this);
        }
        if (*v8_flags.p()).parallel_marking.to_bool() && Self::UseBackgroundThreadsInCycle(this) {
            let _gc_tracer_scope16 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_FULL_CLOSURE_PARALLEL,
                thread_kind::kMain,
            ));
            (*this).parallel_marking_ = true;
            Self::MarkTransitiveClosureFixpoint(this);
            (*this).parallel_marking_ = false;
        }
        {
            let _gc_tracer_scope17 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_ROOTS,
                thread_kind::kMain,
            ));
            Self::MarkRootsFromConservativeStack(this, root_visitor as *mut RootVisitor);
        }
        {
            let _gc_tracer_scope18 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_FULL_CLOSURE_SERIAL,
                thread_kind::kMain,
            ));
            // Complete the transitive closure single-threaded to avoid races with
            // multiple threads when processing weak maps and embedder heaps.
            rt::check!(
                ConcurrentMarking::IsStopped(Heap::concurrent_marking((*this).heap_)),
                V8_Fatal,
                c"heap_->concurrent_marking()->IsStopped()"
            );
            // Lock the process-global mutex here and mark cross-thread roots again.
            // This is done as late as possible to keep locking durations short.
            CppHeap::EnterProcessGlobalAtomicPause(CppHeap::From(Heap::cpp_heap((*this).heap_)));
            if !Self::MarkTransitiveClosureFixpoint(this) {
                Self::MarkTransitiveClosureLinear(this);
            }
            rt::check!(
                MarkingWorklists_Local::IsEmpty((*this).local_marking_worklists_.op_arrow()),
                V8_Fatal,
                c"local_marking_worklists_->IsEmpty()"
            );
            rt::check!(
                Worklist_Local::<Ephemeron, 64>::IsLocalAndGlobalEmpty(
                    &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
                ),
                V8_Fatal,
                c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
            );
            rt::check!(
                IsCppHeapMarkingFinished((*this).heap_, (*this).local_marking_worklists_.get()),
                V8_Fatal,
                c"IsCppHeapMarkingFinished(heap_, local_marking_worklists_.get())"
            );
            Self::VerifyEphemeronMarking(this);
        }
        if was_marked_incrementally {
            // Disable the marking barrier after concurrent/parallel marking has
            // finished as it will reset page flags that share the same bitmap as
            // the evacuation candidate bit.
            MarkingBarrier::DeactivateAll((*this).heap_);
            TracedHandles::SetIsMarking(Isolate::traced_handles(Heap::isolate((*this).heap_)), false);
        }
        (*this).epoch_ = (*this).epoch_.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelItem {
    pub name_: *const i8,
    pub successors_: SmallVector_ParallelItem_ptr_4,
    pub predecessors_: SmallVector_ParallelItem_ptr_4,
    pub finished_predecessors: usize,
    pub trace_id_: usize,
    pub action_: __Cr_function_fn_06830,
    pub is_done_: bool,
}

impl ParallelItem {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_06830::__Cr_dtor_4a6b9(&raw mut (*this).action_);
        SmallVector_ParallelItem_ptr_4::base_dtor_3888b(&raw mut (*this).predecessors_);
        SmallVector_ParallelItem_ptr_4::base_dtor_3888b(&raw mut (*this).successors_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        action: *mut __Cr_function_fn_06830,
        dependencies: *mut SmallVector_ParallelItem_ptr_4,
    ) {
        (*this).name_ = name;
        SmallVector_ParallelItem_ptr_4::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).successors_);
        SmallVector_ParallelItem_ptr_4::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }>(
            &raw mut (*this).predecessors_,
            dependencies,
        );
        (*this).finished_predecessors = 0;
        (*this).trace_id_ = this as usize;
        (*this).action_ = __Cr_function_fn_06830::__Cr_new_function_fn_ref_2a9e5(action);
        (*this).is_done_ = false;
        for item in rt::values(
            SmallVector_ParallelItem_ptr_4::begin(&raw mut (*this).predecessors_),
            SmallVector_ParallelItem_ptr_4::end(&raw mut (*this).predecessors_),
        ) {
            Self::add_successor(item, this);
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        __Cr_function_fn_06830::__Cr_call_T_T_const_0e045(&raw const (*this).action_, this, delegate);
    }

    #[inline]
    pub unsafe fn successors(this: *const Self) -> *const SmallVector_ParallelItem_ptr_4 {
        &raw const (*this).successors_
    }

    #[inline]
    pub unsafe fn predecessors(this: *const Self) -> *const SmallVector_ParallelItem_ptr_4 {
        &raw const (*this).predecessors_
    }

    #[inline]
    pub unsafe fn is_done(this: *const Self) -> bool { (*this).is_done_ }

    #[inline]
    pub unsafe fn SetDone(this: *mut Self) { (*this).is_done_ = true; }

    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn add_successor(this: *mut Self, item: *mut Self) {
        SmallVector_ParallelItem_ptr_4::push_back(&raw mut (*this).successors_, item);
    }

    #[inline]
    pub unsafe fn AllPredecessorFinished(this: *mut Self) -> bool {
        (*this).finished_predecessors = (*this).finished_predecessors.wrapping_add(1);
        (*this).finished_predecessors == SmallVector_ParallelItem_ptr_4::size(&raw const (*this).predecessors_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelClearingJob {
    pub base: JobTask,
    pub collector_: *mut MarkCompactCollector,
    pub ready_items_mutex_: Mutex,
    pub ready_items_: vector_ParallelItem_ptr,
    pub all_items_: vector_unique_ptr_ParallelItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelClearingJob_vtable {
    pub destroy: unsafe fn(*mut ParallelClearingJob),
    pub delete: unsafe fn(*mut ParallelClearingJob),
    pub Run: unsafe fn(*mut ParallelClearingJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ParallelClearingJob, usize) -> usize,
}

pub static ParallelClearingJob_VTABLE: rt::Const<(rt::VTable<ParallelClearingJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParallelClearingJob_vtable {
            destroy: ParallelClearingJob::dtor,
            delete: |p0| unsafe {
                ParallelClearingJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ParallelClearingJob::Run,
            GetMaxConcurrency: ParallelClearingJob::GetMaxConcurrency,
        },
    },));

impl ParallelClearingJob {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, collector: *mut MarkCompactCollector) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const ParallelClearingJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector_ = collector;
        Mutex::ctor(&raw mut (*this).ready_items_mutex_);
        (*this).ready_items_ = vector_ParallelItem_ptr::new();
        (*this).all_items_ = vector_unique_ptr_ParallelItem::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::CheckAllItemsDone(this);
        vector_unique_ptr_ParallelItem::__Cr_dtor_9bf87(&raw mut (*this).all_items_);
        vector_ParallelItem_ptr::__Cr_dtor_6810b(&raw mut (*this).ready_items_);
        Mutex::dtor(&raw mut (*this).ready_items_mutex_);
        JobTask::dtor(this as *mut JobTask);
    }

    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let item: *mut ParallelItem;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).ready_items_mutex_));
            if vector_ParallelItem_ptr::empty(&raw const (*this).ready_items_) {
                return;
            }
            item = *vector_ParallelItem_ptr::back(&raw mut (*this).ready_items_);
            rt::check!(!ParallelItem::is_done(item), V8_Fatal, c"!item->is_done()");
            vector_ParallelItem_ptr::__Cr_pop_back_a6347(&raw mut (*this).ready_items_);
            let range_1 = ParallelItem::predecessors(item);
            for dependency in rt::values(
                SmallVector_ParallelItem_ptr_4::begin_const(range_1),
                SmallVector_ParallelItem_ptr_4::end_const(range_1),
            ) {
                rt::check!(ParallelItem::is_done(dependency), V8_Fatal, c"dependency->is_done()");
            }
        }
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap((*this).collector_))));
        ParallelItem::Run(item, delegate);
        let mut added_to_ready = false;
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).ready_items_mutex_));
            ParallelItem::SetDone(item);
            let range_2 = ParallelItem::successors(item);
            for dependent_item in rt::values(
                SmallVector_ParallelItem_ptr_4::begin_const(range_2),
                SmallVector_ParallelItem_ptr_4::end_const(range_2),
            ) {
                if ParallelItem::AllPredecessorFinished(dependent_item) {
                    vector_ParallelItem_ptr::__Cr_push_back_T_7444b(&raw mut (*this).ready_items_, dependent_item);
                    added_to_ready = true;
                }
            }
        }
        if added_to_ready {
            ((**(delegate as *const *const JobDelegate_vtable)).NotifyConcurrencyIncrease)(delegate);
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).ready_items_mutex_));
        let wanted = vector_ParallelItem_ptr::size(&raw const (*this).ready_items_).wrapping_add(worker_count);
        if !(*v8_flags.p()).parallel_gc_clearing.to_bool()
            || !MarkCompactCollector::UseBackgroundThreadsInCycle((*this).collector_)
        {
            return wanted.min(1);
        }
        wanted
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, mut item: unique_ptr_ParallelItem) -> *mut ParallelItem {
        let _item = rt::guard(&raw mut item);
        if SmallVector_ParallelItem_ptr_4::empty(ParallelItem::predecessors(item.op_arrow())) {
            vector_ParallelItem_ptr::__Cr_push_back_T_780bf(&raw mut (*this).ready_items_, item.get());
        }
        let result = item.get();
        vector_unique_ptr_ParallelItem::__Cr_push_back_T_73067(&raw mut (*this).all_items_, &raw mut item);
        result
    }

    #[inline]
    pub unsafe fn CheckAllItemsDone(this: *mut Self) {
        rt::check!(vector_ParallelItem_ptr::empty(&raw const (*this).ready_items_), V8_Fatal, c"ready_items_.empty()");
        for item in rt::each(
            vector_unique_ptr_ParallelItem::begin(&raw mut (*this).all_items_).__i_,
            vector_unique_ptr_ParallelItem::end(&raw mut (*this).all_items_).__i_,
        ) {
            rt::check!(ParallelItem::is_done((*item).op_arrow()), V8_Fatal, c"item->is_done()");
        }
    }

    #[inline]
    pub unsafe fn DumpGraph(this: *mut Self) {
        PrintF(c"digraph clearing_dependency_graph {\n".as_ptr(), rt::va!());
        for item in rt::each(
            vector_unique_ptr_ParallelItem::begin(&raw mut (*this).all_items_).__i_,
            vector_unique_ptr_ParallelItem::end(&raw mut (*this).all_items_).__i_,
        ) {
            PrintF(
                c"  \"%p\" [label=\"%s\"];\n".as_ptr(),
                rt::va!((*item).get(), ParallelItem::name((*item).op_arrow())),
            );
            let range_2 = ParallelItem::successors((*item).op_arrow());
            for dependent in rt::each(
                SmallVector_ParallelItem_ptr_4::begin_const(range_2),
                SmallVector_ParallelItem_ptr_4::end_const(range_2),
            ) {
                PrintF(c"  \"%p\" -> \"%p\";\n".as_ptr(), rt::va!((*item).get(), *dependent));
            }
        }
        PrintF(c"}\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelItemBuilder {
    pub name_: *const i8,
    pub action_: __Cr_function_fn_06830,
    pub dependencies_: SmallVector_ParallelItem_ptr_4,
}

impl rt::Destroy for ParallelItemBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelItemBuilder) { ParallelItemBuilder::dtor(this) }
}

impl ParallelItemBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_ParallelItem_ptr_4::base_dtor_3888b(&raw mut (*this).dependencies_);
        __Cr_function_fn_06830::__Cr_dtor_4a6b9(&raw mut (*this).action_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8, action: *mut __Cr_function_fn_06830) {
        (*this).name_ = name;
        (*this).action_ = __Cr_function_fn_06830::__Cr_new_function_fn_ref_84cf4(action);
        SmallVector_ParallelItem_ptr_4::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).dependencies_);
    }

    #[inline]
    pub unsafe fn DependsOn(this: *mut Self, dependency: *mut ParallelItem, enable_if: bool) -> *mut Self {
        if dependency.is_null() || !enable_if {
            return this;
        }
        SmallVector_ParallelItem_ptr_4::push_back(&raw mut (*this).dependencies_, dependency);
        this
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, job: *const unique_ptr_ParallelClearingJob) -> *mut ParallelItem {
        let mut item =
            make_unique_ParallelItem_18c2((*this).name_, &raw mut (*this).action_, &raw mut (*this).dependencies_);
        let _item = rt::guard(&raw mut item);
        let ptr = item.get();
        ParallelClearingJob::Enqueue((*job).op_arrow(), unique_ptr_ParallelItem::new(&raw mut item));
        ptr
    }
}

pub unsafe fn MakeParallelItem(ret: *mut ParallelItemBuilder, name: *const i8, action: *mut __Cr_function_fn_06830) {
    ParallelItemBuilder::ctor(
        ret,
        name,
        &mut rt::scoped(__Cr_function_fn_06830::__Cr_new_function_fn_ref_84cf4(action)).0,
    );
}

impl MarkCompactCollector {
    /// Clear non-live references in weak cells, transition and descriptor arrays,
    /// and deoptimize dependent code of non-live maps.
    pub unsafe fn ClearNonLiveReferences(this: *mut Self) {
        let _gc_tracer_scope19 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), GCTracer_Scope::MC_CLEAR, thread_kind::kMain));
        let mut parallel_clearing_job = make_unique_ParallelClearingJob_0(this);
        let _parallel_clearing_job = rt::guard(&raw mut parallel_clearing_job);
        let isolate = Heap::isolate((*this).heap_);
        let mut string_table_removed_count = atomic_i32::__Cr_new_T_c444d(0);
        // Clear Isolate::topmost_script_having_context slot if it's not alive.
        let maybe_caller_context =
            Tagged_Object::new_TaggedImpl_1_usize(Isolate::topmost_script_having_context(isolate).base.base);
        if maybe_caller_context.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
            && MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
                (*this).heap_,
                (*this).marking_state_,
                Cast_HeapObject_Object_Tagged(maybe_caller_context, SourceLocation::CurrentIfDebug()),
            )
        {
            Isolate::clear_topmost_script_having_context(isolate);
        }
        // Clear the EnqueueMicrotask cache if the NativeContext is not alive.
        let cached_context = Isolate::current_microtask_native_context(isolate);
        if cached_context.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
            && MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
                (*this).heap_,
                (*this).marking_state_,
                Cast_HeapObject_Object_Tagged(cached_context, SourceLocation::CurrentIfDebug()),
            )
        {
            Isolate::set_current_microtask_native_context(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            );
            IsolateData::set_current_microtask_queue(
                Isolate::isolate_data(isolate),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
        }
        if Isolate::OwnsStringTables(isolate) {
            let string_table = Isolate::string_table(isolate);
            StringTable::DropOldData(string_table);
            // Splitting the string table into chunks for parallel processing. Never
            // choose more than kMaxStringTableChunks and each chunk should have at
            // least kMinStringTableChunkSize entries.
            let kMaxStringTableChunks: i32 = 8;
            let kMinStringTableChunkSize: i32 = 1024;
            let capacity = StringTable::Capacity(string_table);
            let target_chunk_count =
                capacity.wrapping_add(kMinStringTableChunkSize).wrapping_sub(1) / kMinStringTableChunkSize;
            let chunk_count = kMaxStringTableChunks.min(target_chunk_count).max(1);
            let chunk_size: i32 = rt::div(capacity.wrapping_add(chunk_count).wrapping_sub(1), chunk_count);
            for chunk in 0..chunk_count {
                let start = chunk.wrapping_mul(chunk_size);
                let end = capacity.min(start.wrapping_add(chunk_size));
                {
                    rt::temp!(t_2, __Cr_function_fn_06830);
                    rt::temp!(t_1, ParallelItemBuilder);
                    MakeParallelItem(t_1.p(), c"ClearStringTable".as_ptr(), {
                        __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_93aea(
                            t_2.p(),
                            MarkCompactCollector_ClearNonLiveReferences_Lambda_2835 {
                                this_: this,
                                isolate,
                                start,
                                end,
                                string_table_removed_count: &raw mut string_table_removed_count,
                            },
                        );
                        t_2.live()
                    });
                    ParallelItemBuilder::Enqueue(t_1.live(), &raw const parallel_clearing_job);
                }
            }
        }
        let clear_external_string_table: *mut ParallelItem = {
            rt::temp!(t_4, __Cr_function_fn_06830);
            rt::temp!(t_3, ParallelItemBuilder);
            MakeParallelItem(t_3.p(), c"ClearExternalStringTable".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_15d87(
                    t_4.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2864 { this_: this },
                );
                t_4.live()
            });
            ParallelItemBuilder::Enqueue(t_3.live(), &raw const parallel_clearing_job)
        };
        let clear_weak_global_handles: *mut ParallelItem = {
            rt::temp!(t_6, __Cr_function_fn_06830);
            rt::temp!(t_5, ParallelItemBuilder);
            MakeParallelItem(t_5.p(), c"ClearWeakGlobalHandles".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_1296a(
                    t_6.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2875 { this_: this, isolate },
                );
                t_6.live()
            });
            ParallelItemBuilder::Enqueue(t_5.live(), &raw const parallel_clearing_job)
        };
        // We depend on `IterateWeakRootsForPhantomHandles()` being called
        // before `ProcessOldCodeCandidates()` in order to identify flushed
        // bytecode in the CPU profiler.
        let process_old_code_candidates_item: *mut ParallelItem = {
            rt::temp!(t_8, __Cr_function_fn_06830);
            rt::temp!(t_7, ParallelItemBuilder);
            MakeParallelItem(t_7.p(), c"ProcessOldCodeCandidates".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_941a6(
                    t_8.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2896 { this_: this },
                );
                t_8.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(t_7.live(), clear_weak_global_handles, true),
                &raw const parallel_clearing_job,
            )
        };
        let mark_dependent_code_for_deopt: *mut ParallelItem = {
            rt::temp!(t_10, __Cr_function_fn_06830);
            rt::temp!(t_9, ParallelItemBuilder);
            MakeParallelItem(t_9.p(), c"MarkDependentCodeForDeoptimization".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_479eb(
                    t_10.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2911 { this_: this },
                );
                t_10.live()
            });
            ParallelItemBuilder::Enqueue(t_9.live(), &raw const parallel_clearing_job)
        };
        // MarkDependentCodeForDeoptimization updates dispatch table entries.
        {
            rt::temp!(t_12, __Cr_function_fn_06830);
            rt::temp!(t_11, ParallelItemBuilder);
            MakeParallelItem(t_11.p(), c"SweepJSDispatchTable".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_029d6(
                    t_12.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2925 { this_: this, isolate },
                );
                t_12.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(t_11.live(), mark_dependent_code_for_deopt, true),
                &raw const parallel_clearing_job,
            );
        }
        // TODO(olivf, 42204201): If we make the bytecode accessible from the dispatch
        // table this could also be implemented during JSDispatchTable::Sweep.
        {
            rt::temp!(t_14, __Cr_function_fn_06830);
            rt::temp!(t_13, ParallelItemBuilder);
            MakeParallelItem(t_13.p(), c"ClearFlushedJsFunctions".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_1c4c3(
                    t_14.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2968 { this_: this },
                );
                t_14.live()
            });
            ParallelItemBuilder::Enqueue(t_13.live(), &raw const parallel_clearing_job);
        }
        let process_all_weak_references: *mut ParallelItem = {
            rt::temp!(t_16, __Cr_function_fn_06830);
            rt::temp!(t_15, ParallelItemBuilder);
            MakeParallelItem(t_15.p(), c"ProcessAllWeakReferences".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_9e625(
                    t_16.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2976 { this_: this },
                );
                t_16.live()
            });
            ParallelItemBuilder::Enqueue(t_15.live(), &raw const parallel_clearing_job)
        };
        let clear_maps_items: *mut ParallelItem = {
            rt::temp!(t_18, __Cr_function_fn_06830);
            rt::temp!(t_17, ParallelItemBuilder);
            MakeParallelItem(t_17.p(), c"ClearMaps".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_e6b0d(
                    t_18.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2988 { this_: this },
                );
                t_18.live()
            });
            ParallelItemBuilder::Enqueue(t_17.live(), &raw const parallel_clearing_job)
        };
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t_20, __Cr_function_fn_06830);
            rt::temp!(t_19, ParallelItemBuilder);
            MakeParallelItem(t_19.p(), c"ClearTrivialWeakRefs".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_698fb(
                    t_20.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3000 { this_: this },
                );
                t_20.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(
                    ParallelItemBuilder::DependsOn(
                        ParallelItemBuilder::DependsOn(t_19.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t_22, __Cr_function_fn_06830);
            rt::temp!(t_21, ParallelItemBuilder);
            MakeParallelItem(t_21.p(), c"ClearTrustedWeakRefs".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_d21f9(
                    t_22.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3021 { this_: this },
                );
                t_22.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(
                    ParallelItemBuilder::DependsOn(
                        ParallelItemBuilder::DependsOn(t_21.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t_24, __Cr_function_fn_06830);
            rt::temp!(t_23, ParallelItemBuilder);
            MakeParallelItem(t_23.p(), c"ClearNonTrivialWeakRefs".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_88bf6(
                    t_24.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3042 { this_: this },
                );
                t_24.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(
                    ParallelItemBuilder::DependsOn(
                        ParallelItemBuilder::DependsOn(t_23.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // The external string table needs to be processed first. Dropping
        // external strings also updates their entries in the external pointer
        // table.
        // CollectPhantomCallbackData() accesses the external pointer table for
        // embedder fields.
        {
            rt::temp!(t_26, __Cr_function_fn_06830);
            rt::temp!(t_25, ParallelItemBuilder);
            MakeParallelItem(t_25.p(), c"SweepExternalPointerTable".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_35d86(
                    t_26.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3063 { this_: this },
                );
                t_26.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(
                    ParallelItemBuilder::DependsOn(t_25.live(), clear_external_string_table, true),
                    clear_weak_global_handles,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Flushing old SFIs modifies trusted pointer table.
        {
            rt::temp!(t_28, __Cr_function_fn_06830);
            rt::temp!(t_27, ParallelItemBuilder);
            MakeParallelItem(t_27.p(), c"SweepTrustedPointerTable".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_fc0ce(
                    t_28.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3102 { this_: this },
                );
                t_28.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(t_27.live(), process_old_code_candidates_item, true),
                &raw const parallel_clearing_job,
            );
        }
        {
            rt::temp!(t_30, __Cr_function_fn_06830);
            rt::temp!(t_29, ParallelItemBuilder);
            MakeParallelItem(t_29.p(), c"SweepWasmCodePointerTable".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_d2292(
                    t_30.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3121 { this_: this },
                );
                t_30.live()
            });
            ParallelItemBuilder::Enqueue(t_29.live(), &raw const parallel_clearing_job);
        }
        {
            rt::temp!(t_32, __Cr_function_fn_06830);
            rt::temp!(t_31, ParallelItemBuilder);
            MakeParallelItem(t_31.p(), c"ClearWeakCollections".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_a675f(
                    t_32.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3130 { this_: this },
                );
                t_32.live()
            });
            ParallelItemBuilder::Enqueue(t_31.live(), &raw const parallel_clearing_job);
        }
        // Both tasks access the dirty_js_finalization_registries_list.
        // ProcessAllWeakReferences() iterates/updates it and ProcessJSWeakRefs()
        // loads it for posting the cleanup task.
        {
            rt::temp!(t_34, __Cr_function_fn_06830);
            rt::temp!(t_33, ParallelItemBuilder);
            MakeParallelItem(t_33.p(), c"ProcessJSWeakRefs".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_36201(
                    t_34.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3138 { this_: this },
                );
                t_34.live()
            });
            ParallelItemBuilder::Enqueue(
                ParallelItemBuilder::DependsOn(t_33.live(), process_all_weak_references, true),
                &raw const parallel_clearing_job,
            );
        }
        if (*v8_flags.p()).print_gc_clearing_dependency_graph.to_bool() {
            ParallelClearingJob::DumpGraph(parallel_clearing_job.op_arrow());
        }
        {
            let _gc_tracer_scope36 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_CLEAR_JOIN_JOB,
                thread_kind::kMain,
            ));
            let mut job = Platform::CreateJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserBlocking,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ParallelClearingJob>(
                    &raw mut parallel_clearing_job,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c60e.p() }),
            );
            let _job = rt::guard(&raw mut job);
            let this_35 = job.op_arrow();
            ((**(this_35 as *const *const JobHandle_vtable)).Join)(this_35);
        }
        // Finish clearing the string table after all parallel jobs have completed.
        if Isolate::OwnsStringTables(isolate) {
            let removed = __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
                &raw const string_table_removed_count.base.base,
                memory_order_relaxed,
            );
            if removed > 0 {
                StringTable::NotifyElementsRemoved(Isolate::string_table(isolate), removed);
            }
        }
        Logger::WeakCodeClearEvent(Isolate::logger(Heap::isolate((*this).heap_)));
        if FlagValues::sticky_mark_bits.to_bool() {
            // TODO(333906585): Consider adjusting the dchecks that happen on clearing
            // and move this phase into MarkingBarrier::DeactivateAll.
            Heap::DeactivateMajorGCInProgressFlag(Self::heap(this));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2835 {
    pub this_: *mut MarkCompactCollector,
    pub isolate: *mut Isolate,
    pub start: i32,
    pub end: i32,
    pub string_table_removed_count: *mut atomic_i32,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2835 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope20 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer(MarkCompactCollector::heap((*this).this_)),
            GCTracer_Scope::MC_CLEAR_STRING_TABLE,
            delegate,
        ));
        // Prune the string table removing all strings only pointed to
        // by the string table.  Cannot use string_table() here because
        // the string table is marked.
        let string_table = Isolate::string_table((*this).isolate);
        let mut internalized_visitor = InternalizedStringTableCleaner::new(MarkCompactCollector::heap((*this).this_));
        StringTable::IterateElementsRange(
            string_table,
            &raw mut internalized_visitor as *mut RootVisitor,
            (*this).start,
            (*this).end,
        );
        let removed = InternalizedStringTableCleaner::PointersRemoved(&raw const internalized_visitor);
        if removed > 0 {
            __Cr___atomic_base_b8bb1::<i32>::fetch_add(
                (*this).string_table_removed_count as *mut __Cr___atomic_base_b8bb1<i32>,
                removed,
                memory_order_relaxed,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2864 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2864 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope21 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_EXTERNAL_STRING_TABLE,
            delegate,
        ));
        let mut external_visitor = ExternalStringTableCleanerVisitor::new((*(*this).this_).heap_);
        Heap_ExternalStringTable::Iterate(
            &raw mut (*(*(*this).this_).heap_).external_string_table_,
            &raw mut external_visitor as *mut RootVisitor,
        );
        Heap_ExternalStringTable::CleanUp(&raw mut (*(*(*this).this_).heap_).external_string_table_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2875 {
    pub this_: *mut MarkCompactCollector,
    pub isolate: *mut Isolate,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2875 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope22 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_WEAK_GLOBAL_HANDLES,
            delegate,
        ));
        GlobalHandles::IterateWeakRootsForPhantomHandles(
            Isolate::global_handles((*this).isolate),
            Some(MarkCompactCollector::IsUnmarkedHeapObject_plain),
        );
        TracedHandles::ResetDeadNodes(
            Isolate::traced_handles((*this).isolate),
            Some(MarkCompactCollector::IsUnmarkedHeapObject_plain),
        );
        if Isolate::is_shared_space_isolate((*this).isolate) {
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_48181(
                Isolate::global_safepoint((*this).isolate),
                MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2886 { _empty: 0 },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2886 {
    pub _empty: u8,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2886 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        GlobalHandles::IterateWeakRootsForPhantomHandles(
            Isolate::global_handles(client),
            Some(MarkCompactCollector::IsUnmarkedSharedHeapObject_plain),
        );
        // No need to reset traced handles since they are always strong.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2896 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2896 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope23 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_FLUSHABLE_BYTECODE,
            delegate,
        ));
        MarkCompactCollector::ProcessOldCodeCandidates((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2911 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2911 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        // This method may be called from within a DisallowDeoptimizations
        // scope. Temporarily allow deopts for marking code for deopt. This
        // is not doing the deopt yet and the actual deopts will be bailed
        // out on later if the current safepoint is not safe for deopts.
        // TODO(357636610): Reconsider whether the DisallowDeoptimization
        // scopes are truly needed.
        rt::local!(allow_deoptimization, AllowDeoptimization);
        AllowDeoptimization::ctor_Isolate_ptr(allow_deoptimization, Heap::isolate((*(*this).this_).heap_));
        let _allow_deoptimization = rt::guard(allow_deoptimization);
        MarkCompactCollector::MarkDependentCodeForDeoptimization((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2925 {
    pub this_: *mut MarkCompactCollector,
    pub isolate: *mut Isolate,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2925 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope24 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_SWEEP_JS_DISPATCH_TABLE,
            delegate,
        ));
        let jdt = Isolate::js_dispatch_table((*this).isolate);
        let mut compile_lazy =
            Builtins::code(Isolate::builtins(Heap::isolate((*(*this).this_).heap_)), builtin::CompileLazy);
        let mut mark_flushed =
            Builtins::code(Isolate::builtins(Heap::isolate((*(*this).this_).heap_)), builtin::MarkFlushed);
        JSDispatchTable::Sweep_Lambda(
            jdt,
            Heap::js_dispatch_table_space((*(*this).this_).heap_),
            Isolate::counters(Heap::isolate((*(*this).this_).heap_)),
            MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934 {
                this_: (*this).this_,
                compile_lazy: &raw mut compile_lazy,
                mark_flushed: &raw mut mark_flushed,
                isolate: &raw const (*this).isolate,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934 {
    pub this_: *mut MarkCompactCollector,
    pub compile_lazy: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    pub mark_flushed: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    pub isolate: *const *mut Isolate,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934 {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut JSDispatchEntry) {
        let code = JSDispatchEntry::GetCode(entry);
        if MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
            (*(*this).this_).heap_,
            (*(*this).this_).marking_state_,
            code.base,
        ) {
            // Baseline flushing: if the Code object is no longer
            // alive, it must have been flushed and so we replace it
            // with the CompileLazy builtin. Once we use leaptiering
            // on all platforms, we can probably simplify the other
            // code related to baseline flushing.

            // Currently, we can also see optimized code here. This
            // happens when a FeedbackCell for which no JSFunctions
            // remain references optimized code. However, in that
            // case we probably do want to delete the optimized code,
            // so that is working as intended. It does mean, however,
            // that we cannot DCHECK here that we only see baseline
            // code.
            JSDispatchEntry::SetCodeAndEntrypointPointer(
                entry,
                (*(*this).compile_lazy).base.base.ptr(),
                Code::instruction_start((*(*this).mark_flushed).op_arrow()),
                *(*this).isolate,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2968 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2968 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope25 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_FLUSHED_JS_FUNCTIONS,
            delegate,
        ));
        MarkCompactCollector::ClearFlushedJsFunctions((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2976 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2976 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope26 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_WEAK_LISTS,
            delegate,
        ));
        // Process the weak references.
        let mut mark_compact_object_retainer =
            MarkCompactWeakObjectRetainer::new((*this).this_, (*(*this).this_).marking_state_);
        Heap::ProcessAllWeakReferences(
            (*(*this).this_).heap_,
            &raw mut mark_compact_object_retainer as *mut WeakObjectRetainer,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_2988 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_2988 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope27 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_MAPS,
            delegate,
        ));
        // ClearFullMapTransitions must be called before weak references are
        // cleared.
        MarkCompactCollector::ClearFullMapTransitions((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3000 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3000 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope28 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer(MarkCompactCollector::heap((*this).this_)),
            GCTracer_Scope::MC_CLEAR_WEAK_REFERENCES_TRIVIAL,
            delegate,
        ));
        MarkCompactCollector::ClearTrivialWeakReferences((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3021 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3021 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope29 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer(MarkCompactCollector::heap((*this).this_)),
            GCTracer_Scope::MC_CLEAR_WEAK_REFERENCES_TRUSTED,
            delegate,
        ));
        MarkCompactCollector::ClearTrustedWeakReferences((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3042 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3042 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope30 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer(MarkCompactCollector::heap((*this).this_)),
            GCTracer_Scope::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL,
            delegate,
        ));
        MarkCompactCollector::ClearNonTrivialWeakReferences((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3063 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3063 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope31 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_SWEEP_EXTERNAL_POINTER_TABLE,
            delegate,
        ));
        let isolate = Heap::isolate((*(*this).this_).heap_);
        // External pointer table sweeping needs to happen before evacuating
        // live objects as it may perform table compaction, which requires
        // objects to still be at the same location as during marking.
        //
        // Note we explicitly do NOT run SweepAndCompact on
        // read_only_external_pointer_space since these entries are all immortal
        // by definition.
        ExternalPointerTable::EvacuateAndSweepAndCompact(
            Isolate::external_pointer_table(isolate),
            Heap::old_external_pointer_space(Isolate::heap(isolate)),
            Heap::young_external_pointer_space(Isolate::heap(isolate)),
            Isolate::counters(isolate),
        );
        ExternalPointerTable_Space::AssertEmpty(Heap::young_external_pointer_space(Isolate::heap(isolate)));
        if Isolate::owns_shareable_data(isolate) {
            ExternalPointerTable::SweepAndCompact(
                Isolate::shared_external_pointer_table(isolate),
                Isolate::shared_external_pointer_space(isolate),
                Isolate::counters(isolate),
            );
        }
        CppHeapPointerTable::SweepAndCompact(
            Isolate::cpp_heap_pointer_table(isolate),
            Heap::cpp_heap_pointer_space(Isolate::heap(isolate)),
            Isolate::counters(isolate),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3102 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3102 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope32 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_SWEEP_TRUSTED_POINTER_TABLE,
            delegate,
        ));
        let isolate = Heap::isolate((*(*this).this_).heap_);
        TrustedPointerTable::Sweep(
            Isolate::trusted_pointer_table(isolate),
            Heap::trusted_pointer_space((*(*this).this_).heap_),
            Isolate::counters(isolate),
        );
        if Isolate::owns_shareable_data(isolate) {
            TrustedPointerTable::Sweep(
                Isolate::shared_trusted_pointer_table(isolate),
                Isolate::shared_trusted_pointer_space(isolate),
                Isolate::counters(isolate),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3121 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3121 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope33 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_SWEEP_WASM_CODE_POINTER_TABLE,
            delegate,
        ));
        WasmCodePointerTable::SweepSegments(
            GetProcessWideWasmCodePointerTable(),
            2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3130 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3130 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope34 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_WEAK_COLLECTIONS,
            delegate,
        ));
        MarkCompactCollector::ClearWeakCollections((*this).this_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearNonLiveReferences_Lambda_3138 {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_ClearNonLiveReferences_Lambda_3138 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ParallelItem, delegate: *mut JobDelegate) {
        let _gc_tracer_scope35 = rt::scoped(GCTracer_Scope::new_JobDelegate_ptr(
            Heap::tracer((*(*this).this_).heap_),
            GCTracer_Scope::MC_CLEAR_JS_WEAK_REFERENCES,
            delegate,
        ));
        MarkCompactCollector::ProcessJSWeakRefs((*this).this_, delegate);
    }
}

impl MarkCompactCollector {
    pub unsafe fn MarkDependentCodeForDeoptimization(this: *mut Self) {
        let MarkForDeoptimization = MarkCompactCollector_MarkDependentCodeForDeoptimization_Lambda { this_: this };
        let mut weak_object_in_code = HeapObjectAndCode::new();
        while Worklist_Local::<HeapObjectAndCode, 64>::Pop(
            &raw mut (*Self::local_weak_objects(this)).weak_objects_in_code_local,
            &raw mut weak_object_in_code,
        ) {
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                weak_object_in_code.heap_object,
            ) {
                MarkCompactCollector_MarkDependentCodeForDeoptimization_Lambda::call(
                    &raw const MarkForDeoptimization,
                    weak_object_in_code.code,
                );
            }
        }
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        let mut dispatch_handle_in_code = DispatchHandleAndCode::new();
        while Worklist_Local::<DispatchHandleAndCode, 64>::Pop(
            &raw mut (*Self::local_weak_objects(this)).weak_dispatch_handles_in_code_local,
            &raw mut dispatch_handle_in_code,
        ) {
            if !JSDispatchTable::IsMarked(jdt, dispatch_handle_in_code.dispatch_handle) {
                MarkCompactCollector_MarkDependentCodeForDeoptimization_Lambda::call(
                    &raw const MarkForDeoptimization,
                    dispatch_handle_in_code.code,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_MarkDependentCodeForDeoptimization_Lambda {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_MarkDependentCodeForDeoptimization_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, code: internal_Tagged_c3d49<Code, Tagged_HeapObject>) {
        if Code::embedded_objects_cleared(code.op_arrow()) {
            // If embedded objects have been cleared then the code is already
            // marked for deoptimizations.
            return;
        }
        if !Code::marked_for_deoptimization(code.op_arrow()) {
            Code::SetMarkedForDeoptimization(
                code.op_arrow(),
                Heap::isolate((*(*this).this_).heap_),
                lazy_deoptimize_reason::kWeakObjects,
            );
            (*(*this).this_).have_code_to_deoptimize_ = true;
        }
        Code::ClearEmbeddedObjectsAndJSDispatchHandles(code.op_arrow(), (*(*this).this_).heap_);
    }
}

impl MarkCompactCollector {
    /// Checks if the given weak cell is a simple transition from the parent map
    /// of the given dead target. If so it clears the transition and trims
    /// the descriptor array of the parent if needed.
    pub unsafe fn ClearPotentialSimpleMapTransition(
        this: *mut Self,
        dead_target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        let potential_parent = Map::constructor_or_back_pointer(dead_target.op_arrow());
        if IsMap(potential_parent) {
            let parent = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                potential_parent,
                SourceLocation::CurrentIfDebug(),
            );
            if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                parent.base,
            ) && TransitionsAccessor::HasSimpleTransitionTo(
                &mut TransitionsAccessor::new(Heap::isolate((*this).heap_), parent, false),
                dead_target,
            ) {
                Self::ClearPotentialSimpleMapTransition_Tagged_Map(this, parent, dead_target);
            }
        }
    }

    pub unsafe fn ClearPotentialSimpleMapTransition_Tagged_Map(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        dead_target: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        // Take ownership of the descriptor array.
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        let descriptors = Map::instance_descriptors(map.op_arrow());
        if descriptors.base.base.op_eq::<1>(Map::instance_descriptors(dead_target.op_arrow()).base.base)
            && number_of_own_descriptors > 0
        {
            Self::TrimDescriptorArray(this, map, descriptors);
        }
    }

    /// Special handling for clearing map slots.
    /// Returns true if the slot was cleared.
    pub unsafe fn SpecialClearMapSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
    ) -> bool {
        Self::ClearPotentialSimpleMapTransition(this, map);
        // Special handling for clearing field type entries, identified by their host
        // being a descriptor array.
        // TODO(olivf): This whole special handling of field-type clearing
        // could be replaced by eagerly triggering field type dependencies and
        // generalizing field types, as soon as a field-type map becomes
        // unstable.
        if IsDescriptorArray_Tagged_HeapObject(host) {
            // We want to distinguish two cases:
            // 1. There are no instances of the descriptor owner's map left.
            // 2. The field type is not up to date because the stored object
            //    migrated away to a different map.
            // In case (1) it makes sense to clear the field type such that we
            // can learn a new one should we ever start creating instances
            // again.
            // In case (2) we must not re-learn a new field type. Doing so could
            // lead us to learning a field type that is not consistent with
            // still existing object's contents. To conservatively identify case
            // (1) we check the stability of the dead map.
            let location = CompressedMaybeObjectSlot::new_T::<CompressedHeapObjectSlot>(slot.base);
            if Map::is_stable(map.op_arrow()) && FieldType::kFieldTypesCanBeClearedOnGC {
                location.store(Tagged_MaybeObject::new_FieldType(FieldType::None_()));
            } else {
                location.store(Tagged_MaybeObject::new_FieldType(FieldType::Any()));
            }
            return true;
        }
        false
    }

    /// Flushes a weakly held bytecode array from a shared function info.
    pub unsafe fn FlushBytecodeFromSFI(
        this: *mut Self,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        // Retain objects required for uncompiled data.
        let inferred_name = SharedFunctionInfo::inferred_name(shared_info.op_arrow());
        let start_position = SharedFunctionInfo::StartPosition(shared_info.op_arrow());
        let end_position = SharedFunctionInfo::EndPosition(shared_info.op_arrow());
        {
            rt::temp!(t_1, __Cr_function_fn_667c0);
            SharedFunctionInfo::DiscardCompiledMetadata(shared_info.op_arrow(), Heap::isolate((*this).heap_), {
                __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_40eea(
                    t_1.p(),
                    MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301 { _empty: 0 },
                );
                t_1.live()
            });
        }
        // The size of the bytecode array should always be larger than an
        // UncompiledData object.
        // Replace the bytecode with an uncompiled data object.
        let bytecode_array =
            SharedFunctionInfo::GetBytecodeArrayForGC(shared_info.op_arrow(), Heap::isolate((*this).heap_));
        // With in-sandbox corruption, the SFI::trusted_function_data_ handle could be
        // swapped before getting flushed. The SBXCHECK ensures that we haven't marked
        // this bytecode as live, so we don't flush out functions that are currently
        // executing on the stack.
        rt::check!(
            !MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                bytecode_array.base
            ),
            V8_Fatal,
            c"!MarkingHelper::IsMarkedOrAlwaysLive( heap_, non_atomic_marking_state_, bytecode_array)"
        );
        // Make the old handle unusable. We don't zap it eagerly since other SFI might
        // point to the same bytecode array.
        ExposedTrustedObject::Unpublish(
            bytecode_array.op_arrow() as *mut ExposedTrustedObject,
            IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
        );
        let compiled_data = bytecode_array.base;
        let compiled_data_start = compiled_data.address();
        let compiled_data_size = HeapObject::Size(compiled_data.op_arrow());
        let chunk = MutablePage::FromAddress(Heap::isolate((*this).heap_), compiled_data_start);
        // Clear any recorded slots for the compiled data as being invalid.
        RememberedSet::<0>::RemoveRange::<0>(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<1>::RemoveRange::<1>(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<3>::RemoveRange::<3>(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<2>::RemoveRange::<2>(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<5>::RemoveRange::<5>(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            FREE_EMPTY_BUCKETS,
        );
        // Swap the map, using set_map_after_allocation to avoid verify heap checks
        // which are not necessary since we are doing this during the GC atomic pause.
        HeapObject::set_map_after_allocation::<Isolate>(
            compiled_data.op_arrow(),
            Heap::isolate((*this).heap_),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new((*this).heap_).uncompiled_data_without_preparse_data_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        // Create a filler object for any left over space in the bytecode array.
        if !HeapLayout::InAnyLargeSpace(compiled_data) {
            let aligned_filler_offset = size_of::<UncompiledDataWithoutPreparseData>() as i32;
            Heap::CreateFillerObjectAt(
                (*this).heap_,
                compiled_data.address().wrapping_add(aligned_filler_offset as usize),
                compiled_data_size.wrapping_sub(aligned_filler_offset),
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
        }
        // Initialize the uncompiled data.
        let uncompiled_data =
            TrustedCast_Tagged_HeapObject::<UncompiledData>(compiled_data, SourceLocation::CurrentIfDebug());
        // We allocate the new handle here.
        {
            rt::temp!(t_2, __Cr_function_fn_667c0);
            UncompiledData::InitAfterBytecodeFlush(
                uncompiled_data.op_arrow(),
                Heap::isolate((*this).heap_),
                inferred_name,
                start_position,
                end_position,
                {
                    __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_4233a(
                        t_2.p(),
                        MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372 { _empty: 0 },
                    );
                    t_2.live()
                },
            );
        }
        // Mark the uncompiled data as black, and ensure all fields have already been
        // marked.
        if MarkingHelper::GetLivenessMode((*this).heap_, uncompiled_data.base) == marking_helper_liveness_mode::kMarkbit
        {
            MarkingStateBase::<MarkingState, 0>::TryMarkAndAccountLiveBytes(
                (*this).marking_state_ as *mut MarkingStateBase<MarkingState, 0>,
                uncompiled_data.base,
            );
        }
        // Mark the new entry in the trusted pointer table as alive.
        let table = Isolate::trusted_pointer_table(Heap::isolate((*this).heap_));
        let space = Heap::trusted_pointer_space((*this).heap_);
        TrustedPointerTable::Mark(
            table,
            space,
            ExposedTrustedObject::self_trusted_pointer_handle(uncompiled_data.op_arrow() as *const ExposedTrustedObject),
        );
        SharedFunctionInfo::set_uncompiled_data(shared_info.op_arrow(), uncompiled_data, UPDATE_WRITE_BARRIER);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301 {
    pub _empty: u8,
}

impl MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372 {
    pub _empty: u8,
}

impl MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }
}

impl MarkCompactCollector {
    /// Clears bytecode arrays / baseline code that have not been executed for
    /// multiple collections.
    pub unsafe fn ProcessOldCodeCandidates(this: *mut Self) {
        let mut flushing_candidate = internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new();
        let mut number_of_flushed_sfis: i32 = 0;
        let isolate = Heap::isolate((*this).heap_);
        while Worklist_Tagged_SharedFunctionInfo_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).code_flushing_candidates_local,
            &raw mut flushing_candidate,
        ) {
            // If the data is unpublished, it means another SFI sharing the same
            // BytecodeArray has already flushed it and unpublished the handle.
            //
            // Before flushing:
            // +------+      +------------+      +---------------+
            // | SFI1 | ---> | old_handle | <--> | BytecodeArray |
            // +------+      +------------+      +---------------+
            //                     ^
            // +------+            |
            // | SFI2 | -----------+
            // +------+
            //
            // After flushing SFI1:
            // +------+      +------------+      +----------------+
            // | SFI1 | ---> | new_handle | <--> | UncompiledData |
            // +------+      +------------+      +----------------+
            //                                           ^
            // +------+      +------------+              |
            // | SFI2 | ---> | old_handle | -------------+
            // +------+      +------------+ (unpublished)
            //
            // In that case, we must not try to resolve the handle normally but instead
            // manually update to the new canonical handle.
            let is_unpublished = SharedFunctionInfo::HasUnpublishedTrustedData(
                flushing_candidate.op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            );
            if is_unpublished {
                let handle = HeapObject::Relaxed_ReadField_u32(
                    flushing_candidate.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, trusted_function_data_),
                );
                // Read the object from the table. It is now an UncompiledData.
                let obj_addr = TrustedPointerTable::GetMaybeUnpublished(
                    Isolate::trusted_pointer_table(isolate),
                    handle,
                    TagRange::new(kBytecodeArrayTrustedPointerTag),
                );
                let trusted_obj =
                    internal_UncheckedCast_Tagged_Object_244_56155::<TrustedObject>(Tagged_Object::new_usize(obj_addr));
                let uncompiled_data = SbxCast_UncompiledData_d888(trusted_obj, SourceLocation::CurrentIfDebug());
                // Update the SFI UncompiledData. This effectively updates us from
                // old_handle to new_handle.
                SharedFunctionInfo::set_uncompiled_data(
                    flushing_candidate.op_arrow(),
                    uncompiled_data,
                    UPDATE_WRITE_BARRIER,
                );
                // We want to continue here on purpose to trigger DiscardCompiledMetadata
                // eventually.
            }
            let is_bytecode_live: bool = if (*v8_flags.p()).flush_baseline_code.to_bool()
                && SharedFunctionInfo::HasBaselineCode(flushing_candidate.op_arrow())
            {
                Self::ProcessOldBaselineSFI(this, flushing_candidate)
            } else {
                Self::ProcessOldBytecodeSFI(this, flushing_candidate)
            };
            if !is_bytecode_live {
                number_of_flushed_sfis = number_of_flushed_sfis.wrapping_add(1);
            }
        }
        if (*v8_flags.p()).trace_flush_code.to_bool() {
            PrintIsolate(
                isolate as *mut rt::c_void,
                c"%d flushed SharedFunctionInfo(s)\n".as_ptr(),
                rt::va!(number_of_flushed_sfis),
            );
        }
    }

    pub unsafe fn ProcessOldBytecodeSFI(
        this: *mut Self,
        flushing_candidate: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        // During flushing a BytecodeArray is transformed into an UncompiledData
        // in place. Seeing an UncompiledData here implies that another
        // SharedFunctionInfo had a reference to the same BytecodeArray and
        // flushed it before processing this candidate. This can happen when using
        // CloneSharedFunctionInfo().
        let isolate = Heap::isolate((*this).heap_);
        let bytecode_already_decompiled = SharedFunctionInfo::HasUncompiledData(
            flushing_candidate.op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        );
        if !bytecode_already_decompiled {
            // Check if the bytecode is still live.
            let bytecode = SharedFunctionInfo::GetBytecodeArrayForGC(flushing_candidate.op_arrow(), isolate);
            if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                bytecode.base,
            ) {
                return true;
            }
        }
        Self::FlushSFI(this, flushing_candidate, bytecode_already_decompiled);
        false
    }

    pub unsafe fn ProcessOldBaselineSFI(
        this: *mut Self,
        flushing_candidate: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        let baseline_code = SharedFunctionInfo::baseline_code(flushing_candidate.op_arrow(), kAcquireLoad);
        // Safe to do a relaxed load here since the Code was acquire-loaded.
        let baseline_istream = Code::instruction_stream_RelaxedLoadTag(baseline_code.op_arrow(), kRelaxedLoad);
        let baseline_bytecode_or_interpreter_data = Code::bytecode_or_interpreter_data(baseline_code.op_arrow()).base;
        // During flushing a BytecodeArray is transformed into an UncompiledData
        // in place. Seeing an UncompiledData here implies that another
        // SharedFunctionInfo had a reference to the same BytecodeArray and
        // flushed it before processing this candidate. This can happen when using
        // CloneSharedFunctionInfo().
        let bytecode_already_decompiled = IsUncompiledData_Tagged_HeapObject(baseline_bytecode_or_interpreter_data);
        let mut is_bytecode_live = false;
        if !bytecode_already_decompiled {
            let bytecode =
                SharedFunctionInfo::GetBytecodeArrayForGC(flushing_candidate.op_arrow(), Heap::isolate((*this).heap_));
            is_bytecode_live = MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                bytecode.base,
            );
        }
        if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
            (*this).heap_,
            (*this).non_atomic_marking_state_,
            baseline_istream.base,
        ) {
            // Currently baseline code holds bytecode array strongly and it is
            // always ensured that bytecode is live if baseline code is live. Hence
            // baseline code can safely load bytecode array without any additional
            // checks. In future if this changes we need to update these checks to
            // flush code if the bytecode is not live and also update baseline code
            // to bailout if there is no bytecode.
            // Regardless of whether the Code is a Code or
            // the InstructionStream itself, if the InstructionStream is live then
            // the Code has to be live and will have been marked via
            // the owning JSFunction.
        } else if is_bytecode_live || bytecode_already_decompiled {
            // Reset the function_data field to the BytecodeArray, InterpreterData,
            // or UncompiledData found on the baseline code. We can skip this step
            // if the BytecodeArray is not live and not already decompiled, because
            // FlushBytecodeFromSFI below will set the function_data field.
            SharedFunctionInfo::FlushBaselineCode(flushing_candidate.op_arrow());
        }
        if !is_bytecode_live {
            Self::FlushSFI(this, flushing_candidate, bytecode_already_decompiled);
        }
        is_bytecode_live
    }

    pub unsafe fn FlushSFI(
        this: *mut Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        bytecode_already_decompiled: bool,
    ) {
        // If baseline code flushing is disabled we should only flush bytecode
        // from functions that don't have baseline data.
        if bytecode_already_decompiled {
            {
                rt::temp!(t_1, __Cr_function_fn_667c0);
                SharedFunctionInfo::DiscardCompiledMetadata(sfi.op_arrow(), Heap::isolate((*this).heap_), {
                    __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_cde99(
                        t_1.p(),
                        MarkCompactCollector_FlushSFI_Lambda { _empty: 0 },
                    );
                    t_1.live()
                });
            }
        } else {
            // If the BytecodeArray is dead, flush it, which will replace the field
            // with an uncompiled data object.
            Self::FlushBytecodeFromSFI(this, sfi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_FlushSFI_Lambda {
    pub _empty: u8,
}

impl MarkCompactCollector_FlushSFI_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }
}

impl MarkCompactCollector {
    /// Resets any JSFunctions which have had their bytecode flushed.
    pub unsafe fn ClearFlushedJsFunctions(this: *mut Self) {
        let mut flushed_js_function = internal_Tagged_c3d49::<JSFunction, Tagged_HeapObject>::new();
        while Worklist_Tagged_JSFunction_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).flushed_js_functions_local,
            &raw mut flushed_js_function,
        ) {
            let mut gc_notify_updated_slot = MarkCompactCollector_ClearFlushedJsFunctions_Lambda { _empty: 0 };
            {
                rt::temp!(t_1, __Cr_optional_695cf<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>);
                JSFunction::ResetIfCodeFlushed(flushed_js_function.op_arrow(), Heap::isolate((*this).heap_), {
                    __Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::ctor_Lambda_ref_0(t_1.p(), &raw mut gc_notify_updated_slot);
                    t_1.live()
                });
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ClearFlushedJsFunctions_Lambda {
    pub _empty: u8,
}

impl MarkCompactCollector_ClearFlushedJsFunctions_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_Object,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(
            object,
            slot,
            Cast_HeapObject_Object_Tagged(target, SourceLocation::CurrentIfDebug()),
        );
    }
}

impl MarkCompactCollector {
    /// Compact every array in the global list of transition arrays and
    /// trim the corresponding descriptor array if a transition target is non-live.
    pub unsafe fn ClearFullMapTransitions(this: *mut Self) {
        let mut array = internal_Tagged_c3d49::<TransitionArray, Tagged_HeapObject>::new();
        let isolate = Heap::isolate((*this).heap_);
        while Worklist_Tagged_TransitionArray_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).transition_arrays_local,
            &raw mut array,
        ) {
            let num_transitions = TransitionArray::number_of_transitions(array.op_arrow());
            if num_transitions > 0 {
                let mut map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
                // The array might contain "undefined" elements because it's not yet
                // filled. Allow it.
                if TransitionArray::GetTargetIfExists(array.op_arrow(), 0, isolate, &raw mut map) {
                    let constructor_or_back_pointer = Map::constructor_or_back_pointer(map.op_arrow());
                    if IsSmi_Tagged_Object(constructor_or_back_pointer) {
                        // This map is still being deserialized. Skip transition clearing to
                        // prevent premature descriptor array trimming during
                        // deserialization.
                        continue;
                    }
                    let parent = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                        Map::constructor_or_back_pointer(map.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let parent_is_alive = MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                        (*this).heap_,
                        (*this).non_atomic_marking_state_,
                        parent.base,
                    );
                    let descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject> = if parent_is_alive {
                        Map::instance_descriptors(parent.op_arrow())
                    } else {
                        internal_Tagged_c3d49::<DescriptorArray, Tagged_HeapObject>::new()
                    };
                    let descriptors_owner_died = Self::CompactTransitionArray(this, parent, array, descriptors);
                    if descriptors_owner_died {
                        Self::TrimDescriptorArray(this, parent, descriptors);
                    }
                }
            }
        }
    }

    /// Returns false if no maps have died, or if the transition array is
    /// still being deserialized.
    pub unsafe fn TransitionArrayNeedsCompaction(
        this: *mut Self,
        transitions: internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>,
        num_transitions: i32,
    ) -> bool {
        for i in 0..num_transitions {
            let raw_target = TransitionArray::GetRawTarget(transitions.op_arrow(), i);
            if raw_target.base.internal_IsSmi_const_be119() {
                // This target is still being deserialized. Abort compaction to prevent
                // premature descriptor array trimming during deserialization.
                return false;
            } else if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                TransitionsAccessor::GetTargetFromRaw(raw_target).base,
            ) {
                return true;
            }
        }
        false
    }

    pub unsafe fn CompactTransitionArray(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        transitions: internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    ) -> bool {
        let num_transitions = TransitionArray::number_of_transitions(transitions.op_arrow());
        if !Self::TransitionArrayNeedsCompaction(this, transitions, num_transitions) {
            return false;
        }
        let mut descriptors_owner_died = false;
        let mut transition_index: i32 = 0;
        // Compact all live transitions to the left.
        for i in 0..num_transitions {
            let target = TransitionArray::GetTarget(transitions.op_arrow(), i);
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                target.base,
            ) {
                if !descriptors.base.is_null()
                    && Map::instance_descriptors(target.op_arrow()).base.base.op_eq::<1>(descriptors.base.base)
                {
                    descriptors_owner_died = true;
                }
                continue;
            }
            if i != transition_index {
                let key = TransitionArray::GetKey(transitions.op_arrow(), i);
                TransitionArray::SetKey(transitions.op_arrow(), transition_index, key);
                let key_slot = TransitionArray::GetKeySlot(transitions.op_arrow(), transition_index);
                Self::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(transitions.base, key_slot, key.base);
                let raw_target = TransitionArray::GetRawTarget(transitions.op_arrow(), i);
                TransitionArray::SetRawTarget(transitions.op_arrow(), transition_index, raw_target);
                let target_slot = TransitionArray::GetTargetSlot(transitions.op_arrow(), transition_index);
                Self::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(
                    transitions.base,
                    target_slot,
                    raw_target.base.GetHeapObject::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                );
            }
            transition_index = transition_index.wrapping_add(1);
        }
        // If there are no transitions to be cleared, return.
        if transition_index == num_transitions {
            return false;
        }
        // Note that we never eliminate a transition array, though we might right-trim
        // such that number_of_transitions() == 0. If this assumption changes,
        // TransitionArray::Insert() will need to deal with the case that a transition
        // array disappeared during GC.
        let old_capacity_in_entries = TransitionArray::Capacity(transitions.op_arrow());
        if transition_index < old_capacity_in_entries {
            let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                transitions.op_arrow() as *const FixedArrayBase,
            ));
            let new_capacity = TransitionArray::ToKeyIndex(transition_index) as u32;
            Heap::RightTrimArray::<TransitionArray>((*this).heap_, transitions, new_capacity, old_capacity);
            TransitionArray::SetNumberOfTransitions(transitions.op_arrow(), transition_index);
        }
        descriptors_owner_died
    }
}

pub unsafe fn RightTrimDescriptorArray(
    heap: *mut Heap,
    array: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    descriptors_to_trim: i32,
) {
    let old_nof_all_descriptors = DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32;
    let new_nof_all_descriptors = old_nof_all_descriptors.wrapping_sub(descriptors_to_trim);
    let start = DescriptorArray::GetDescriptorSlot(array.op_arrow(), new_nof_all_descriptors).base.address();
    let end = DescriptorArray::GetDescriptorSlot(array.op_arrow(), old_nof_all_descriptors).base.address();
    let chunk = MutablePage::FromHeapObject(Heap::isolate(heap), array.base);
    RememberedSet::<0>::RemoveRange::<0>(chunk, start, end, KEEP_EMPTY_BUCKETS);
    RememberedSet::<1>::RemoveRange::<1>(chunk, start, end, KEEP_EMPTY_BUCKETS);
    RememberedSet::<3>::RemoveRange::<3>(chunk, start, end, KEEP_EMPTY_BUCKETS);
    RememberedSet::<2>::RemoveRange::<2>(chunk, start, end, KEEP_EMPTY_BUCKETS);
    let aligned_start = start;
    let aligned_end = end;
    if aligned_start < aligned_end {
        Heap::CreateFillerObjectAt(
            heap,
            aligned_start,
            aligned_end.wrapping_sub(aligned_start) as i32,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
    }
    if ShouldZapGarbage() {
        ZapBlock(start, aligned_start.wrapping_sub(start), kZapValue);
    }
    DescriptorArray::set_number_of_all_descriptors(array.op_arrow(), new_nof_all_descriptors as i16, kReleaseStore);
}

pub unsafe fn TrimEnumCache(
    heap: *mut Heap,
    map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
) {
    let mut live_enum = Map::EnumLength(map.op_arrow());
    if live_enum == kInvalidEnumCacheSentinel {
        live_enum = Map::NumberOfEnumerableProperties(map.op_arrow());
    }
    if live_enum == 0 {
        DescriptorArray::ClearEnumCache(descriptors.op_arrow());
        return;
    }
    let enum_cache = DescriptorArray::enum_cache(descriptors.op_arrow());
    let keys = EnumCache::keys(enum_cache.op_arrow());
    let keys_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow() as *const FixedArrayBase,
    ));
    if live_enum as u32 >= keys_length {
        return;
    }
    Heap::RightTrimArray_FixedArray(heap, keys, live_enum as u32, keys_length);
    let indices = EnumCache::indices(enum_cache.op_arrow());
    let indices_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        indices.op_arrow() as *const FixedArrayBase,
    ));
    if live_enum as u32 >= indices_length {
        return;
    }
    Heap::RightTrimArray_FixedArray(heap, indices, live_enum as u32, indices_length);
}

impl MarkCompactCollector {
    pub unsafe fn TrimDescriptorArray(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
    ) {
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            return;
        }
        let can_trim = !Heap::IsGCWithStack((*this).heap_)
            && (Heap::ShouldReduceMemory((*this).heap_) || (*v8_flags.p()).stress_descriptor_array_trimming.to_bool());
        let to_trim = (DescriptorArray::number_of_all_descriptors(descriptors.op_arrow()) as i32)
            .wrapping_sub(number_of_own_descriptors);
        if to_trim > 0 {
            DescriptorArray::set_number_of_descriptors(descriptors.op_arrow(), number_of_own_descriptors as i16);
            if can_trim {
                RightTrimDescriptorArray((*this).heap_, descriptors, to_trim);
            } else {
                MemsetTagged_T::<CompressedObjectSlot>(
                    DescriptorArray::GetDescriptorSlot(descriptors.op_arrow(), number_of_own_descriptors).base,
                    Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(
                        ReadOnlyRoots::new((*this).heap_).undefined_value(),
                    ),
                    to_trim.wrapping_mul(DescriptorArray::kEntrySize) as usize,
                );
            }
            TrimEnumCache((*this).heap_, map, descriptors);
            DescriptorArray::Sort(descriptors.op_arrow());
        }
        Map::set_owns_descriptors(map.op_arrow(), true);
    }

    /// After all reachable objects have been marked those weak map entries
    /// with an unreachable key are removed from all encountered weak maps.
    /// The linked list of all encountered weak maps is destroyed.
    pub unsafe fn ClearWeakCollections(this: *mut Self) {
        let mut table = internal_Tagged_c3d49::<EphemeronHashTable, Tagged_HeapObject>::new();
        while Worklist_Tagged_EphemeronHashTable_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local,
            &raw mut table,
        ) {
            let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key = Cast_HeapObject_Object_Tagged(
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::KeyAt::<
                        { kEntrySize },
                        { kElementsStartIndex },
                    >(
                        table.op_arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>, i
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                    (*this).heap_,
                    (*this).non_atomic_marking_state_,
                    key,
                ) {
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::RemoveEntry(
                        table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
    }

    /// Common implementation of the above two.
    pub unsafe fn ClearWeakReferences_d5e8(
        this: *mut Self,
        worklist: *mut Worklist_HeapObjectAndSlot_64_Local,
        cleared_weak_ref: Tagged_HeapObjectReference,
    ) {
        let mut slot = HeapObjectAndSlotPOD::<CompressedHeapObjectSlot>::detail_new_fd84e();
        while Worklist_HeapObjectAndSlot_64_Local::Pop(worklist, &raw mut slot) {
            let mut value = Tagged_HeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::new_T::<CompressedHeapObjectSlot>(slot.slot.base);
            if location
                .load()
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut value)
            {
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                    (*this).heap_,
                    (*this).non_atomic_marking_state_,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(slot.heap_object, slot.slot, value);
                } else {
                    // The value of the weak reference is non-live.
                    // This is a non-atomic store, which is fine as long as we only have a
                    // single clearing job.
                    location
                        .store(Tagged_MaybeObject::internal_new_T_674_85e65::<HeapObjectReference>(cleared_weak_ref));
                }
            }
        }
    }

    pub unsafe fn ClearWeakReferences_edbf(
        this: *mut Self,
        worklist: *mut Worklist_TrustedObjectAndSlot_64_Local,
        cleared_weak_ref: Tagged_HeapObjectReference,
    ) {
        let mut slot = HeapObjectAndSlotPOD::<ProtectedMaybeObjectSlot>::detail_new_32289();
        while Worklist_TrustedObjectAndSlot_64_Local::Pop(worklist, &raw mut slot) {
            let mut value = Tagged_HeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = slot.slot;
            if location
                .base
                .internal_load_const_fedb2()
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut value)
            {
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                    (*this).heap_,
                    (*this).non_atomic_marking_state_,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::RecordSlot_ProtectedMaybeObjectSlot_0_Tagged_HeapObject(slot.heap_object, slot.slot, value);
                } else {
                    // The value of the weak reference is non-live.
                    // This is a non-atomic store, which is fine as long as we only have a
                    // single clearing job.
                    location.base.store_Tagged_MaybeObject(Tagged_MaybeObject::internal_new_T_674_85e65::<
                        HeapObjectReference,
                    >(cleared_weak_ref));
                }
            }
        }
    }

    /// Goes through the list of encountered trivial weak references and clears
    /// those with dead values. This is performed in a parallel job. In short, a
    /// weak reference is considered trivial if its value does not require special
    /// weakness clearing.
    pub unsafe fn ClearTrivialWeakReferences(this: *mut Self) {
        let cleared_weak_ref = Tagged_HeapObjectReference::new_Tagged_ClearedWeakValue(ClearedValue());
        Self::ClearWeakReferences_d5e8(
            this,
            &raw mut (*Self::local_weak_objects(this)).weak_references_trivial_local,
            cleared_weak_ref,
        );
    }

    /// Same, but for trusted space.
    pub unsafe fn ClearTrustedWeakReferences(this: *mut Self) {
        let cleared_weak_ref = Tagged_HeapObjectReference::new_Tagged_ClearedWeakValue(ClearedTrustedValue());
        Self::ClearWeakReferences_edbf(
            this,
            &raw mut (*Self::local_weak_objects(this)).weak_references_trusted_local,
            cleared_weak_ref,
        );
    }

    /// Goes through the list of encountered non-trivial weak references with
    /// dead values. If the value is a dead map and the parent map transitions to
    /// the dead map via weak cell, then this function also clears the map
    /// transition.
    pub unsafe fn ClearNonTrivialWeakReferences(this: *mut Self) {
        let mut slot = HeapObjectAndSlotPOD::<CompressedHeapObjectSlot>::detail_new_fd84e();
        let cleared_weak_ref = Tagged_HeapObjectReference::new_Tagged_ClearedWeakValue(ClearedValue());
        while Worklist_HeapObjectAndSlot_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).weak_references_non_trivial_local,
            &raw mut slot,
        ) {
            let mut value = Tagged_HeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::new_T::<CompressedHeapObjectSlot>(slot.slot.base);
            if location
                .op_deref()
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut value)
            {
                // Values in RO space have already been filtered, but a non-RO value may
                // have been overwritten by a RO value since marking.
                if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                    (*this).heap_,
                    (*this).non_atomic_marking_state_,
                    value,
                ) {
                    // The value of the weak reference is alive.
                    Self::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(
                        slot.heap_object,
                        CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(location.base),
                        value,
                    );
                } else if !Self::SpecialClearMapSlot(
                    this,
                    slot.heap_object,
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    slot.slot,
                ) {
                    slot.slot.store(cleared_weak_ref);
                }
            }
        }
    }

    /// Goes through the list of encountered JSWeakRefs and WeakCells and clears
    /// those with dead values.
    pub unsafe fn ProcessJSWeakRefs(this: *mut Self, delegate: *mut JobDelegate) {
        let mut weak_ref = internal_Tagged_c3d49::<JSWeakRef, Tagged_HeapObject>::new();
        let isolate = Heap::isolate((*this).heap_);
        while Worklist_Tagged_JSWeakRef_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).js_weak_refs_local,
            &raw mut weak_ref,
        ) {
            let target = internal_Cast_T_SourceLocation_520_97cd9::<Union_Symbol_JSReceiver_Undefined>(
                JSWeakRef::target(weak_ref.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                target,
            ) {
                JSWeakRef::set_target(weak_ref.op_arrow(), internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_75701::<Undefined>(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()), SKIP_WRITE_BARRIER);
            } else {
                // The value of the JSWeakRef is alive.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_ref.op_arrow()).target_ as *const TaggedImpl<0, u32>,
                );
                Self::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(weak_ref.base, slot, target);
            }
        }
        let mut weak_cell = internal_Tagged_c3d49::<WeakCell, Tagged_HeapObject>::new();
        while Worklist_Tagged_WeakCell_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).weak_cells_local,
            &raw mut weak_cell,
        ) {
            let gc_notify_updated_slot = MarkCompactCollector_ProcessJSWeakRefs_Lambda { _empty: 0 };
            let target = internal_Cast_T_SourceLocation_520_97cd9::<Union_Symbol_JSReceiver_Undefined>(
                WeakCell::target(weak_cell.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                target,
            ) {
                // The value of the WeakCell is dead.
                let finalization_registry =
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
                        WeakCell::finalization_registry(weak_cell.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.op_arrow()) {
                    {
                        rt::temp!(t_1, __Cr_function_fn_667c0);
                        Heap::EnqueueDirtyJSFinalizationRegistry(
                            (*this).heap_,
                            finalization_registry,
                            {
                                __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_7837c(
                                    t_1.p(),
                                    gc_notify_updated_slot,
                                );
                                t_1.live()
                            },
                            SKIP_WRITE_BARRIER_FOR_GC,
                        );
                    }
                }
                // We're modifying the pointers in WeakCell and JSFinalizationRegistry
                // during GC; thus we need to record the slots it writes. The normal write
                // barrier is not enough, since it's disabled before GC.
                WeakCell::internal_Nullify_Lambda_Isolate_ptr_Lambda_306_ee3e3(
                    weak_cell.op_arrow(),
                    isolate,
                    gc_notify_updated_slot,
                );
            } else {
                // The value of the WeakCell is alive.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl<0, u32>,
                );
                Self::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(
                    weak_cell.base,
                    slot,
                    Cast_HeapObject_Object_Tagged(slot.op_deref(), SourceLocation::CurrentIfDebug()),
                );
            }
            let unregister_token = WeakCell::unregister_token(weak_cell.op_arrow()).base;
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                unregister_token,
            ) {
                // The unregister token is dead. Remove any corresponding entries in the
                // key map. Multiple WeakCell with the same token will have all their
                // unregister_token field set to undefined when processing the first
                // WeakCell. Like above, we're modifying pointers during GC, so record the
                // slots.
                let finalization_registry =
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
                        WeakCell::finalization_registry(weak_cell.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                JSFinalizationRegistry::internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_17b02(finalization_registry.op_arrow(), unregister_token, isolate, JSFinalizationRegistry::kKeepMatchedCellsInRegistry, gc_notify_updated_slot, SKIP_WRITE_BARRIER_FOR_GC);
            } else {
                // The unregister_token is alive.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl<0, u32>,
                );
                Self::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(
                    weak_cell.base,
                    slot,
                    Cast_HeapObject_Object_Tagged(slot.op_deref(), SourceLocation::CurrentIfDebug()),
                );
            }
        }
        Heap::PostFinalizationRegistryCleanupTaskIfNeeded((*this).heap_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_ProcessJSWeakRefs_Lambda {
    pub _empty: u8,
}

impl MarkCompactCollector_ProcessJSWeakRefs_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        // Callers of `gc_notify_updated_slot` skip write barriers so this method
        // needs to cover old-to-new as well.
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_1_Tagged_HeapObject(object, slot, target);
    }
}

impl MarkCompactCollector {
    pub unsafe fn ShouldRecordRelocSlot(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) -> bool {
        let source_chunk = MemoryChunk::FromHeapObject::<InstructionStream>(host);
        let target_chunk = MemoryChunk::FromHeapObject_HeapObject(target);
        MemoryChunk::IsEvacuationCandidate(target_chunk) && !(*source_chunk).ShouldSkipEvacuationSlotRecording()
    }

    pub unsafe fn ProcessRelocInfo(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) -> MarkCompactCollector_RecordRelocSlotInfo {
        let mut result = rt::room!(MarkCompactCollector_RecordRelocSlotInfo);
        let rmode = RelocInfo::rmode(rinfo);
        let addr: usize;
        let slot_type: SlotType;
        if RelocInfo::IsInConstantPool(rinfo) {
            addr = RelocInfo::constant_pool_entry_address(rinfo);
            if RelocInfo::IsCodeTargetMode(rmode) {
                slot_type = slot_type::kConstPoolCodeEntry;
            } else if RelocInfo::IsCompressedEmbeddedObject(rmode) {
                slot_type = slot_type::kConstPoolEmbeddedObjectCompressed;
            } else {
                slot_type = slot_type::kConstPoolEmbeddedObjectFull;
            }
        } else {
            addr = RelocInfo::pc(rinfo);
            if RelocInfo::IsCodeTargetMode(rmode) {
                slot_type = slot_type::kCodeEntry;
            } else if RelocInfo::IsFullEmbeddedObject(rmode) {
                slot_type = slot_type::kEmbeddedObjectFull;
            } else {
                slot_type = slot_type::kEmbeddedObjectCompressed;
            }
        }
        let source_chunk = MemoryChunk::FromHeapObject::<InstructionStream>(host);
        let source_page_metadata =
            SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
        let offset = MemoryChunk::Offset(source_chunk, addr);
        result.page_metadata = source_page_metadata;
        result.slot_type = slot_type;
        result.offset = offset as u32;
        result
    }

    pub unsafe fn RecordRelocSlot(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) {
        if !Self::ShouldRecordRelocSlot(host, rinfo, target) {
            return;
        }
        let info = Self::ProcessRelocInfo(host, rinfo, target);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        let mut opt_guard = optional_MutexGuard::__Cr_new_5e35f();
        let _opt_guard = rt::guard(&raw mut opt_guard);
        if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
            optional_MutexGuard::emplace_Mutex_ref_0(&raw mut opt_guard, MutablePage::mutex(info.page_metadata));
        }
        RememberedSet::<2>::InsertTyped::<2>(info.page_metadata, info.slot_type, info.offset);
    }
}

/// MakeSlotValue for slots that cannot be weak.
/// Only STRONG reference type is accepted. Attempts to use WEAK reference type
/// will fail to compile due to missing template instantiation.
pub unsafe fn MakeSlotValue(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

/// MakeSlotValue for slots that can be weak.
pub unsafe fn local_MakeSlotValue_Tagged_HeapObject_4092_66ed7(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_HeapObject(heap_object)
}

pub unsafe fn local_MakeSlotValue_Tagged_HeapObject_4092_b21d5(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(heap_object))
}

#[inline]
pub unsafe fn UpdateSlot_1_CompressedMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = local_MakeSlotValue_Tagged_HeapObject_4092_66ed7(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_CompressedObjectSlot(
    cage_base: PtrComprCageBase,
    slot: CompressedObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_FullMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = local_MakeSlotValue_Tagged_HeapObject_4092_66ed7(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_FullObjectSlot(
    cage_base: PtrComprCageBase,
    slot: FullObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_ProtectedMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: ProtectedMaybeObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = local_MakeSlotValue_Tagged_HeapObject_4092_66ed7(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store_Tagged_MaybeObject(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_InstructionStreamSlot(
    cage_base: PtrComprCageBase,
    slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.internal_Relaxed_Store_Tagged_Object_const_2755c(target);
}

#[inline]
pub unsafe fn UpdateSlot<T: Copy>(
    cage_base: PtrComprCageBase,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<T>>,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.internal_Relaxed_Store_Tagged_Object_const_7abbf(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_a0ce(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot<CompressedObjectSlot>,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.internal_Relaxed_Store_Tagged_Object_const_14fc8(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_f33f(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot_ProtectedPointerSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.internal_Relaxed_Store_Tagged_Object_const_1700b(target);
}

#[inline]
pub unsafe fn UpdateSlot_0_CompressedMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = local_MakeSlotValue_Tagged_HeapObject_4092_b21d5(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_0_FullMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = local_MakeSlotValue_Tagged_HeapObject_4092_b21d5(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_0_ProtectedMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: ProtectedMaybeObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = local_MakeSlotValue_Tagged_HeapObject_4092_b21d5(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store_Tagged_MaybeObject(target);
}

#[inline]
pub unsafe fn UpdateSlot_CompressedMaybeObjectSlot(cage_base: PtrComprCageBase, slot: CompressedMaybeObjectSlot) {
    let obj = slot.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_0_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_1_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateSlot_FullMaybeObjectSlot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_0_FullMaybeObjectSlot(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_1_FullMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateSlot_ProtectedMaybeObjectSlot(cage_base: PtrComprCageBase, slot: ProtectedMaybeObjectSlot) {
    let obj = slot.base.internal_Relaxed_Load_PtrComprCageBase_const_8c6eb(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_0_ProtectedMaybeObjectSlot(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_1_ProtectedMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateSlot_19d2(cage_base: PtrComprCageBase, slot: WriteProtectedSlot<CompressedObjectSlot>) {
    let obj = slot.internal_Relaxed_Load_PtrComprCageBase_const_15fa0(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfStrong::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(&raw mut heap_obj) {
        UpdateSlot_1_a0ce(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateOldToSharedSlot_CompressedMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj = slot.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_0_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    if obj.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_obj) {
        UpdateSlot_1_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    REMOVE_SLOT
}

#[inline]
pub unsafe fn UpdateOldToSharedSlot_ProtectedPointerSlot(
    cage_base: PtrComprCageBase,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
) -> SlotCallbackResult {
    let obj = slot.base.internal_Relaxed_Load_PtrComprCageBase_const_19f4e(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfStrong::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(&raw mut heap_obj) {
        UpdateSlot::<TrustedCage>(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    REMOVE_SLOT
}

#[inline]
pub unsafe fn UpdateStrongSlot_CompressedObjectSlot(cage_base: PtrComprCageBase, slot: CompressedObjectSlot) {
    let obj = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot_1_CompressedObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_FullMaybeObjectSlot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot_1_FullMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_FullObjectSlot(cage_base: PtrComprCageBase, slot: FullObjectSlot) {
    let obj = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot_1_FullObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_OffHeapObjectSlot(
    cage_base: PtrComprCageBase,
    slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
) {
    let obj = slot.base.internal_Relaxed_Load_PtrComprCageBase_const_90543(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot::<MainCage>(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_f20c(cage_base: PtrComprCageBase, slot: WriteProtectedSlot_ProtectedPointerSlot) {
    let obj = slot.internal_Relaxed_Load_PtrComprCageBase_const_821d5(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot_1_f33f(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongOldToSharedSlot(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot_1_FullMaybeObjectSlot(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    REMOVE_SLOT
}

#[inline]
pub unsafe fn UpdateStrongCodeSlot(
    isolate: IsolateForSandbox,
    cage_base: PtrComprCageBase,
    code_cage_base: PtrComprCageBase,
    slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
) {
    let obj = slot.base.internal_Relaxed_Load_PtrComprCageBase_const_33f78(code_cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
        &raw mut heap_obj,
    ) {
        UpdateSlot_1_InstructionStreamSlot(cage_base, slot, heap_obj);
        let code = TrustedCast_Tagged_HeapObject::<Code>(
            HeapObject::FromAddress(slot.base.base.address().wrapping_sub(Code::kInstructionStreamOffset as usize)),
            SourceLocation::CurrentIfDebug(),
        );
        let instruction_stream = Code::instruction_stream(code.op_arrow());
        Code::UpdateInstructionStart(code.op_arrow(), isolate, instruction_stream);
    }
}

/// Visitor for updating root pointers and to-space pointers.
/// It does not expect to encounter pointers to dead objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingVisitor {
    pub base_ObjectVisitorWithCageBases: ObjectVisitorWithCageBases,
    pub base_RootVisitor: RootVisitor,
    pub isolate_: IsolateForSandbox,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingVisitor_vtable {
    pub destroy: unsafe fn(*mut PointersUpdatingVisitor),
    pub delete: unsafe fn(*mut PointersUpdatingVisitor),
    pub VisitPointers: unsafe fn(*mut PointersUpdatingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut PointersUpdatingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut PointersUpdatingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut PointersUpdatingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut PointersUpdatingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut PointersUpdatingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut PointersUpdatingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut PointersUpdatingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut PointersUpdatingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut PointersUpdatingVisitor, usize),
    pub VisitRootPointer: unsafe fn(*mut PointersUpdatingVisitor, Root, *const i8, usize),
    pub VisitRootPointers: unsafe fn(*mut PointersUpdatingVisitor, Root, *const i8, usize, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut PointersUpdatingVisitor, Root, *const i8, usize, usize),
}

pub static PointersUpdatingVisitor_VTABLE: rt::Const<(
    rt::VTable<PointersUpdatingVisitor_vtable>,
    rt::VTable<RootVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PointersUpdatingVisitor_vtable {
            destroy: PointersUpdatingVisitor::dtor,
            delete: |p0| unsafe {
                PointersUpdatingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::VisitPointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                PointersUpdatingVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                ObjectVisitor::VisitMapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::VisitCompressedRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
        },
    },
    rt::VTable {
        offset_to_top: -24,
        type_info: std::ptr::null(),
        slots: RootVisitor_vtable {
            destroy: |p0| unsafe {
                PointersUpdatingVisitor::dtor((p0 as *mut u8).sub(24) as *mut PointersUpdatingVisitor)
            },
            delete: |p0| unsafe {
                PointersUpdatingVisitor::dtor((p0 as *mut u8).sub(24) as *mut PointersUpdatingVisitor);
                rt::operator_delete((p0 as *mut u8).sub(24) as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::VisitRootPointers(
                    (p0 as *mut u8).sub(24) as *mut PointersUpdatingVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                PointersUpdatingVisitor::VisitRootPointer(
                    (p0 as *mut u8).sub(24) as *mut PointersUpdatingVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                )
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                PointersUpdatingVisitor::VisitCompressedRootPointers(
                    (p0 as *mut u8).sub(24) as *mut PointersUpdatingVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0) },
        },
    },
));

impl PointersUpdatingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RootVisitor::dtor(&raw mut (*this).base_RootVisitor);
        ObjectVisitorWithCageBases::dtor(this as *mut ObjectVisitorWithCageBases);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self {
            base_ObjectVisitorWithCageBases: ObjectVisitorWithCageBases::new(heap),
            base_RootVisitor: RootVisitor::new(),
            isolate_: IsolateForSandbox::new_Isolate(Heap::isolate(heap)),
        };
        this.base_ObjectVisitorWithCageBases.base.vptr =
            &raw const PointersUpdatingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this.base_RootVisitor.vptr = &raw const PointersUpdatingVisitor_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::UpdateStrongSlotInternal(
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            p,
        );
    }

    #[inline]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::UpdateSlotInternal(ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases), p);
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::UpdateStrongSlotInternal(
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::UpdateSlotInternal(
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        UpdateStrongCodeSlot(
            (*this).isolate_,
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases),
            slot,
        );
    }

    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::UpdateRootSlotInternal_FullObjectSlot(
            this,
            ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
            p,
        );
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::UpdateRootSlotInternal_FullObjectSlot(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            Self::UpdateRootSlotInternal_OffHeapObjectSlot(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase_OffHeapObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut p.base.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        // This visitor nevers visits code objects.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        // This visitor nevers visits code objects.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn UpdateRootSlotInternal_FullObjectSlot(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        slot: FullObjectSlot,
    ) {
        UpdateStrongSlot_FullObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn UpdateRootSlotInternal_OffHeapObjectSlot(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        UpdateStrongSlot_OffHeapObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn UpdateStrongSlotInternal(cage_base: PtrComprCageBase, slot: CompressedObjectSlot) {
        UpdateStrongSlot_CompressedObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn UpdateSlotInternal(cage_base: PtrComprCageBase, slot: CompressedMaybeObjectSlot) {
        UpdateSlot_CompressedMaybeObjectSlot(cage_base, slot);
    }
}

pub unsafe fn UpdateReferenceInExternalStringTableEntry(
    heap: *mut Heap,
    p: FullObjectSlot,
) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
    let old_string = Cast_HeapObject_Object_Tagged(p.op_deref(), SourceLocation::CurrentIfDebug());
    let map_word = HeapObject::map_word_RelaxedLoadTag(old_string.op_arrow(), kRelaxedLoad);
    if map_word.IsForwardingAddress() {
        let new_string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
            map_word.ToForwardingAddress(old_string),
            SourceLocation::CurrentIfDebug(),
        );
        return new_string;
    }
    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(p.op_deref(), SourceLocation::CurrentIfDebug())
}

pub unsafe fn UpdateReferenceInExternalStringTableEntry_plain(
    p0: *mut Heap,
    p1: usize,
) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
    UpdateReferenceInExternalStringTableEntry(p0, rt::same_bytes(p1))
}

impl MarkCompactCollector {
    pub unsafe fn EvacuatePrologue(this: *mut Self) {
        // New space.
        let new_space = Heap::new_space((*this).heap_);
        if !new_space.is_null() {
            copy_if_PageIterator_39a8(
                ((**(new_space as *const *const NewSpace_vtable)).begin)(new_space),
                ((**(new_space as *const *const NewSpace_vtable)).end)(new_space),
                back_inserter::<__Cr_vector_NormalPage_ptr_f8e8a>(&raw mut (*this).new_space_evacuation_pages_),
                MarkCompactCollector_EvacuatePrologue_Lambda { _empty: 0 },
            );
            if !(*v8_flags.p()).minor_ms.to_bool() {
                SemiSpaceNewSpace::SwapSemiSpaces(SemiSpaceNewSpace::From(new_space));
            }
        }
        // Large new space.
        let new_lo_space = Heap::new_lo_space((*this).heap_);
        if !new_lo_space.is_null() {
            NewLargeObjectSpace::Flip(new_lo_space);
        }
        // Old space.
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_op_assign_T_3184f(
            &raw mut (*this).old_space_evacuation_pages_,
            &raw mut (*this).evacuation_candidates_,
        );
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_clear_b473f(&raw mut (*this).evacuation_candidates_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_EvacuatePrologue_Lambda {
    pub _empty: u8,
}

impl MarkCompactCollector_EvacuatePrologue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut NormalPage) -> bool {
        MutablePage::live_bytes(p as *const MutablePage) > 0
    }
}

impl MarkCompactCollector {
    pub unsafe fn EvacuateEpilogue(this: *mut Self) {
        vector_pair_usize_NormalPage_ptr::__Cr_clear_b473f(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_clear_b473f(
            &raw mut (*this).aborted_evacuation_candidates_due_to_flags_,
        );
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut NormalPage>>::container_internal_clear_af0d2(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
        );
        // New space.
        if !Heap::new_space((*this).heap_).is_null() {}
        for p in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(p as *const BasePage) {
                // Page evacuation was aborted. Promote the page in-place to old space and
                // sweep it.
                EvacuateNewToOldSpacePageVisitor::Move(p);
                // Move() sets will_be_promoted(), so we will enter the branch below to
                // clear the flag and add the page to the sweeper.
                PagedSpaceBase::DecreaseAllocatedBytes(
                    Heap::old_space((*this).heap_) as *mut PagedSpaceBase,
                    BasePage::allocated_bytes(p as *const BasePage),
                    p,
                );
                Heap::IncrementPromotedObjectsSize((*this).heap_, MutablePage::live_bytes(p as *const MutablePage));
                Heap::IncrementYoungSurvivorsCounter((*this).heap_, MutablePage::live_bytes(p as *const MutablePage));
            }
            if BasePage::will_be_promoted(p as *const BasePage) {
                BasePage::set_will_be_promoted(p as *mut BasePage, false);
                Sweeper::AddPage((*this).sweeper_, OLD_SPACE, p);
            } else if (*v8_flags.p()).minor_ms.to_bool() {
                // Sweep non-promoted pages to add them back to the free list.
                let space = Heap::paged_new_space((*this).heap_);
                if PagedNewSpace::ShouldReleaseEmptyPage(space) {
                    Self::ReleasePage(this, PagedNewSpace::paged_space(space) as *mut PagedSpaceBase, p);
                } else {
                    Sweeper::SweepEmptyNewSpacePage((*this).sweeper_, p);
                }
            }
        }
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_clear_b473f(&raw mut (*this).new_space_evacuation_pages_);
        for p in rt::values(
            vector_LargePage_ptr::begin(&raw mut (*this).promoted_large_pages_).__i_,
            vector_LargePage_ptr::end(&raw mut (*this).promoted_large_pages_).__i_,
        ) {
            BasePage::set_will_be_promoted(p as *mut BasePage, false);
            let object = LargePage::GetObject(p);
            if !FlagValues::sticky_mark_bits.to_bool() {
                MarkBit::Clear(&mut MarkBit::From(Heap::isolate((*this).heap_), object));
                MutablePage::SetLiveBytes(p as *mut MutablePage, 0);
            }
            MarkingProgressTracker::ResetIfEnabled(MutablePage::marking_progress_tracker(p as *mut MutablePage));
        }
        vector_LargePage_ptr::__Cr_clear_b473f(&raw mut (*this).promoted_large_pages_);
        // Release evacuation candidates that were successfully processed and re-add
        // aborted pages to the sweeper.
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).old_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).old_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                // Fix up page flags and re-add aborted pages back to the sweeper.
                NormalPage::ClearEvacuationCandidate(page);
                Sweeper::AddPage((*this).sweeper_, BasePage::owner_identity(page as *const BasePage), page);
            } else {
                // No need to fix up the flags as the page will be released here.
                MutablePage::SetLiveBytes(page as *mut MutablePage, 0);
                rt::check!(MutablePage::SweepingDone(page as *const MutablePage), V8_Fatal, c"page->SweepingDone()");
                Self::ReleasePage(this, MutablePage::owner(page as *const MutablePage) as *mut PagedSpaceBase, page);
            }
        }
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_clear_b473f(&raw mut (*this).old_space_evacuation_pages_);
        (*this).compacting_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evacuator {
    pub heap_: *mut Heap,
    /// Locally cached collector data.
    pub local_allocator_: EvacuationAllocator,
    pub record_visitor_: RecordMigratedSlotVisitor,
    /// Visitors for the corresponding spaces.
    pub new_space_visitor_: EvacuateNewSpaceVisitor,
    pub new_to_old_page_visitor_: EvacuateNewToOldSpacePageVisitor,
    pub old_space_visitor_: EvacuateOldSpaceVisitor,
    /// Book keeping info.
    pub duration_: f64,
    pub bytes_compacted_: isize,
}

impl Evacuator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        EvacuateOldSpaceVisitor::dtor(&raw mut (*this).old_space_visitor_);
        EvacuateNewToOldSpacePageVisitor::dtor(&raw mut (*this).new_to_old_page_visitor_);
        EvacuateNewSpaceVisitor::dtor(&raw mut (*this).new_space_visitor_);
        RecordMigratedSlotVisitor::dtor(&raw mut (*this).record_visitor_);
        EvacuationAllocator::dtor(&raw mut (*this).local_allocator_);
    }
}

pub type Evacuator_EvacuationMode = u32;
impl Evacuator {
    pub const kObjectsNewToOld: Evacuator_EvacuationMode = 0;
    pub const kPageNewToOld: Evacuator_EvacuationMode = 1;
    pub const kObjectsOldToOld: Evacuator_EvacuationMode = 2;

    #[inline]
    pub unsafe fn ComputeEvacuationMode(metadata: *const MutablePage) -> Evacuator_EvacuationMode {
        // Note: The order of checks is important in this function.
        if BasePage::will_be_promoted(metadata as *const BasePage) {
            return Self::kPageNewToOld;
        }
        if BasePage::owner_identity(metadata as *const BasePage) == NEW_SPACE {
            return Self::kObjectsNewToOld;
        }
        Self::kObjectsOldToOld
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        EvacuationAllocator::ctor(
            &raw mut (*this).local_allocator_,
            (*this).heap_,
            compaction_space_kind::kCompactionSpaceForMarkCompact,
        );
        (*this).record_visitor_ = RecordMigratedSlotVisitor::new((*this).heap_);
        EvacuateNewSpaceVisitor::ctor(
            &raw mut (*this).new_space_visitor_,
            (*this).heap_,
            &raw mut (*this).local_allocator_,
            &raw mut (*this).record_visitor_,
        );
        (*this).new_to_old_page_visitor_ =
            EvacuateNewToOldSpacePageVisitor::new((*this).heap_, &raw mut (*this).record_visitor_);
        (*this).old_space_visitor_ = EvacuateOldSpaceVisitor::new(
            (*this).heap_,
            &raw mut (*this).local_allocator_,
            &raw mut (*this).record_visitor_,
        );
        (*this).duration_ = 0.0;
        (*this).bytes_compacted_ = 0;
    }

    #[inline]
    pub unsafe fn AddObserver(this: *mut Self, observer: *mut MigrationObserver) {
        EvacuateVisitorBase::AddObserver(&raw mut (*this).new_space_visitor_.base, observer);
        EvacuateVisitorBase::AddObserver(&raw mut (*this).old_space_visitor_.base, observer);
    }

    #[inline]
    pub unsafe fn ReportCompactionProgress(this: *mut Self, duration: f64, bytes_compacted: isize) {
        (*this).duration_ += duration;
        (*this).bytes_compacted_ = (*this).bytes_compacted_.wrapping_add(bytes_compacted);
    }

    pub unsafe fn EvacuatePage(this: *mut Self, page: *mut MutablePage) {
        let saved_live_bytes = MutablePage::live_bytes(page) as isize;
        let mut evacuation_time: f64 = 0.0;
        let success: bool = {
            let _timed_scope = rt::scoped(TimedScope::new(&raw mut evacuation_time));
            Self::RawEvacuatePage(this, page)
        };
        Self::ReportCompactionProgress(this, evacuation_time, saved_live_bytes);
        if (*v8_flags.p()).trace_evacuation.to_bool() {
            let chunk = BasePage::Chunk(page as *mut BasePage);
            PrintIsolate(Heap::isolate((*this).heap_) as *mut rt::c_void, c"evacuation[%p]: page=%p new_space=%d page_evacuation=%d executable=%d can_promote=%d live_bytes=%ld time=%f success=%d\n".as_ptr(), rt::va!(this as *mut rt::c_void, page as *mut rt::c_void, MemoryChunk::InNewSpace(chunk) as i32, BasePage::will_be_promoted(page as *const BasePage) as i32, BasePage::is_executable(page as *const BasePage) as i32, if !Heap::new_space((*this).heap_).is_null() && MemoryChunk::InNewSpace(chunk) {
                let this_1 = Heap::new_space((*this).heap_) as *const NewSpace;
                ((**(this_1 as *const *const NewSpace_vtable)).IsPromotionCandidate)(this_1, page)
            } else { false } as i32, saved_live_bytes, evacuation_time, success as i32));
        }
    }

    /// Merge back locally cached info sequentially. Note that this method needs
    /// to be called from the main thread.
    pub unsafe fn Finalize(this: *mut Self) {
        EvacuationAllocator::Finalize(&raw mut (*this).local_allocator_);
        GCTracer::AddCompactionEvent(Heap::tracer((*this).heap_), (*this).duration_, (*this).bytes_compacted_ as usize);
        Heap::IncrementPromotedObjectsSize(
            (*this).heap_,
            EvacuateNewSpaceVisitor::promoted_size(&raw mut (*this).new_space_visitor_)
                .wrapping_add(EvacuateNewToOldSpacePageVisitor::moved_bytes(&raw mut (*this).new_to_old_page_visitor_))
                as usize,
        );
        Heap::IncrementYoungSurvivorsCounter(
            (*this).heap_,
            EvacuateNewSpaceVisitor::promoted_size(&raw mut (*this).new_space_visitor_)
                .wrapping_add(EvacuateNewToOldSpacePageVisitor::moved_bytes(&raw mut (*this).new_to_old_page_visitor_))
                as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectVisitor {
    pub _empty: u8,
}

impl LiveObjectVisitor {
    /// Visits marked objects using `bool Visitor::Visit(HeapObject object, size_t
    /// size)` as long as the return value is true.
    ///
    /// Returns whether all objects were successfully visited. Upon returning
    /// false, also sets `failed_object` to the object for which the visitor
    /// returned false.
    pub unsafe fn VisitMarkedObjects_EvacuateNewSpaceVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateNewSpaceVisitor,
        failed_object: *mut Tagged_HeapObject,
    ) -> bool {
        let mut range_1 = LiveObjectRange::<0>::new(page);
        let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_1);
        let end_1 = LiveObjectRange::<0>::end(&raw mut range_1);
        while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
            let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            if !EvacuateNewSpaceVisitor::Visit(visitor, *object, *size) {
                *failed_object = *object;
                return false;
            }
            LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn VisitMarkedObjects_EvacuateOldSpaceVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateOldSpaceVisitor,
        failed_object: *mut Tagged_HeapObject,
    ) -> bool {
        let mut range_1 = LiveObjectRange::<0>::new(page);
        let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_1);
        let end_1 = LiveObjectRange::<0>::end(&raw mut range_1);
        while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
            let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            if !EvacuateOldSpaceVisitor::Visit(visitor, *object, *size) {
                *failed_object = *object;
                return false;
            }
            LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
        }
        true
    }

    /// Visits marked objects using `bool Visitor::Visit(HeapObject object, size_t
    /// size)` as long as the return value is true. Assumes that the return value
    /// is always true (success).
    pub unsafe fn VisitMarkedObjectsNoFail_EvacuateNewToOldSpacePageVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateNewToOldSpacePageVisitor,
    ) {
        let mut range_1 = LiveObjectRange::<0>::new(page);
        let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_1);
        let end_1 = LiveObjectRange::<0>::end(&raw mut range_1);
        while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
            let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            EvacuateNewToOldSpacePageVisitor::Visit(visitor, *object, *size);
            LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
        }
    }

    pub unsafe fn VisitMarkedObjectsNoFail_EvacuateRecordOnlyVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateRecordOnlyVisitor,
    ) {
        let mut range_1 = LiveObjectRange::<0>::new(page);
        let mut begin_1 = LiveObjectRange::<0>::internal_begin_129a0(&raw mut range_1);
        let end_1 = LiveObjectRange::<0>::end(&raw mut range_1);
        while LiveObjectRange_iterator::<0>::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_iterator::<0>::op_deref(&raw mut begin_1);
            let object = __Cr_get_T_610_8d36b::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            let size = __Cr_get_T_610_04e97::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(&raw mut parts);
            EvacuateRecordOnlyVisitor::Visit(visitor, *object, *size);
            LiveObjectRange_iterator::<0>::internal_op_inc_a3102(&raw mut begin_1);
        }
    }
}

impl Evacuator {
    /// |saved_live_bytes| returns the live bytes of the page that was processed.
    pub unsafe fn RawEvacuatePage(this: *mut Self, page: *mut MutablePage) -> bool {
        let evacuation_mode = Self::ComputeEvacuationMode(page);
        match evacuation_mode {
            Self::kObjectsNewToOld => {
                let mut failed_object = Tagged_HeapObject::new();
                if LiveObjectVisitor::VisitMarkedObjects_EvacuateNewSpaceVisitor(
                    SbxCast_NormalPage_MutablePage(page, SourceLocation::CurrentIfDebug()),
                    &raw mut (*this).new_space_visitor_,
                    &raw mut failed_object,
                ) {
                    MutablePage::ClearLiveness_1(page);
                } else {
                    // Aborted compaction page. Actual processing happens on the main
                    // thread for simplicity reasons.
                    MarkCompactCollector::ReportAbortedEvacuationCandidateDueToOOM(
                        Heap::mark_compact_collector((*this).heap_),
                        failed_object.address(),
                        SbxCast_NormalPage_MutablePage(page, SourceLocation::CurrentIfDebug()),
                    );
                    return false;
                }
            }
            Self::kPageNewToOld => {
                if BasePage::is_large(page as *const BasePage) {
                    let object =
                        LargePage::GetObject(SbxCast_LargePage_MutablePage(page, SourceLocation::CurrentIfDebug()));
                    EvacuateNewToOldSpacePageVisitor::Visit(
                        &raw mut (*this).new_to_old_page_visitor_,
                        object,
                        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
                            HeapObject::Size(object.op_arrow()) as u32
                        ),
                    );
                } else {
                    LiveObjectVisitor::VisitMarkedObjectsNoFail_EvacuateNewToOldSpacePageVisitor(
                        SbxCast_NormalPage_MutablePage(page, SourceLocation::CurrentIfDebug()),
                        &raw mut (*this).new_to_old_page_visitor_,
                    );
                }
                EvacuateNewToOldSpacePageVisitor::account_moved_bytes(
                    &raw mut (*this).new_to_old_page_visitor_,
                    MutablePage::live_bytes(page) as isize,
                );
            }
            Self::kObjectsOldToOld => {
                let mut failed_object = Tagged_HeapObject::new();
                if LiveObjectVisitor::VisitMarkedObjects_EvacuateOldSpaceVisitor(
                    SbxCast_NormalPage_MutablePage(page, SourceLocation::CurrentIfDebug()),
                    &raw mut (*this).old_space_visitor_,
                    &raw mut failed_object,
                ) {
                    MutablePage::ClearLiveness_1(page);
                } else {
                    // Aborted compaction page. Actual processing happens on the main
                    // thread for simplicity reasons.
                    MarkCompactCollector::ReportAbortedEvacuationCandidateDueToOOM(
                        Heap::mark_compact_collector((*this).heap_),
                        failed_object.address(),
                        page as *mut NormalPage,
                    );
                    return false;
                }
            }
            _ => {}
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageEvacuationJob {
    pub base: JobTask,
    pub collector_: *mut MarkCompactCollector,
    pub evacuators_: *mut vector_unique_ptr_Evacuator,
    pub evacuation_items_: vector_b750,
    pub remaining_evacuation_items_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub generator_: IndexGenerator,
    pub tracer_: *mut GCTracer,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageEvacuationJob_vtable {
    pub destroy: unsafe fn(*mut PageEvacuationJob),
    pub delete: unsafe fn(*mut PageEvacuationJob),
    pub Run: unsafe fn(*mut PageEvacuationJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const PageEvacuationJob, usize) -> usize,
}

pub static PageEvacuationJob_VTABLE: rt::Const<(rt::VTable<PageEvacuationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageEvacuationJob_vtable {
            destroy: PageEvacuationJob::dtor,
            delete: |p0| unsafe {
                PageEvacuationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: PageEvacuationJob::Run,
            GetMaxConcurrency: PageEvacuationJob::GetMaxConcurrency,
        },
    },));

impl PageEvacuationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PageEvacuationJob_VTABLE.0.0.slots as *const rt::Table;
        IndexGenerator::dtor(&raw mut (*this).generator_);
        vector_b750::__Cr_dtor_6810b(&raw mut (*this).evacuation_items_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        collector: *mut MarkCompactCollector,
        evacuators: *mut vector_unique_ptr_Evacuator,
        evacuation_items: *mut vector_b750,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const PageEvacuationJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector_ = collector;
        (*this).evacuators_ = evacuators;
        (*this).evacuation_items_ = vector_b750::__Cr_new_T_8c437(evacuation_items);
        (*this).remaining_evacuation_items_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(vector_b750::size(
                &raw const (*this).evacuation_items_,
            ));
        IndexGenerator::ctor(&raw mut (*this).generator_, vector_b750::size(&raw const (*this).evacuation_items_));
        (*this).tracer_ = Heap::tracer(Isolate::heap(isolate));
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch((*this).tracer_) as usize;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap((*this).collector_))));
        let evacuator = (*vector_unique_ptr_Evacuator::op_index(
            (*this).evacuators_,
            ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as usize,
        ))
        .get();
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope37 = rt::scoped(GCTracer_Scope::new(
                (*this).tracer_,
                GCTracer_Scope::MC_EVACUATE_COPY_PARALLEL,
                thread_kind::kMain,
            ));
            Self::ProcessItems(this, delegate, evacuator);
        } else {
            let _gc_tracer_scope38 = rt::scoped(GCTracer_Scope::new(
                (*this).tracer_,
                GCTracer_Scope::MC_BACKGROUND_EVACUATE_COPY,
                thread_kind::kBackground,
            ));
            Self::ProcessItems(this, delegate, evacuator);
        }
    }

    #[inline]
    pub unsafe fn ProcessItems(this: *mut Self, delegate: *mut JobDelegate, evacuator: *mut Evacuator) {
        while __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_evacuation_items_.base.base,
            memory_order_relaxed,
        ) > 0
        {
            let mut index = IndexGenerator::GetNext(&raw mut (*this).generator_);
            if !index.__Cr_to_bool_const_b2e93() {
                return;
            }
            let mut i = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut index);
            while i < vector_b750::size(&raw const (*this).evacuation_items_) {
                let work_item = vector_b750::op_index(&raw mut (*this).evacuation_items_, i);
                if !ParallelWorkItem::TryAcquire(&raw mut (*work_item).first) {
                    break;
                }
                Evacuator::EvacuatePage(evacuator, (*work_item).second);
                if __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).remaining_evacuation_items_.base,
                    1,
                    memory_order_relaxed,
                ) <= 1
                {
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let kItemsPerWorker: usize = 4;
        // Ceiling division to ensure enough workers for all
        // |remaining_evacuation_items_|
        let mut wanted_num_workers = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_evacuation_items_.base.base,
            memory_order_relaxed,
        )
        .wrapping_add(kItemsPerWorker)
        .wrapping_sub(1)
            / kItemsPerWorker;
        wanted_num_workers = wanted_num_workers.min(vector_unique_ptr_Evacuator::size((*this).evacuators_));
        if !MarkCompactCollector::UseBackgroundThreadsInCycle((*this).collector_) {
            return wanted_num_workers.min(1);
        }
        wanted_num_workers
    }
}

pub unsafe fn CreateAndExecuteEvacuationTasks(
    mut heap: *mut Heap,
    collector: *mut MarkCompactCollector,
    evacuation_items: *mut vector_b750,
) -> usize {
    let mut profiling_observer = __Cr_optional_695cf::<
        ProfilingMigrationObserver,
        __optional_move_base_ProfilingMigrationObserver_0,
    >::__Cr_new_5e35f();
    let _profiling_observer = rt::guard(&raw mut profiling_observer);
    if Isolate::log_object_relocation(Heap::isolate(heap)) {
        __Cr_optional_695cf::<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0>::emplace_Heap_ptr_ref_0(&raw mut profiling_observer, &raw mut heap);
    }
    let mut evacuators = vector_unique_ptr_Evacuator::new();
    let _evacuators = rt::guard(&raw mut evacuators);
    let wanted_num_tasks = NumberOfParallelCompactionTasks(heap);
    for _ in 0..wanted_num_tasks {
        let mut evacuator = make_unique_Evacuator_0(heap);
        let _evacuator = rt::guard(&raw mut evacuator);
        if __Cr_optional_695cf::<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0>::__Cr_to_bool_const_a5a8d(&raw const profiling_observer) {
            Evacuator::AddObserver(evacuator.op_arrow(), __Cr_optional_695cf::<ProfilingMigrationObserver, __optional_move_base_ProfilingMigrationObserver_0>::__Cr_value_cdb01(&raw mut profiling_observer) as *mut MigrationObserver);
        }
        vector_unique_ptr_Evacuator::__Cr_push_back_T_73067(&raw mut evacuators, &raw mut evacuator);
    }
    let mut page_evacuation_job =
        make_unique_10e4(Heap::isolate(heap), collector, &raw mut evacuators, evacuation_items);
    let _page_evacuation_job = rt::guard(&raw mut page_evacuation_job);
    {
        rt::temp!(t_2, unique_ptr_JobHandle);
        *t_2.p() = Platform::CreateJob(
            V8::GetCurrentPlatform(),
            task_priority::kUserBlocking,
            __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<PageEvacuationJob>(&raw mut page_evacuation_job),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1184b.p() }),
        );
        let this_1 = (*t_2.live()).op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
    }
    for evacuator in rt::each(
        vector_unique_ptr_Evacuator::begin(&raw mut evacuators).__i_,
        vector_unique_ptr_Evacuator::end(&raw mut evacuators).__i_,
    ) {
        Evacuator::Finalize((*evacuator).op_arrow());
    }
    wanted_num_tasks as usize
}

pub type MemoryReductionMode = i32;
pub mod memory_reduction_mode {
    pub const kNone: i32 = 0;
    pub const kShouldReduceMemory: i32 = 1;
}

/// NewSpacePages with more live bytes than this threshold qualify for fast
/// evacuation.
pub unsafe fn NewSpacePageEvacuationThreshold() -> isize {
    (((*v8_flags.p()).page_promotion_threshold.to_i32() as usize)
        .wrapping_mul(MemoryChunkLayout::AllocatableMemoryInDataPage())
        / 100) as isize
}

pub unsafe fn ShouldMovePage(
    p: *mut NormalPage,
    live_bytes: isize,
    memory_reduction_mode: MemoryReductionMode,
) -> bool {
    let heap = BasePage::heap(p as *const BasePage);
    let should_move_page = ((*v8_flags.p()).page_promotion.to_bool()
        && memory_reduction_mode == memory_reduction_mode::kNone
        && live_bytes > NewSpacePageEvacuationThreshold()
        && Heap::CanExpandOldGeneration(heap, live_bytes as usize))
        || BasePage::is_quarantined(p as *const BasePage);
    if (*v8_flags.p()).trace_page_promotions.to_bool() {
        PrintIsolate(Heap::isolate(heap) as *mut rt::c_void, c"[Page Promotion] %p: collector=mc, move: %d, live bytes = %zu, promotion threshold = %zu, allocated labs size = %zu, quarantined=%d\n".as_ptr(), rt::va!(p, should_move_page as i32, live_bytes, NewSpacePageEvacuationThreshold(), MutablePage::AllocatedLabSize(p as *const MutablePage), BasePage::is_quarantined(p as *const BasePage) as i32));
    }
    should_move_page
}

pub unsafe fn TraceEvacuation(
    isolate: *mut Isolate,
    pages_count: usize,
    wanted_num_tasks: usize,
    live_bytes: usize,
    aborted_pages: usize,
) {
    PrintIsolate(isolate as *mut rt::c_void, c"%8.0f ms: evacuation-summary: parallel=%s pages=%zu wanted_tasks=%zu cores=%d live_bytes=%ld compaction_speed=%.f aborted=%zu\n".as_ptr(), rt::va!(Isolate::time_millis_since_init(isolate), if (*v8_flags.p()).parallel_compaction.to_bool() { c"yes".as_ptr() } else { c"no".as_ptr() }, pages_count, wanted_num_tasks, ({
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1)
    }).wrapping_add(1), live_bytes, __Cr_optional_15d95::<f64>::value_or_i32(&mut GCTracer::CompactionSpeedInBytesPerMillisecond(Heap::tracer(Isolate::heap(isolate))), &mut 0), aborted_pages));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecisePagePinningVisitor {
    pub base: RootVisitor,
    pub collector_: *mut MarkCompactCollector,
    pub should_pin_in_shared_space_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecisePagePinningVisitor_vtable {
    pub destroy: unsafe fn(*mut PrecisePagePinningVisitor),
    pub delete: unsafe fn(*mut PrecisePagePinningVisitor),
    pub VisitRootPointers: unsafe fn(*mut PrecisePagePinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut PrecisePagePinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut PrecisePagePinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut PrecisePagePinningVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut PrecisePagePinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const PrecisePagePinningVisitor) -> GarbageCollector,
}

pub static PrecisePagePinningVisitor_VTABLE: rt::Const<(rt::VTable<PrecisePagePinningVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrecisePagePinningVisitor_vtable {
            destroy: PrecisePagePinningVisitor::dtor,
            delete: |p0| unsafe {
                PrecisePagePinningVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                PrecisePagePinningVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                PrecisePagePinningVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl PrecisePagePinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            collector_: collector,
            should_pin_in_shared_space_: Isolate::is_shared_space_isolate(Heap::isolate(MarkCompactCollector::heap(
                collector,
            ))),
        };
        this.base.vptr = &raw const PrecisePagePinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::HandlePointer(this, p);
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::HandlePointer(this, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.op_deref();
        if !object.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            return;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(Cast_HeapObject_Object_Tagged(
            object,
            SourceLocation::CurrentIfDebug(),
        ));
        // Large objects and read only objects are not evacuated and thus don't
        // need to be pinned.
        if MemoryChunk::InReadOnlySpace(chunk) {
            return;
        }
        let page = SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(chunk), SourceLocation::CurrentIfDebug());
        if BasePage::is_large(page as *const BasePage) {
            // Large objects and read only objects are not evacuated and thus don't
            // need to be pinned.
            return;
        }
        if !(*this).should_pin_in_shared_space_ && BasePage::is_writable_shared(page as *const BasePage) {
            return;
        }
        if BasePage::owner_identity(page as *const BasePage) == NEW_SPACE {
            // Young gen pages are not considered evacuation candidates. Pinning is
            // done by marking them as quarantined and promoting the page as is.
            if BasePage::is_quarantined(page as *const BasePage) {
                return;
            }
            BasePage::set_is_quarantined(page as *mut BasePage, true);
            return;
        }
        if !BasePage::is_evacuation_candidate(page as *const BasePage) {
            return;
        }
        MarkCompactCollector::ReportAbortedEvacuationCandidateDueToFlags(
            (*this).collector_,
            SbxCast_NormalPage_MutablePage(page, SourceLocation::CurrentIfDebug()),
        );
    }
}

impl MarkCompactCollector {
    pub unsafe fn PinPreciseRootsIfNeeded(this: *mut Self) {
        if !Heap::ShouldUsePrecisePinningForMajorGC((*this).heap_) {
            return;
        }
        let _gc_tracer_scope39 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_EVACUATE_PIN_PAGES,
            thread_kind::kMain,
        ));
        let isolate = Heap::isolate((*this).heap_);
        let mut root_visitor = PrecisePagePinningVisitor::new(this);
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        Heap::IterateRootsForPrecisePinning((*this).heap_, &raw mut root_visitor as *mut RootVisitor);
        if Isolate::is_shared_space_isolate(isolate) {
            let mut client_root_visitor = ClientRootVisitor::new(&raw mut root_visitor as *mut RootVisitor);
            GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_8298c(
                Isolate::global_safepoint(isolate),
                MarkCompactCollector_PinPreciseRootsIfNeeded_Lambda {
                    client_root_visitor: &raw mut client_root_visitor,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_PinPreciseRootsIfNeeded_Lambda {
    pub client_root_visitor: *mut ClientRootVisitor,
}

impl MarkCompactCollector_PinPreciseRootsIfNeeded_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        Heap::IterateRootsForPrecisePinning(Isolate::heap(client), (*this).client_root_visitor as *mut RootVisitor);
    }
}

impl MarkCompactCollector {
    pub unsafe fn EvacuatePagesInParallel(this: *mut Self) {
        let mut evacuation_items = vector_b750::new();
        let _evacuation_items = rt::guard(&raw mut evacuation_items);
        let mut live_bytes: isize = 0;
        Self::PinPreciseRootsIfNeeded(this);
        let force_page_promotion = Heap::IsGCWithStack((*this).heap_) && !(*v8_flags.p()).compact_with_stack.to_bool();
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
        ) {
            let live_bytes_on_page = MutablePage::live_bytes(page as *const MutablePage) as isize;
            let memory_reduction_mode: MemoryReductionMode = if Heap::ShouldReduceMemory((*this).heap_) {
                memory_reduction_mode::kShouldReduceMemory
            } else {
                memory_reduction_mode::kNone
            };
            if ShouldMovePage(page, live_bytes_on_page, memory_reduction_mode) || force_page_promotion {
                EvacuateNewToOldSpacePageVisitor::Move(page);
                // The move added page->allocated_bytes to the old space, but we are
                // going to sweep the page and add page->live_byte_count.
                PagedSpaceBase::DecreaseAllocatedBytes(
                    Heap::old_space((*this).heap_) as *mut PagedSpaceBase,
                    BasePage::allocated_bytes(page as *const BasePage),
                    page,
                );
            }
        }
        let mut begin_2 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut NormalPage>>::begin::<
            *mut NormalPage,
        >(&raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base);
        let end_2 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut NormalPage>>::end::<*mut NormalPage>(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
        );
        while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
            FlatHashSetPolicy<*mut NormalPage>,
            *mut NormalPage,
        >(&raw const begin_2, &raw const end_2)
        {
            let page = *raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator::container_internal_op_deref_const_e3293(
                &raw const begin_2,
            );
            Self::ReportAbortedEvacuationCandidateDueToFlags(this, page);
            raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator::op_inc(&raw mut begin_2);
        }
        if Heap::IsGCWithStack((*this).heap_) && !(*v8_flags.p()).compact_with_stack.to_bool() {
            for page in rt::values(
                __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).old_space_evacuation_pages_).__i_,
                __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).old_space_evacuation_pages_).__i_,
            ) {
                Self::ReportAbortedEvacuationCandidateDueToFlags(this, page);
            }
        }
        if (*v8_flags.p()).stress_compaction.to_bool() || (*v8_flags.p()).stress_compaction_random.to_bool() {
            // Stress aborting of evacuation by aborting ~5% of evacuation candidates
            // when stress testing.
            let maybe_abort_page = MarkCompactCollector_EvacuatePagesInParallel_Lambda { this_: this };
            for page in rt::values(
                __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).old_space_evacuation_pages_).__i_,
                __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).old_space_evacuation_pages_).__i_,
            ) {
                MarkCompactCollector_EvacuatePagesInParallel_Lambda::call(&raw const maybe_abort_page, page);
            }
            if (*v8_flags.p()).page_promotion_on_evacuation_failure.to_bool() {
                for page in rt::values(
                    __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
                    __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
                ) {
                    if !BasePage::will_be_promoted(page as *const BasePage) {
                        MarkCompactCollector_EvacuatePagesInParallel_Lambda::call(&raw const maybe_abort_page, page);
                    }
                }
            }
        }
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                continue;
            }
            live_bytes = live_bytes.wrapping_add(MutablePage::live_bytes(page as *const MutablePage) as isize);
            vector_b750::emplace_back_ParallelWorkItem_ref::<NormalPage>(
                &raw mut evacuation_items,
                ParallelWorkItem::new(),
                page,
            );
        }
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).old_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).old_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                continue;
            }
            live_bytes = live_bytes.wrapping_add(MutablePage::live_bytes(page as *const MutablePage) as isize);
            vector_b750::emplace_back_ParallelWorkItem_ref::<NormalPage>(
                &raw mut evacuation_items,
                ParallelWorkItem::new(),
                page,
            );
        }
        // Promote young generation large objects.
        let new_lo_space = Heap::new_lo_space((*this).heap_);
        if !new_lo_space.is_null() {
            let mut it = LargeObjectSpace::begin(new_lo_space as *mut LargeObjectSpace);
            while it.internal_op_ne_T_const_55b61(LargeObjectSpace::end(new_lo_space as *mut LargeObjectSpace)) {
                let current =
                    PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&mut PageIteratorImpl::<
                        LargePage,
                        *mut LargePage,
                    >::internal_op_post_inc_i32_b3744(
                        &raw mut it, 0
                    ));
                let object = LargePage::GetObject(current);
                // The black-allocated flag was already cleared in SweepLargeSpace().
                if (*(*this).marking_state_).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(object) {
                    OldLargeObjectSpace::PromoteNewLargeObject(Heap::lo_space((*this).heap_), current);
                    BasePage::set_will_be_promoted(current as *mut BasePage, true);
                    vector_LargePage_ptr::__Cr_push_back_T_7444b(&raw mut (*this).promoted_large_pages_, current);
                    vector_b750::emplace_back_ParallelWorkItem_ref::<LargePage>(
                        &raw mut evacuation_items,
                        ParallelWorkItem::new(),
                        current,
                    );
                }
            }
            LargeObjectSpace::set_objects_size(new_lo_space as *mut LargeObjectSpace, 0);
        }
        let pages_count = vector_b750::size(&raw const evacuation_items);
        let mut wanted_num_tasks: usize = 0;
        if !vector_b750::empty(&raw const evacuation_items) {
            wanted_num_tasks = CreateAndExecuteEvacuationTasks(
                (*this).heap_,
                this,
                &mut rt::scoped(vector_b750::__Cr_new_T_8c437(&raw mut evacuation_items)).0,
            );
        }
        let aborted_pages = Self::PostProcessAbortedEvacuationCandidates(this);
        if (*v8_flags.p()).trace_evacuation.to_bool() {
            TraceEvacuation(
                Heap::isolate((*this).heap_),
                pages_count,
                wanted_num_tasks,
                live_bytes as usize,
                aborted_pages,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_EvacuatePagesInParallel_Lambda {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_EvacuatePagesInParallel_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, page: *mut NormalPage) {
        let kFraction: f64 = 0.05;
        if RandomNumberGenerator::NextDouble(Isolate::fuzzer_rng(Heap::isolate((*(*this).this_).heap_))) < kFraction {
            MarkCompactCollector::ReportAbortedEvacuationCandidateDueToFlags((*this).this_, page);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationWeakObjectRetainer {
    pub base: WeakObjectRetainer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvacuationWeakObjectRetainer_vtable {
    pub destroy: unsafe fn(*mut EvacuationWeakObjectRetainer),
    pub delete: unsafe fn(*mut EvacuationWeakObjectRetainer),
    pub RetainAs: unsafe fn(*mut EvacuationWeakObjectRetainer, usize) -> Tagged_Object,
    pub ShouldRecordSlots: unsafe fn(*const EvacuationWeakObjectRetainer) -> bool,
    pub RecordSlot: unsafe fn(*mut EvacuationWeakObjectRetainer, usize, usize, usize),
}

pub static EvacuationWeakObjectRetainer_VTABLE: rt::Const<(rt::VTable<EvacuationWeakObjectRetainer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvacuationWeakObjectRetainer_vtable {
            destroy: EvacuationWeakObjectRetainer::dtor,
            delete: |p0| unsafe {
                EvacuationWeakObjectRetainer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RetainAs: |p0, p1| unsafe { EvacuationWeakObjectRetainer::RetainAs(p0, rt::same_bytes(p1)) },
            ShouldRecordSlots: EvacuationWeakObjectRetainer::ShouldRecordSlots,
            RecordSlot: |p0, p1, p2, p3| unsafe {
                EvacuationWeakObjectRetainer::RecordSlot(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

impl EvacuationWeakObjectRetainer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WeakObjectRetainer::new() };
        this.base.vptr = &raw const EvacuationWeakObjectRetainer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakObjectRetainer::dtor(this as *mut WeakObjectRetainer); }

    #[inline]
    pub unsafe fn RetainAs(this: *mut Self, object: Tagged_Object) -> Tagged_Object {
        if object.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
            let map_word = HeapObject::map_word_RelaxedLoadTag(heap_object.op_arrow(), kRelaxedLoad);
            if map_word.IsForwardingAddress() {
                return Tagged_Object::new_TaggedImpl_1_usize(map_word.ToForwardingAddress(heap_object).base);
            }
        }
        object
    }

    #[inline]
    pub unsafe fn ShouldRecordSlots(this: *const Self) -> bool {
        // We are already in evacuation. All slots should already be recorded.
        false
    }

    #[inline]
    pub unsafe fn RecordSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        object: Tagged_HeapObject,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl MarkCompactCollector {
    pub unsafe fn Evacuate(this: *mut Self) {
        let _gc_tracer_scope40 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_EVACUATE,
            thread_kind::kMain,
        ));
        {
            let _gc_tracer_scope41 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_PROLOGUE,
                thread_kind::kMain,
            ));
            Self::EvacuatePrologue(this);
        }
        {
            let _gc_tracer_scope42 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_COPY,
                thread_kind::kMain,
            ));
            Self::EvacuatePagesInParallel(this);
        }
        Self::UpdatePointersAfterEvacuation(this);
        {
            let _gc_tracer_scope43 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_EPILOGUE,
                thread_kind::kMain,
            ));
            Self::EvacuateEpilogue(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatingItem_vtable {
    pub destroy: unsafe fn(*mut UpdatingItem),
    pub delete: unsafe fn(*mut UpdatingItem),
    pub Process: unsafe fn(*mut UpdatingItem),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatingItem {
    pub vptr: *const rt::Table,
    pub base: ParallelWorkItem,
}

pub static UpdatingItem_VTABLE: rt::Const<(rt::VTable<UpdatingItem_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UpdatingItem_vtable {
        destroy: UpdatingItem::dtor,
        delete: |p0| unsafe {
            UpdatingItem::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Process: |p0| rt::pure_virtual(),
    },
},));

impl UpdatingItem {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const UpdatingItem_VTABLE.0.0.slots as *const rt::Table, base: ParallelWorkItem::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingJob {
    pub base: JobTask,
    pub collector_: *mut MarkCompactCollector,
    pub updating_items_: vector_unique_ptr_UpdatingItem,
    pub remaining_updating_items_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub generator_: IndexGenerator,
    pub tracer_: *mut GCTracer,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingJob_vtable {
    pub destroy: unsafe fn(*mut PointersUpdatingJob),
    pub delete: unsafe fn(*mut PointersUpdatingJob),
    pub Run: unsafe fn(*mut PointersUpdatingJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const PointersUpdatingJob, usize) -> usize,
}

pub static PointersUpdatingJob_VTABLE: rt::Const<(rt::VTable<PointersUpdatingJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PointersUpdatingJob_vtable {
            destroy: PointersUpdatingJob::dtor,
            delete: |p0| unsafe {
                PointersUpdatingJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: PointersUpdatingJob::Run,
            GetMaxConcurrency: PointersUpdatingJob::GetMaxConcurrency,
        },
    },));

impl PointersUpdatingJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PointersUpdatingJob_VTABLE.0.0.slots as *const rt::Table;
        IndexGenerator::dtor(&raw mut (*this).generator_);
        vector_unique_ptr_UpdatingItem::__Cr_dtor_944fd(&raw mut (*this).updating_items_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        collector: *mut MarkCompactCollector,
        updating_items: *mut vector_unique_ptr_UpdatingItem,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const PointersUpdatingJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector_ = collector;
        (*this).updating_items_ = vector_unique_ptr_UpdatingItem::__Cr_new_T_8c437(updating_items);
        (*this).remaining_updating_items_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(
                vector_unique_ptr_UpdatingItem::size(&raw const (*this).updating_items_),
            );
        IndexGenerator::ctor(
            &raw mut (*this).generator_,
            vector_unique_ptr_UpdatingItem::size(&raw const (*this).updating_items_),
        );
        (*this).tracer_ = Heap::tracer(Isolate::heap(isolate));
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch((*this).tracer_) as usize;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap((*this).collector_))));
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope44 = rt::scoped(GCTracer_Scope::new(
                (*this).tracer_,
                GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_PARALLEL,
                thread_kind::kMain,
            ));
            Self::UpdatePointers(this, delegate);
        } else {
            let _gc_tracer_scope45 = rt::scoped(GCTracer_Scope::new(
                (*this).tracer_,
                GCTracer_Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
                thread_kind::kBackground,
            ));
            Self::UpdatePointers(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn UpdatePointers(this: *mut Self, delegate: *mut JobDelegate) {
        while __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_updating_items_.base.base,
            memory_order_relaxed,
        ) > 0
        {
            let mut index = IndexGenerator::GetNext(&raw mut (*this).generator_);
            if !index.__Cr_to_bool_const_b2e93() {
                return;
            }
            let mut i = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut index);
            while i < vector_unique_ptr_UpdatingItem::size(&raw const (*this).updating_items_) {
                let work_item = vector_unique_ptr_UpdatingItem::op_index(&raw mut (*this).updating_items_, i);
                if !ParallelWorkItem::TryAcquire(&raw mut (*(*work_item).op_arrow()).base) {
                    break;
                }
                let this_1 = (*work_item).op_arrow();
                RememberedSetUpdatingItem::Process(this_1 as *mut RememberedSetUpdatingItem);
                if __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).remaining_updating_items_.base,
                    1,
                    memory_order_relaxed,
                ) <= 1
                {
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let items = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_updating_items_.base.base,
            memory_order_relaxed,
        );
        if !(*v8_flags.p()).parallel_pointer_update.to_bool()
            || !MarkCompactCollector::UseBackgroundThreadsInCycle((*this).collector_)
        {
            return items.min(1);
        }
        let kMaxPointerUpdateTasks: usize = 8;
        let max_concurrency = kMaxPointerUpdateTasks.min(items);
        max_concurrency
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem {
    pub base: UpdatingItem,
    pub heap_: *mut Heap,
    pub marking_state_: *mut NonAtomicMarkingState,
    pub page_: *mut MutablePage,
    pub record_old_to_shared_slots_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_vtable {
    pub destroy: unsafe fn(*mut RememberedSetUpdatingItem),
    pub delete: unsafe fn(*mut RememberedSetUpdatingItem),
    pub Process: unsafe fn(*mut RememberedSetUpdatingItem),
}

pub static RememberedSetUpdatingItem_VTABLE: rt::Const<(rt::VTable<RememberedSetUpdatingItem_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RememberedSetUpdatingItem_vtable {
            destroy: RememberedSetUpdatingItem::dtor,
            delete: |p0| unsafe {
                RememberedSetUpdatingItem::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Process: RememberedSetUpdatingItem::Process,
        },
    },));

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, page: *mut MutablePage) -> Self {
        let mut this = Self {
            base: UpdatingItem::new(),
            heap_: heap,
            marking_state_: std::ptr::null_mut::<NonAtomicMarkingState>(),
            page_: std::ptr::null_mut::<MutablePage>(),
            record_old_to_shared_slots_: false,
        };
        this.base.vptr = &raw const RememberedSetUpdatingItem_VTABLE.0.0.slots as *const rt::Table;
        this.marking_state_ = Heap::non_atomic_marking_state(this.heap_);
        this.page_ = page;
        this.record_old_to_shared_slots_ =
            Isolate::has_shared_space(Heap::isolate(heap)) && !BasePage::is_writable_shared(page as *const BasePage);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UpdatingItem::dtor(this as *mut UpdatingItem); }

    #[inline]
    pub unsafe fn Process(this: *mut Self) {
        Self::UpdateUntypedPointers(this);
        Self::UpdateTypedPointers(this);
    }

    #[inline]
    pub unsafe fn CheckSlotForOldToSharedUntyped_CompressedMaybeObjectSlot(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        page: *mut MutablePage,
        slot: CompressedMaybeObjectSlot,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if !slot
            .load_PtrComprCageBase(cage_base)
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return;
        }
        if HeapLayout::InWritableSharedSpace(heap_object) {
            RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_beedb::<3>(
                page,
                BasePage::Offset(page as *const BasePage, slot.base.address()),
            );
        }
    }

    #[inline]
    pub unsafe fn CheckSlotForOldToSharedTyped(
        this: *mut Self,
        page: *mut MutablePage,
        slot_type: SlotType,
        addr: usize,
        jit_allocation: *mut WritableJitAllocation,
    ) {
        let heap_object =
            UpdateTypedSlotHelper::GetTargetObject(BasePage::heap(page as *const BasePage), slot_type, addr);
        if HeapLayout::InWritableSharedSpace(heap_object) {
            let offset = BasePage::Offset(page as *const BasePage, addr);
            RememberedSet::<3>::InsertTyped::<3>(page, slot_type, offset as u32);
        }
    }

    #[inline]
    pub unsafe fn CheckAndUpdateOldToNewSlot_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
        cage_base: PtrComprCageBase,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if !slot
            .op_deref()
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return;
        }
        if !FlagValues::sticky_mark_bits.to_bool() {}
        // OLD_TO_NEW slots are recorded in dead memory, so they might point to
        // dead objects. They can also point to live objects on new space pages
        // where evacuation was aborted.
        UpdateSlot_CompressedMaybeObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn CheckAndUpdateOldToNewSlot_FullMaybeObjectSlot(
        this: *mut Self,
        slot: FullMaybeObjectSlot,
        cage_base: PtrComprCageBase,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if !slot
            .op_deref()
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return;
        }
        if !FlagValues::sticky_mark_bits.to_bool() {}
        // OLD_TO_NEW slots are recorded in dead memory, so they might point to
        // dead objects. They can also point to live objects on new space pages
        // where evacuation was aborted.
        UpdateSlot_FullMaybeObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn UpdateUntypedPointers(this: *mut Self) {
        Self::UpdateUntypedOldToNewPointers::<0, 0>(this);
        Self::UpdateUntypedOldToNewPointers::<1, 1>(this);
        Self::UpdateUntypedOldToOldPointers(this);
        Self::UpdateUntypedTrustedToCodePointers(this);
        Self::UpdateUntypedTrustedToTrustedPointers(this);
    }

    #[inline]
    pub unsafe fn UpdateUntypedOldToNewPointers<const OLD_TO_NEW_TYPE: u32, const N: usize>(this: *mut Self) {
        if MutablePage::internal_slot_set_127_f66e7::<N>((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        // Marking bits are cleared already when the page is already swept. This
        // is fine since in that case the sweeper has already removed dead invalid
        // objects as well.
        RememberedSet::<OLD_TO_NEW_TYPE>::internal_Iterate_MutablePage_ptr_Lambda_EmptyBucketMode_194_772d9::<N>(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda::<OLD_TO_NEW_TYPE> {
                this_: this,
                cage_base,
            },
            KEEP_EMPTY_BUCKETS,
        );
        // Full GCs will empty new space, so [old_to_new_type] is empty.
        MutablePage::ReleaseSlotSet((*this).page_, OLD_TO_NEW_TYPE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<const OLD_TO_NEW_TYPE: u32> {
    pub this_: *mut RememberedSetUpdatingItem,
    pub cage_base: PtrComprCageBase,
}

impl<const OLD_TO_NEW_TYPE: u32> RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_Lambda<OLD_TO_NEW_TYPE> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        RememberedSetUpdatingItem::CheckAndUpdateOldToNewSlot_CompressedMaybeObjectSlot(
            (*this).this_,
            slot,
            (*this).cage_base,
        );
        // A new space string might have been promoted into the shared heap
        // during GC.
        if (*(*this).this_).record_old_to_shared_slots_ {
            RememberedSetUpdatingItem::CheckSlotForOldToSharedUntyped_CompressedMaybeObjectSlot(
                (*this).this_,
                (*this).cage_base,
                (*(*this).this_).page_,
                slot,
            );
        }
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn UpdateUntypedOldToOldPointers(this: *mut Self) {
        if MutablePage::internal_slot_set_127_f66e7::<2>((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        if BasePage::is_executable((*this).page_ as *const BasePage) {
            // When updating pointer in an InstructionStream (in particular, the
            // pointer to relocation info), we need to use WriteProtectedSlots that
            // ensure that the code page is unlocked.
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(
                jit_page,
                BasePage::area_start((*this).page_ as *const BasePage),
                BasePage::area_size((*this).page_ as *const BasePage),
            );
            let _jit_page = rt::guard(jit_page);
            RememberedSet::<2>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_e946a(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287 {
                    jit_page,
                    cage_base: &raw const cage_base,
                },
                KEEP_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet::<2>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_41619(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300 {
                    cage_base: &raw const cage_base,
                    this_: this,
                },
                KEEP_EMPTY_BUCKETS,
            );
        }
        MutablePage::ReleaseSlotSet((*this).page_, OLD_TO_OLD);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287 {
    pub jit_page: *mut WritableJitPage,
    pub cage_base: *const PtrComprCageBase,
}

impl RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, (*this).jit_page, slot.base.address());
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        UpdateSlot_19d2(
            *(*this).cage_base,
            WriteProtectedSlot::<CompressedObjectSlot>::internal_new_WritableJitAllocation_ref_usize_fefad(
                &raw mut jit_allocation,
                slot.base.address(),
            ),
        );
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300 {
    pub cage_base: *const PtrComprCageBase,
    pub this_: *mut RememberedSetUpdatingItem,
}

impl RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        UpdateSlot_CompressedMaybeObjectSlot(*(*this).cage_base, slot);
        // A string might have been promoted into the shared heap during
        // GC.
        if (*(*this).this_).record_old_to_shared_slots_ {
            RememberedSetUpdatingItem::CheckSlotForOldToSharedUntyped_CompressedMaybeObjectSlot(
                (*this).this_,
                *(*this).cage_base,
                (*(*this).this_).page_,
                slot,
            );
        }
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn UpdateUntypedTrustedToCodePointers(this: *mut Self) {
        if MutablePage::internal_slot_set_127_f66e7::<4>((*this).page_).is_null() {
            return;
        }
        // When the sandbox is enabled, we must not process the TRUSTED_TO_CODE
        // remembered set on any chunk that is located inside the sandbox (in which
        // case the set should be unused). This is because an attacker could either
        // directly modify the TRUSTED_TO_CODE set on such a chunk, or trick the GC
        // into populating it with invalid pointers, both of which may lead to
        // memory corruption inside the (trusted) code space here.
        rt::check!(
            OutsideSandbox(BasePage::ChunkAddress((*this).page_ as *const BasePage)),
            V8_Fatal,
            c"OutsideSandbox(page_->ChunkAddress())"
        );
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        let code_cage_base = PtrComprCageBase::new(Isolate::code_cage_base(Heap::isolate((*this).heap_)));
        RememberedSet::<4>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_d2408(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda {
                cage_base,
                code_cage_base,
                isolate: IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
            },
            FREE_EMPTY_BUCKETS,
        );
        MutablePage::ReleaseSlotSet((*this).page_, TRUSTED_TO_CODE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda {
    pub cage_base: PtrComprCageBase,
    pub code_cage_base: PtrComprCageBase,
    pub isolate: IsolateForSandbox,
}

impl RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        UpdateStrongCodeSlot(
            (*this).isolate,
            (*this).cage_base,
            (*this).code_cage_base,
            OffHeapCompressedObjectSlot::<ExternalCodeCompressionScheme>::new(slot.base.address()),
        );
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn UpdateUntypedTrustedToTrustedPointers(this: *mut Self) {
        if MutablePage::internal_slot_set_127_f66e7::<5>((*this).page_).is_null() {
            return;
        }
        // When the sandbox is enabled, we must not process the TRUSTED_TO_TRUSTED
        // remembered set on any chunk that is located inside the sandbox (in which
        // case the set should be unused). This is because an attacker could either
        // directly modify the TRUSTED_TO_TRUSTED set on such a chunk, or trick the
        // GC into populating it with invalid pointers, both of which may lead to
        // memory corruption inside the trusted space here.
        rt::check!(
            OutsideSandbox(BasePage::ChunkAddress((*this).page_ as *const BasePage)),
            V8_Fatal,
            c"OutsideSandbox(page_->ChunkAddress())"
        );
        // TODO(saelo) we can probably drop all the cage_bases here once we no
        // longer need to pass them into our slot implementations.
        let unused_cage_base = PtrComprCageBase::new(kNullAddress);
        if BasePage::is_executable((*this).page_ as *const BasePage) {
            // When updating the InstructionStream -> Code pointer, we need to use
            // WriteProtectedSlots that ensure that the code page is unlocked.
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(
                jit_page,
                BasePage::area_start((*this).page_ as *const BasePage),
                BasePage::area_size((*this).page_ as *const BasePage),
            );
            let _jit_page = rt::guard(jit_page);
            RememberedSet::<5>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_f9538(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377 {
                    jit_page,
                    unused_cage_base: &raw const unused_cage_base,
                },
                FREE_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet::<5>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_d15b2(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391 {
                    unused_cage_base: &raw const unused_cage_base,
                },
                FREE_EMPTY_BUCKETS,
            );
        }
        MutablePage::ReleaseSlotSet((*this).page_, TRUSTED_TO_TRUSTED);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377 {
    pub jit_page: *mut WritableJitPage,
    pub unused_cage_base: *const PtrComprCageBase,
}

impl RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, (*this).jit_page, slot.base.address());
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        UpdateStrongSlot_f20c(
            *(*this).unused_cage_base,
            WriteProtectedSlot_ProtectedPointerSlot::internal_new_WritableJitAllocation_ref_usize_1e451(
                &raw mut jit_allocation,
                slot.base.address(),
            ),
        );
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391 {
    pub unused_cage_base: *const PtrComprCageBase,
}

impl RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        UpdateSlot_ProtectedMaybeObjectSlot(
            *(*this).unused_cage_base,
            ProtectedMaybeObjectSlot::new_usize(slot.base.address()),
        );
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn UpdateTypedPointers(this: *mut Self) {
        if !BasePage::is_executable((*this).page_ as *const BasePage) {
            return;
        }
        rt::local!(jit_page, WritableJitPage);
        ThreadIsolation::LookupWritableJitPage(
            jit_page,
            BasePage::area_start((*this).page_ as *const BasePage),
            BasePage::area_size((*this).page_ as *const BasePage),
        );
        let _jit_page = rt::guard(jit_page);
        Self::UpdateTypedOldToNewPointers(this, jit_page);
        Self::UpdateTypedOldToOldPointers(this, jit_page);
    }

    #[inline]
    pub unsafe fn UpdateTypedOldToNewPointers(this: *mut Self, jit_page: *mut WritableJitPage) {
        if MutablePage::internal_typed_slot_set_140_3eb7b::<0>((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        let check_and_update_old_to_new_slot_fn =
            RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424 { this_: this, cage_base };
        RememberedSet::<0>::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_dcdcc(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430 {
                this_: this,
                check_and_update_old_to_new_slot_fn: &raw const check_and_update_old_to_new_slot_fn,
                jit_page,
            },
        );
        // Full GCs will empty new space, so OLD_TO_NEW is empty.
        MutablePage::ReleaseTypedSlotSet((*this).page_, OLD_TO_NEW);
        // OLD_TO_NEW_BACKGROUND typed slots set should always be empty.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424 {
    pub this_: *mut RememberedSetUpdatingItem,
    pub cage_base: PtrComprCageBase,
}

impl RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        RememberedSetUpdatingItem::CheckAndUpdateOldToNewSlot_FullMaybeObjectSlot(
            (*this).this_,
            slot,
            (*this).cage_base,
        );
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430 {
    pub this_: *mut RememberedSetUpdatingItem,
    pub check_and_update_old_to_new_slot_fn: *const RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424,
    pub jit_page: *mut WritableJitPage,
}

impl RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot: usize) -> SlotCallbackResult {
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, (*this).jit_page, slot);
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        UpdateTypedSlotHelper::internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_0c0c3(
            &raw mut jit_allocation,
            (*(*this).this_).heap_,
            slot_type,
            slot,
            *(*this).check_and_update_old_to_new_slot_fn,
        );
        // A new space string might have been promoted into the shared heap
        // during GC.
        if (*(*this).this_).record_old_to_shared_slots_ {
            RememberedSetUpdatingItem::CheckSlotForOldToSharedTyped(
                (*this).this_,
                (*(*this).this_).page_,
                slot_type,
                slot,
                &raw mut jit_allocation,
            );
        }
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn UpdateTypedOldToOldPointers(this: *mut Self, jit_page: *mut WritableJitPage) {
        if MutablePage::internal_typed_slot_set_140_3eb7b::<2>((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        RememberedSet::<2>::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_17e37(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda { this_: this, cage_base, jit_page },
        );
        MutablePage::ReleaseTypedSlotSet((*this).page_, OLD_TO_OLD);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda {
    pub this_: *mut RememberedSetUpdatingItem,
    pub cage_base: PtrComprCageBase,
    pub jit_page: *mut WritableJitPage,
}

impl RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot: usize) -> SlotCallbackResult {
        // Using UpdateStrongSlot is OK here, because there are no weak
        // typed slots.
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, (*this).jit_page, slot);
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        let result = UpdateTypedSlotHelper::internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_e1781(&raw mut jit_allocation, (*(*this).this_).heap_, slot_type, slot, RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda { cage_base: (*this).cage_base });
        // A string might have been promoted into the shared heap during GC.
        if (*(*this).this_).record_old_to_shared_slots_ {
            RememberedSetUpdatingItem::CheckSlotForOldToSharedTyped(
                (*this).this_,
                (*(*this).this_).page_,
                slot_type,
                slot,
                &raw mut jit_allocation,
            );
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda {
    pub cage_base: PtrComprCageBase,
}

impl RememberedSetUpdatingItem_UpdateTypedOldToOldPointers_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        UpdateStrongSlot_FullMaybeObjectSlot((*this).cage_base, slot);
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

pub unsafe fn local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_415fd<
    IterateableSpace: Copy,
>(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut IterateableSpace,
) {
    let mut begin_1 = LargeObjectSpace::begin(space as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(space as *mut LargeObjectSpace);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        'next: {
            let page = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut begin_1) as *mut MutablePage;
            // No need to update pointers on evacuation candidates. Evacuated pages will
            // be released after this phase.
            if BasePage::is_evacuation_candidate(page as *const BasePage)
                && !BasePage::evacuation_was_aborted(page as *const BasePage)
            {
                break 'next;
            }
            if MutablePage::ContainsAnySlots(page) {
                vector_unique_ptr_UpdatingItem::emplace_back_b48a(
                    items,
                    &mut rt::scoped(make_unique_T_712::<RememberedSetUpdatingItem>(RememberedSetUpdatingItem::new(
                        BaseSpace::heap(space as *const BaseSpace),
                        page,
                    )))
                    .0,
                );
            }
        }
        PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_inc_79d15(&raw mut begin_1);
    }
}

pub unsafe fn local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_9008f<
    IterateableSpace: Copy,
>(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut IterateableSpace,
) {
    let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        'next: {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1) as *mut MutablePage;
            // No need to update pointers on evacuation candidates. Evacuated pages will
            // be released after this phase.
            if BasePage::is_evacuation_candidate(page as *const BasePage)
                && !BasePage::evacuation_was_aborted(page as *const BasePage)
            {
                break 'next;
            }
            if MutablePage::ContainsAnySlots(page) {
                vector_unique_ptr_UpdatingItem::emplace_back_b48a(
                    items,
                    &mut rt::scoped(make_unique_T_712::<RememberedSetUpdatingItem>(RememberedSetUpdatingItem::new(
                        BaseSpace::heap(space as *const BaseSpace),
                        page,
                    )))
                    .0,
                );
            }
        }
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
    }
}

impl MarkCompactCollector {
    pub unsafe fn UpdatePointersAfterEvacuation(this: *mut Self) {
        let _gc_tracer_scope46 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS,
            thread_kind::kMain,
        ));
        {
            let _gc_tracer_scope47 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS,
                thread_kind::kMain,
            ));
            // The external string table is updated at the end.
            let mut updating_visitor = PointersUpdatingVisitor::new((*this).heap_);
            Heap::IterateRootsIncludingClients(
                (*this).heap_,
                &raw mut updating_visitor.base_RootVisitor,
                EnumSet::<i32, i32> { bits_: 769, _of: std::marker::PhantomData },
            );
        }
        {
            let _gc_tracer_scope48 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS,
                thread_kind::kMain,
            ));
            Self::UpdatePointersInClientHeaps(this);
        }
        {
            let _gc_tracer_scope49 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN,
                thread_kind::kMain,
            ));
            let mut updating_items = vector_unique_ptr_UpdatingItem::new();
            let _updating_items = rt::guard(&raw mut updating_items);
            local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_9008f::<OldSpace>(
                &raw mut updating_items,
                Heap::old_space((*this).heap_),
            );
            local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_9008f::<CodeSpace>(
                &raw mut updating_items,
                Heap::code_space((*this).heap_),
            );
            if !Heap::shared_space((*this).heap_).is_null() {
                local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_9008f::<SharedSpace>(
                    &raw mut updating_items,
                    Heap::shared_space((*this).heap_),
                );
            }
            local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_415fd::<
                OldLargeObjectSpace,
            >(&raw mut updating_items, Heap::lo_space((*this).heap_));
            local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_415fd::<
                CodeLargeObjectSpace,
            >(&raw mut updating_items, Heap::code_lo_space((*this).heap_));
            if !Heap::shared_lo_space((*this).heap_).is_null() {
                local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_415fd::<
                    SharedLargeObjectSpace,
                >(&raw mut updating_items, Heap::shared_lo_space((*this).heap_));
            }
            local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_9008f::<TrustedSpace>(
                &raw mut updating_items,
                Heap::trusted_space((*this).heap_),
            );
            local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_415fd::<
                TrustedLargeObjectSpace,
            >(&raw mut updating_items, Heap::trusted_lo_space((*this).heap_));
            if !Heap::shared_trusted_space((*this).heap_).is_null() {
                local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_9008f::<
                    SharedTrustedSpace,
                >(&raw mut updating_items, Heap::shared_trusted_space((*this).heap_));
            }
            if !Heap::shared_trusted_lo_space((*this).heap_).is_null() {
                local_CollectRememberedSetUpdatingItems_vector_unique_ptr_UpdatingItem_ptr_T_5490_415fd::<
                    SharedTrustedLargeObjectSpace,
                >(&raw mut updating_items, Heap::shared_trusted_lo_space((*this).heap_));
            }
            for page in rt::values(
                __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
                __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
            ) {
                if BasePage::evacuation_was_aborted(page as *const BasePage)
                    && MutablePage::ContainsAnySlots(page as *const MutablePage)
                {
                    vector_unique_ptr_UpdatingItem::emplace_back_b48a(
                        &raw mut updating_items,
                        &mut rt::scoped(make_unique_T_712::<RememberedSetUpdatingItem>(
                            RememberedSetUpdatingItem::new((*this).heap_, page as *mut MutablePage),
                        ))
                        .0,
                    );
                }
            }
            // Iterating to space may require a valid body descriptor for e.g.
            // WasmStruct which races with updating a slot in Map. Since to space is
            // empty after a full GC, such races can't happen.
            let mut pointers_updating_job =
                make_unique_5c65(Heap::isolate((*this).heap_), this, &raw mut updating_items);
            let _pointers_updating_job = rt::guard(&raw mut pointers_updating_job);
            {
                rt::temp!(t_2, unique_ptr_JobHandle);
                *t_2.p() = Platform::CreateJob(
                    V8::GetCurrentPlatform(),
                    task_priority::kUserBlocking,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<PointersUpdatingJob>(
                        &raw mut pointers_updating_job,
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17b7d.p() }),
                );
                let this_1 = (*t_2.live()).op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
            }
        }
        {
            let _gc_tracer_scope50 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_WEAK,
                thread_kind::kMain,
            ));
            // Update pointers from external string table.
            Heap_ExternalStringTable::UpdateReferences(
                &raw mut (*(*this).heap_).external_string_table_,
                Some(UpdateReferenceInExternalStringTableEntry_plain),
            );
            let mut evacuation_object_retainer = EvacuationWeakObjectRetainer::new();
            Heap::ProcessWeakListRoots((*this).heap_, &raw mut evacuation_object_retainer as *mut WeakObjectRetainer);
        }
        {
            let _gc_tracer_scope51 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES,
                thread_kind::kMain,
            ));
            Self::UpdatePointersInPointerTables(this);
        }
        // Flush the inner_pointer_to_code_cache which may now have stale contents.
        InnerPointerToCodeCache::Flush(Isolate::inner_pointer_to_code_cache(Heap::isolate((*this).heap_)));
    }

    /// Updates pointers to shared objects from client heaps.
    pub unsafe fn UpdatePointersInClientHeaps(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        if !Isolate::is_shared_space_isolate(isolate) {
            return;
        }
        GlobalSafepoint::internal_IterateClientIsolates_Lambda_Lambda_195_1f6a0(
            Isolate::global_safepoint(isolate),
            MarkCompactCollector_UpdatePointersInClientHeaps_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInClientHeaps_Lambda {
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_UpdatePointersInClientHeaps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        MarkCompactCollector::UpdatePointersInClientHeap((*this).this_, client);
    }
}

impl MarkCompactCollector {
    pub unsafe fn UpdatePointersInClientHeap(this: *mut Self, client: *mut Isolate) {
        let cage_base = PtrComprCageBase::new_Isolate_ptr(client);
        rt::local!(chunk_iterator, MemoryChunkIterator);
        MemoryChunkIterator::ctor(chunk_iterator, Isolate::heap(client));
        let _chunk_iterator = rt::guard(chunk_iterator);
        while MemoryChunkIterator::HasNext(chunk_iterator) {
            let page = MemoryChunkIterator::Next(chunk_iterator);
            let slot_count =
                RememberedSet::<3>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_3ea18(
                    page,
                    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617 { cage_base },
                    FREE_EMPTY_BUCKETS,
                );
            let owner = BasePage::owner_identity(page as *const BasePage);
            if slot_count == 0 || owner == NEW_SPACE || owner == NEW_LO_SPACE {
                MutablePage::ReleaseSlotSet(page, OLD_TO_SHARED);
            }
            let unused_cage_base = PtrComprCageBase::new(kNullAddress);
            let protected_slot_count =
                RememberedSet::<6>::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_9b616(
                    page,
                    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632 { unused_cage_base },
                    FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                MutablePage::ReleaseSlotSet(page, TRUSTED_TO_SHARED_TRUSTED);
            }
            if !BasePage::is_executable(page as *const BasePage) {
                continue;
            }
            rt::local!(jit_page, WritableJitPage);
            ThreadIsolation::LookupWritableJitPage(
                jit_page,
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage),
            );
            let _jit_page = rt::guard(jit_page);
            let typed_slot_count = RememberedSet::<3>::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_94390(
                page,
                MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649 { this_: this, jit_page },
            );
            if typed_slot_count == 0 {
                MutablePage::ReleaseTypedSlotSet(page, OLD_TO_SHARED);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617 {
    pub cage_base: PtrComprCageBase,
}

impl MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        UpdateOldToSharedSlot_CompressedMaybeObjectSlot((*this).cage_base, slot)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632 {
    pub unused_cage_base: PtrComprCageBase,
}

impl MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let protected_slot =
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot.base.address());
        UpdateOldToSharedSlot_ProtectedPointerSlot((*this).unused_cage_base, protected_slot)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649 {
    pub this_: *mut MarkCompactCollector,
    pub jit_page: *mut WritableJitPage,
}

impl MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot: usize) -> SlotCallbackResult {
        // Using UpdateStrongSlot is OK here, because there are no weak
        // typed slots.
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*(*this).this_).heap_));
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, (*this).jit_page, slot);
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        UpdateTypedSlotHelper::internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_c04a2(
            &raw mut jit_allocation,
            (*(*this).this_).heap_,
            slot_type,
            slot,
            MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda { cage_base },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda {
    pub cage_base: PtrComprCageBase,
}

impl MarkCompactCollector_UpdatePointersInClientHeap_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        UpdateStrongOldToSharedSlot((*this).cage_base, slot)
    }
}

impl MarkCompactCollector {
    /// Update pointers in sandbox-related pointer tables.
    pub unsafe fn UpdatePointersInPointerTables(this: *mut Self) {
        // Process an entry of a pointer table, returning either the relocated object
        // or a null pointer if the object wasn't relocated.
        let process_entry = MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673 { _empty: 0 };
        let process_table = MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683 { process_entry };
        MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683::call(
            &raw const process_table,
            Isolate::trusted_pointer_table(Heap::isolate((*this).heap_)),
            Heap::trusted_pointer_space((*this).heap_),
        );
        MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683::call(
            &raw const process_table,
            Isolate::shared_trusted_pointer_table(Heap::isolate((*this).heap_)),
            Isolate::shared_trusted_pointer_space(Heap::isolate((*this).heap_)),
        );
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(Heap::isolate((*this).heap_));
        JSDispatchTable::internal_IterateActiveEntriesIn_Lambda_Space_ptr_Lambda_453_fd993(
            jdt,
            Heap::js_dispatch_table_space((*this).heap_),
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703 {
                jdt,
                process_entry: &raw const process_entry,
                embedded_data: &raw const embedded_data,
                this_: this,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673 {
    pub _empty: u8,
}

impl MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        content: usize,
    ) -> internal_Tagged_c3d49<ExposedTrustedObject, Tagged_HeapObject> {
        let heap_obj =
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(content), SourceLocation::CurrentIfDebug());
        let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
        if !map_word.IsForwardingAddress() {
            return internal_Tagged_c3d49::<ExposedTrustedObject, Tagged_HeapObject>::new();
        }
        let relocated_object = map_word.ToForwardingAddress(heap_obj);
        TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(relocated_object, SourceLocation::CurrentIfDebug())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683 {
    pub process_entry: MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673,
}

impl MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        table: *mut TrustedPointerTable,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) {
        TrustedPointerTable::IterateActiveEntriesIn_Lambda(
            table,
            space,
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686 {
                process_entry: &raw const (*this).process_entry,
                table,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686 {
    pub process_entry: *const MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673,
    pub table: *mut TrustedPointerTable,
}

impl MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686 {
    #[inline]
    pub unsafe fn call(this: *const Self, handle: u32, content: usize) {
        let relocated_object =
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673::call((*this).process_entry, content);
        if relocated_object.base.is_null() {
            return;
        }
        TrustedPointerTable::Update((*this).table, handle, relocated_object.base.base.ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703 {
    pub jdt: *mut JSDispatchTable,
    pub process_entry: *const MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673,
    pub embedded_data: *const EmbeddedData,
    pub this_: *mut MarkCompactCollector,
}

impl MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703 {
    #[inline]
    pub unsafe fn call(this: *const Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let code_address = JSDispatchTable::GetCodeAddress((*this).jdt, handle);
        let entrypoint_address = JSDispatchTable::GetEntrypoint((*this).jdt, handle);
        let relocated_code = internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
            ExposedTrustedObject,
        >(MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673::call(
            (*this).process_entry,
            code_address,
        ));
        let code_object_was_relocated = !relocated_code.base.is_null();
        let mut code = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
            if code_object_was_relocated {
                Tagged_Object::new_TaggedImpl_1_usize(relocated_code.base.base)
            } else {
                Tagged_Object::new_usize(code_address)
            },
            SourceLocation::CurrentIfDebug(),
        );
        let instruction_stream_was_relocated = Code::instruction_start(code.op_arrow()) != entrypoint_address;
        if code_object_was_relocated || instruction_stream_was_relocated {
            let mut old_entrypoint = JSDispatchTable::GetEntrypoint((*this).jdt, handle);
            // Ensure tiering trampolines are not overwritten here.
            let new_entrypoint = MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5716::call(
                &MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5716 {
                    old_entrypoint: &raw mut old_entrypoint,
                    embedded_data: (*this).embedded_data,
                    code: &raw mut code,
                },
            );
            JSDispatchTable::SetCodeAndEntrypointNoWriteBarrier(
                (*this).jdt,
                handle,
                code,
                new_entrypoint,
                Heap::isolate((*(*this).this_).heap_),
            );
            rt::check!(
                !JSDispatchTable::IsTieringRequested((*this).jdt, handle) || old_entrypoint == new_entrypoint,
                V8_Fatal,
                c"jdt.IsTieringRequested(handle) implies old_entrypoint == new_entrypoint"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5716 {
    pub old_entrypoint: *mut usize,
    pub embedded_data: *const EmbeddedData,
    pub code: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
}

impl MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5716 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::StartMaglevOptimizeJob)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::OptimizeMaglevEager)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::StartTurbofanOptimizeJob)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::OptimizeTurbofanEager)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::FunctionLogNextExecution)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkReoptimizeLazyDeoptimized)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint
            == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkLazyDeoptimized)
        {
            return *(*this).old_entrypoint;
        }
        if *(*this).old_entrypoint == EmbeddedData::InstructionStartOf((*this).embedded_data, builtin::MarkFlushed) {
            return *(*this).old_entrypoint;
        }
        Code::instruction_start((*(*this).code).op_arrow())
    }
}

impl MarkCompactCollector {
    pub unsafe fn ReportAbortedEvacuationCandidateDueToOOM(
        this: *mut Self,
        failed_start: usize,
        page: *mut NormalPage,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_pair_usize_NormalPage_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).aborted_evacuation_candidates_due_to_oom_,
            __Cr_make_pair_T_T_525_9be21::<usize, *mut NormalPage>(failed_start, page),
        );
    }

    pub unsafe fn ReportAbortedEvacuationCandidateDueToFlags(this: *mut Self, page: *mut NormalPage) {
        if BasePage::evacuation_was_aborted(page as *const BasePage) {
            // There could be multiple references leading to pages that should be
            // aborted.
            return;
        }
        NormalPage::AbortEvacuation(page);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_7444b(
            &raw mut (*this).aborted_evacuation_candidates_due_to_flags_,
            page,
        );
    }

    pub unsafe fn ReportAbortedEvacuationCandidateDueToRunningCode(this: *mut Self, page: *mut NormalPage) {
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut NormalPage>>::insert_NormalPage_ptr(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
            page,
        );
    }
}

pub unsafe fn ReRecordPage(heap: *mut Heap, failed_start: usize, page: *mut NormalPage) {
    // Aborted compaction page. We have to record slots here, since we
    // might not have recorded them in first place.

    // Remove mark bits in evacuated area.
    MarkingBitmap::ClearRange_1(
        MutablePage::marking_bitmap(page as *mut MutablePage),
        MarkingBitmap::AddressToIndex(BasePage::area_start(page as *const BasePage)),
        MarkingBitmap::LimitAddressToIndex(failed_start),
    );
    // Remove outdated slots.
    RememberedSet::<0>::RemoveRange::<0>(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<0>::RemoveRangeTyped::<0>(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
    );
    RememberedSet::<1>::RemoveRange::<1>(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<3>::RemoveRange::<3>(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        FREE_EMPTY_BUCKETS,
    );
    RememberedSet::<3>::RemoveRangeTyped::<3>(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
    );
    // Re-record slots and recompute live bytes.
    let mut visitor = EvacuateRecordOnlyVisitor::new(heap);
    LiveObjectVisitor::VisitMarkedObjectsNoFail_EvacuateRecordOnlyVisitor(page, &raw mut visitor);
    MutablePage::SetLiveBytes(
        page as *mut MutablePage,
        EvacuateRecordOnlyVisitor::live_object_size(&raw const visitor),
    );
    // Array buffers will be processed during pointer updating.
}

impl MarkCompactCollector {
    /// Returns number of aborted pages.
    pub unsafe fn PostProcessAbortedEvacuationCandidates(this: *mut Self) -> usize {
        // Actually abort evacuation on pages that ran into OOM during parallel
        // compaction.
        for start_and_page in rt::values(
            vector_pair_usize_NormalPage_ptr::begin(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_).__i_,
            vector_pair_usize_NormalPage_ptr::end(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_).__i_,
        ) {
            let page = start_and_page.second;
            NormalPage::AbortEvacuation(page);
        }
        // Re-record slots on aborted pages. Note that pages that were aborted due to
        // OOM have half of their objects copied away while the other half stays in
        // place. In order to be able to re-record slots these pages must be marked as
        // evacuation candidate as there could be multiple such pages that have inter
        // aborted-page references.
        for start_and_page in rt::values(
            vector_pair_usize_NormalPage_ptr::begin(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_).__i_,
            vector_pair_usize_NormalPage_ptr::end(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_).__i_,
        ) {
            ReRecordPage((*this).heap_, start_and_page.first, start_and_page.second);
        }
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).aborted_evacuation_candidates_due_to_flags_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).aborted_evacuation_candidates_due_to_flags_).__i_,
        ) {
            ReRecordPage((*this).heap_, BasePage::area_start(page as *const BasePage), page);
        }
        let aborted_pages =
            vector_pair_usize_NormalPage_ptr::size(&raw const (*this).aborted_evacuation_candidates_due_to_oom_)
                .wrapping_add(__Cr_vector_NormalPage_ptr_f8e8a::size(
                    &raw const (*this).aborted_evacuation_candidates_due_to_flags_,
                ));
        let mut aborted_pages_verified: usize = 0;
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).old_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).old_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                // Pages are handled later when the non-aborted ones are released.
                aborted_pages_verified = aborted_pages_verified.wrapping_add(1);
            } else {
                // There's no need to fix flags for successful evacuation candidates as
                // such pages will be released momentarily.
            }
        }
        for page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                aborted_pages_verified = aborted_pages_verified.wrapping_add(1);
            }
        }
        let _cmp = CmpEQImpl_usize_usize(aborted_pages_verified, aborted_pages);
        rt::check!(_cmp, V8_Fatal, c"aborted_pages_verified == aborted_pages");
        aborted_pages
    }

    pub unsafe fn ReleasePage(this: *mut Self, space: *mut PagedSpaceBase, page: *mut NormalPage) {
        ((**(space as *const *const PagedSpaceBase_vtable)).RemovePageFromSpace)(space, page);
        match BaseSpace::identity(space as *const BaseSpace) {
            SHARED_SPACE => {
                // Old-to-new slots in old objects may be overwritten with references to
                // shared objects. Postpone releasing empty pages so that updating
                // old-to-new slots in dead old objects may access the dead shared
                // objects.
                MemoryAllocator::Free(
                    Heap::memory_allocator(Self::heap(this)),
                    memory_allocator_free_mode::kDelayThenRelease,
                    page as *mut MutablePage,
                );
            }
            OLD_SPACE | NEW_SPACE => {
                MemoryAllocator::Free(
                    Heap::memory_allocator(Self::heap(this)),
                    memory_allocator_free_mode::kDelayThenPool,
                    page as *mut MutablePage,
                );
            }
            _ => {
                MemoryAllocator::Free(
                    Heap::memory_allocator(Self::heap(this)),
                    memory_allocator_free_mode::kImmediately,
                    page as *mut MutablePage,
                );
            }
        }
    }

    pub unsafe fn StartSweepNewSpace(this: *mut Self) {
        let paged_space = PagedNewSpace::paged_space(Heap::paged_new_space((*this).heap_));
        PagedSpaceBase::ClearAllocatorState(paged_space as *mut PagedSpaceBase);
        Heap::StartResizeNewSpace((*this).heap_);
        let mut it = PagedSpaceBase::begin(paged_space as *mut PagedSpaceBase);
        while it.internal_op_ne_T_const_55b61(PagedSpaceBase::end(paged_space as *mut PagedSpaceBase)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::internal_op_post_inc_i32_97e02(
                &raw mut it, 0
            ));
            if MutablePage::live_bytes(p as *const MutablePage) > 0 {
                // Non-empty pages will be evacuated/promoted.
                continue;
            }
            if PagedSpaceForNewSpace::ShouldReleaseEmptyPage(paged_space) {
                Self::ReleasePage(this, paged_space as *mut PagedSpaceBase, p);
            } else {
                __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_7444b(
                    &raw mut (*this).empty_new_space_pages_to_be_swept_,
                    p,
                );
            }
        }
    }

    pub unsafe fn ResetAndRelinkBlackAllocatedPage(this: *mut Self, space: *mut PagedSpace, page: *mut NormalPage) {
        let mut scope =
            __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_new_5e35f();
        let _scope = rt::guard(&raw mut scope);
        if BasePage::is_executable(page as *const BasePage) {
            __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::emplace_i8_array_ref::<19>(&raw mut scope, c"For writing flags.".as_ptr() as *const [i8; 19]);
        }
        NormalPage::ClearBlackAllocation(page);
        PagedSpaceBase::IncreaseAllocatedBytes(
            space as *mut PagedSpaceBase,
            BasePage::allocated_bytes(page as *const BasePage),
            page,
        );
        PagedSpaceBase::RelinkFreeListCategories(space as *mut PagedSpaceBase, page);
    }

    pub unsafe fn StartSweepSpace(this: *mut Self, space: *mut PagedSpace) {
        PagedSpaceBase::ClearAllocatorState(space as *mut PagedSpaceBase);
        let mut unused_page_present = false;
        let sweeper = Heap::sweeper((*this).heap_);
        // Loop needs to support deletion if live bytes == 0 for a page.
        let mut it = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
        while it.internal_op_ne_T_const_55b61(PagedSpaceBase::end(space as *mut PagedSpaceBase)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::internal_op_post_inc_i32_97e02(
                &raw mut it, 0
            ));
            if BasePage::is_evacuation_candidate(p as *const BasePage) {
                // Will be processed in Evacuate.
                continue;
            }
            // If the page is black, just reset the flag and don't add the page to the
            // sweeper.
            if BasePage::is_black_allocated(p as *const BasePage) {
                Self::ResetAndRelinkBlackAllocatedPage(this, space, p);
                continue;
            }
            // One unused page is kept, all further are released before sweeping them.
            if MutablePage::live_bytes(p as *const MutablePage) == 0 {
                if unused_page_present {
                    Self::ReleasePage(this, space as *mut PagedSpaceBase, p);
                    continue;
                }
                unused_page_present = true;
            }
            Sweeper::AddPage(sweeper, BaseSpace::identity(space as *const BaseSpace), p);
        }
        if FlagValues::sticky_mark_bits.to_bool() && BaseSpace::identity(space as *const BaseSpace) == OLD_SPACE {
            StickySpace::set_old_objects_size(
                space as *mut StickySpace,
                PagedSpaceBase::Size(space as *const PagedSpaceBase),
            );
        }
    }
}

pub unsafe fn ShouldDelayFreeingEmptyPages(space: *mut LargeObjectSpace) -> bool {
    // Delay releasing dead old large object pages until after pointer updating is
    // done because dead old space objects may have old-to-new slots (which
    // were possibly later overriden with old-to-old references) that are
    // pointing to these pages and will need to be updated.
    if BaseSpace::identity(space as *const BaseSpace) == LO_SPACE {
        return true;
    }
    // Old-to-new slots may also point to shared spaces. Delay releasing so that
    // updating slots in dead old objects can access the dead shared objects.
    if BaseSpace::identity(space as *const BaseSpace) == SHARED_LO_SPACE {
        return true;
    }
    false
}

impl MarkCompactCollector {
    pub unsafe fn SweepLargeSpace(this: *mut Self, space: *mut LargeObjectSpace) {
        let mut surviving_object_size: usize = 0;
        let delay_freeing = ShouldDelayFreeingEmptyPages(space);
        let add_to_pool =
            (*v8_flags.p()).large_page_pool.to_bool() && BaseSpace::identity(space as *const BaseSpace) == NEW_LO_SPACE;
        let free_mode: MemoryAllocator_FreeMode = if add_to_pool {
            // We don't need to delay freeing for pages that we can pool. The allocator
            // doesn't support `kPool` for large pages, so we choose `kDelayThenPool`.
            memory_allocator_free_mode::kDelayThenPool
        } else if delay_freeing {
            memory_allocator_free_mode::kDelayThenRelease
        } else {
            memory_allocator_free_mode::kImmediately
        };
        let mut it = LargeObjectSpace::begin(space);
        while it.internal_op_ne_T_const_55b61(LargeObjectSpace::end(space)) {
            let current = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&mut PageIteratorImpl::<
                LargePage,
                *mut LargePage,
            >::internal_op_post_inc_i32_b3744(
                &raw mut it, 0
            ));
            let object = LargePage::GetObject(current);
            if !(*(*this).marking_state_).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(object) {
                // Object is dead and page can be released.
                ((**(space as *const *const LargeObjectSpace_vtable)).RemovePage)(space, current);
                MemoryAllocator::Free(Heap::memory_allocator((*this).heap_), free_mode, current as *mut MutablePage);
                continue;
            }
            if !FlagValues::sticky_mark_bits.to_bool() {
                MarkBit::Clear(&mut MarkBit::From(Heap::isolate((*this).heap_), object));
                MutablePage::SetLiveBytes(current as *mut MutablePage, 0);
            }
            MarkingProgressTracker::ResetIfEnabled(MutablePage::marking_progress_tracker(current as *mut MutablePage));
            surviving_object_size = surviving_object_size.wrapping_add(HeapObject::Size(object.op_arrow()) as usize);
        }
        LargeObjectSpace::set_objects_size(space, surviving_object_size);
    }

    /// Starts sweeping of spaces by contributing on the main thread and setting
    /// up other pages for sweeping. Does not start sweeper tasks.
    pub unsafe fn Sweep(this: *mut Self) {
        Sweeper::InitializeMajorSweeping((*this).sweeper_);
        let _gc_tracer_scope52 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), GCTracer_Scope::MC_SWEEP, thread_kind::kMain));
        {
            let _sweep_scope = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_LO,
                thread_kind::kMain,
            ));
            Self::SweepLargeSpace(this, Heap::lo_space((*this).heap_) as *mut LargeObjectSpace);
        }
        {
            let _sweep_scope_2 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_CODE_LO,
                thread_kind::kMain,
            ));
            Self::SweepLargeSpace(this, Heap::code_lo_space((*this).heap_) as *mut LargeObjectSpace);
        }
        if !Heap::shared_space((*this).heap_).is_null() {
            let _sweep_scope_3 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_SHARED_LO,
                thread_kind::kMain,
            ));
            Self::SweepLargeSpace(this, Heap::shared_lo_space((*this).heap_) as *mut LargeObjectSpace);
        }
        {
            let _sweep_scope_4 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_OLD,
                thread_kind::kMain,
            ));
            Self::StartSweepSpace(this, Heap::old_space((*this).heap_) as *mut PagedSpace);
        }
        {
            let _sweep_scope_5 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_CODE,
                thread_kind::kMain,
            ));
            Self::StartSweepSpace(this, Heap::code_space((*this).heap_) as *mut PagedSpace);
        }
        if !Heap::shared_space((*this).heap_).is_null() {
            let _sweep_scope_6 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_SHARED,
                thread_kind::kMain,
            ));
            Self::StartSweepSpace(this, Heap::shared_space((*this).heap_) as *mut PagedSpace);
        }
        {
            let _sweep_scope_7 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_TRUSTED,
                thread_kind::kMain,
            ));
            Self::StartSweepSpace(this, Heap::trusted_space((*this).heap_) as *mut PagedSpace);
        }
        if !Heap::shared_trusted_space((*this).heap_).is_null() {
            let _sweep_scope_8 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_SHARED,
                thread_kind::kMain,
            ));
            Self::StartSweepSpace(this, Heap::shared_trusted_space((*this).heap_) as *mut PagedSpace);
        }
        {
            let _sweep_scope_9 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_TRUSTED_LO,
                thread_kind::kMain,
            ));
            Self::SweepLargeSpace(this, Heap::trusted_lo_space((*this).heap_) as *mut LargeObjectSpace);
        }
        if (*v8_flags.p()).minor_ms.to_bool() && !Heap::new_space((*this).heap_).is_null() {
            let _sweep_scope_10 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP_NEW,
                thread_kind::kMain,
            ));
            Self::StartSweepNewSpace(this);
        }
        Sweeper::StartMajorSweeping((*this).sweeper_);
    }
}

impl RootMarkingVisitor {
    pub unsafe fn ctor(this: *mut Self, collector: *mut MarkCompactCollector) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const RootMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector_ = collector;
    }

    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    /// Keep this synced with `RootsReferencesExtractor::VisitRunningCode()`.
    pub unsafe fn VisitRunningCode(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        let istream_or_smi_zero = istream_or_smi_zero_slot.op_deref();
        let code = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
            code_slot.op_deref(),
            SourceLocation::CurrentIfDebug(),
        );
        // We must not remove deoptimization literals which may be needed in
        // order to successfully deoptimize.
        Code::IterateDeoptimizationLiterals(code.op_arrow(), this as *mut RootVisitor);
        if istream_or_smi_zero.base.op_ne::<1>(Smi::zero().base) {
            let istream = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<InstructionStream>(
                istream_or_smi_zero,
                SourceLocation::CurrentIfDebug(),
            );
            let page = BasePage::FromHeapObject_Isolate_ptr(
                Heap::isolate(MarkCompactCollector::heap((*this).collector_)),
                istream.base,
            );
            if BasePage::is_evacuation_candidate(page) {
                MarkCompactCollector::ReportAbortedEvacuationCandidateDueToRunningCode(
                    (*this).collector_,
                    SbxCast_NormalPage_BasePage(page, SourceLocation::CurrentIfDebug()),
                );
            }
            Self::VisitRootPointer(this, root::kStackRoots, std::ptr::null::<i8>(), istream_or_smi_zero_slot);
        }
        Self::VisitRootPointer(this, root::kStackRoots, std::ptr::null::<i8>(), code_slot);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor {
    pub base: RootVisitor,
    pub collector_: *mut MarkCompactCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut RootMarkingVisitor),
    pub delete: unsafe fn(*mut RootMarkingVisitor),
    pub VisitRootPointers: unsafe fn(*mut RootMarkingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RootMarkingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RootMarkingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RootMarkingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut RootMarkingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RootMarkingVisitor) -> GarbageCollector,
}

impl rt::Destroy for RootMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RootMarkingVisitor) { RootMarkingVisitor::dtor(this) }
}

pub static RootMarkingVisitor_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootMarkingVisitor_vtable {
            destroy: RootMarkingVisitor::dtor,
            delete: |p0| unsafe {
                RootMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootMarkingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootMarkingVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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
                RootMarkingVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

/// Collector for young and old generation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector {
    pub heap_: *mut Heap,
    pub mutex_: Mutex,
    pub page_parallel_job_semaphore_: Semaphore,
    pub uses_shared_heap_: bool,
    pub is_shared_space_isolate_: bool,
    /// True if we are collecting slots to perform evacuation from evacuation
    /// candidates.
    pub compacting_: bool,
    pub black_allocation_: bool,
    pub have_code_to_deoptimize_: bool,
    pub parallel_marking_: bool,
    pub marking_worklists_: MarkingWorklists,
    pub local_marking_worklists_: __Cr_unique_ptr_Local_3566e,
    pub weak_objects_: WeakObjects,
    pub marking_visitor_: unique_ptr_MainMarkingVisitor,
    pub local_weak_objects_: __Cr_unique_ptr_Local_e0e41,
    pub native_context_inferrer_: NativeContextInferrer,
    pub native_context_stats_: NativeContextStats,
    /// Candidates for pages that should be evacuated.
    pub evacuation_candidates_: __Cr_vector_NormalPage_ptr_f8e8a,
    /// Pages that are actually processed during evacuation.
    pub old_space_evacuation_pages_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub new_space_evacuation_pages_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub aborted_evacuation_candidates_due_to_oom_: vector_pair_usize_NormalPage_ptr,
    pub aborted_evacuation_candidates_due_to_flags_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub promoted_large_pages_: vector_LargePage_ptr,
    pub aborted_evacuation_candidates_due_to_running_code_: flat_hash_set_NormalPage_ptr_31cc,
    /// Map which stores ephemeron pairs for the linear-time algorithm.
    pub key_to_values_: flat_hash_map_3705,
    pub marking_state_: *mut MarkingState,
    pub non_atomic_marking_state_: *mut NonAtomicMarkingState,
    pub sweeper_: *mut Sweeper,
    /// Counts the number of major mark-compact collections. The counter is
    /// incremented right after marking. This is used for:
    /// - marking descriptor arrays. See NumberOfMarkedDescriptors. Only the lower
    ///   two bits are used, so it is okay if this counter overflows and wraps
    ///   around.
    pub epoch_: u32,
    /// Bytecode flushing is disabled when the code coverage mode is changed. Since
    /// that can happen while a GC is happening and we need the
    /// code_flush_mode_ to remain the same through out a GC, we record this at
    /// the start of each GC.
    pub code_flush_mode_: EnumSet<i32, i32>,
    pub empty_new_space_pages_to_be_swept_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub use_background_threads_in_cycle_: bool,
    pub in_conservative_stack_scanning_: bool,
}

pub type MarkCompactCollector_StartCompactionMode = i32;
pub mod mark_compact_collector_start_compaction_mode {
    pub const kIncremental: i32 = 0;
    pub const kAtomic: i32 = 1;
}

pub type MarkCompactCollector_CallOrigin = i32;
pub mod mark_compact_collector_call_origin {
    pub const kIncrementalMarkingStep: i32 = 0;
    pub const kAtomicGC: i32 = 1;
}

pub type MarkCompactCollector_EphemeronResult = i32;
pub mod mark_compact_collector_ephemeron_result {
    /// Both key and value are still unmarked.
    pub const kUnresolved: i32 = 0;
    /// Value got marked because key was already marked.
    pub const kMarkedValue: i32 = 1;
    /// Value is already marked or always live in this GC.
    pub const kResolved: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_RecordRelocSlotInfo {
    pub page_metadata: *mut MutablePage,
    pub slot_type: SlotType,
    pub offset: u32,
}

impl MarkCompactCollector {
    #[inline]
    pub unsafe fn epoch(this: *const Self) -> u32 { (*this).epoch_ }

    #[inline]
    pub unsafe fn code_flush_mode(this: *const Self) -> EnumSet<i32, i32> { (*this).code_flush_mode_ }

    #[inline]
    pub unsafe fn marking_worklists(this: *mut Self) -> *mut MarkingWorklists { &raw mut (*this).marking_worklists_ }

    #[inline]
    pub unsafe fn local_marking_worklists(this: *const Self) -> *mut MarkingWorklists_Local {
        (*this).local_marking_worklists_.get()
    }

    #[inline]
    pub unsafe fn weak_objects(this: *mut Self) -> *mut WeakObjects { &raw mut (*this).weak_objects_ }

    #[inline]
    pub unsafe fn local_weak_objects(this: *mut Self) -> *mut WeakObjects_Local { (*this).local_weak_objects_.get() }

    #[inline]
    pub unsafe fn UseBackgroundThreadsInCycle(this: *const Self) -> bool { (*this).use_background_threads_in_cycle_ }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap_ }

    #[inline]
    pub unsafe fn heap_const(this: *const Self) -> *const Heap { (*this).heap_ }
}
