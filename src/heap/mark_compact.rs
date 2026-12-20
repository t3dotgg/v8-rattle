// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mark-compact-inl.h, src/heap/mark-compact.cc, src/heap/mark-compact.h

use crate::builtin_definitions::builtin;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_internal::{KB, MB, kNullAddress};
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, Platform_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_49a0;
use crate::lib::__atomic::atomic::{
    __atomic_base_i32_0, __atomic_base_i32_1, __atomic_base_u32_0, __atomic_base_usize_0, __atomic_base_usize_1,
    atomic_i32, atomic_usize,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__memory::shared_ptr::shared_ptr_IncrementalMarkingSchedule;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__tuple::ignore::ignore_;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_1184b, __Cr_source_location___impl_value_17b7d,
    __Cr_source_location___impl_value_7c60e, source_location,
};
use crate::lib::sstream::stringstream;
use crate::src::base::enum_set::{EnumSet_CodeFlushMode, EnumSet_SkipRoot};
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{SmallVector_ParallelItem_ptr_4, SmallVector_Tagged_HeapObject_1};
use crate::src::base::strong_alias::{
    ClearFreedMemoryMode, JSDispatchHandle, SafeHeapObjectSize, op_eq_JSDispatchHandle_ref,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::AllowDeoptimization;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    AllocationSpace, CODE_SPACE, GarbageCollector, LO_SPACE, NEW_LO_SPACE, NEW_SPACE, OLD_SPACE, PtrComprCageBase,
    SHARED_LO_SPACE, SHARED_SPACE, TRUSTED_SPACE, ToString_AllocationSpace, TrustedPointerMode, code_flush_mode,
    compaction_space_kind, garbage_collector, kAcquireLoad, kNullJSDispatchHandle, kRelaxedLoad, kRelaxedStore,
    kReleaseStore, kZapValue, thread_kind,
};
use crate::src::copies::base::flags::Flags_GarbageCollectionFlagValues_u8;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__algorithm::copy_if::copy_if_PageIterator_39a8;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_06830, __Cr_function_fn_667c0};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_NormalPage_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Local_3566e, __Cr_unique_ptr_Local_e0e41, make_unique_10e4,
    make_unique_5c65, make_unique_6997, make_unique_854c, make_unique_Evacuator_Heap_ptr_ref_0,
    make_unique_Local_WeakObjects_ptr_0, make_unique_Local_da1e, make_unique_ParallelItem_18c2, make_unique_dce4,
    make_unique_fa98, unique_ptr_JobHandle, unique_ptr_MainMarkingVisitor, unique_ptr_ObjectIterator,
    unique_ptr_ParallelClearingJob, unique_ptr_ParallelItem, unique_ptr_UpdatingItem,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_function_fn_d5052, optional_AllocationType, optional_DisallowSandboxAccess, optional_MutexGuard,
    optional_ProfilingMigrationObserver, optional_RandomNumberGenerator, optional_RwxMemoryWriteScope,
    optional_WorklistTarget, optional_f64,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_make_pair_usize_ref_usize_ref_usize_ref_usize_ref_525_b3765, get_0_4e2f, get_1_d657,
    make_pair_usize_NormalPage_ptr_ref, make_pair_usize_ref_NormalPage_ptr_ref, pair_ParallelWorkItem_MutablePage_ptr,
    pair_usize_NormalPage_ptr,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_NormalPage_ptr_f8e8a, vector_Handle_NativeContext, vector_LargePage_ptr, vector_MigrationObserver_ptr,
    vector_ParallelItem_ptr, vector_Tagged_WeakArrayList, vector_b750, vector_pair_usize_NormalPage_ptr,
    vector_unique_ptr_Evacuator, vector_unique_ptr_ParallelItem, vector_unique_ptr_UpdatingItem,
};
use crate::src::copies::lib::tuple::{tie_const___ignore_type_usize, tuple___ignore_type_ref_usize_ref};
use crate::src::copies::lib::unordered_map::unordered_map_5a3f;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_d8b2;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_c689b, container_internal_op_ne_iterator_ref_iterator_ref_ceb67,
    raw_hash_set_3740, raw_hash_set_3740_iterator, raw_hash_set_FlatHashSetPolicy_NormalPage_ptr,
    raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator,
};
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
use crate::src::heap::base::basic_slot_set::{BasicSlotSet_4, KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult};
use crate::src::heap::base::worklist::{
    Worklist_DispatchHandleAndCode_64_Local, Worklist_Ephemeron_64, Worklist_Ephemeron_64_Local,
    Worklist_HeapObjectAndCode_64_Local, Worklist_HeapObjectAndSlot_64_Local,
    Worklist_Tagged_EphemeronHashTable_64_Local, Worklist_Tagged_JSFunction_64_Local,
    Worklist_Tagged_JSWeakRef_64_Local, Worklist_Tagged_SharedFunctionInfo_64_Local,
    Worklist_Tagged_TransitionArray_64_Local, Worklist_Tagged_WeakCell_64_Local,
    Worklist_TrustedObjectAndSlot_64_Local,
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
use crate::src::heap::heap_visitor::{
    HeapVisitor_MainMarkingVisitor, HeapVisitor_RecordMigratedSlotVisitor, HeapVisitor_SharedHeapObjectVisitor,
};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, LargeObjectSpace_vtable, NewLargeObjectSpace, OldLargeObjectSpace,
    SharedLargeObjectSpace, SharedTrustedLargeObjectSpace, TrustedLargeObjectSpace,
};
use crate::src::heap::live_object_range::{LiveObjectRange_0, LiveObjectRange_0_iterator};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_sweep_utilities::{ExternalStringTableCleanerVisitor, IsCppHeapMarkingFinished};
use crate::src::heap::marking::{
    MarkBit, MarkingBitmap, MarkingHelper, MarkingHelper_WorklistTarget, marking_helper_liveness_mode,
    marking_helper_worklist_target,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase_MarkingState_0, NonAtomicMarkingState};
use crate::src::heap::marking_visitor::{FullMarkingVisitorBase_MainMarkingVisitor, MarkingVisitorBase_MainMarkingVisitor};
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
use crate::src::heap::remembered_set::{
    RememberedSet_0, RememberedSet_1, RememberedSet_2, RememberedSet_3, RememberedSet_4, RememberedSet_5,
    RememberedSet_6, UpdateTypedSlotHelper,
};
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::src::heap::slot_set::{SlotType, slot_type};
use crate::src::heap::spaces::{LargePageIterator, MemoryChunkIterator, ObjectIterator_vtable, PageIterator, Space};
use crate::src::heap::sweeper::Sweeper;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlot, TrustedObjectAndSlot, WeakObjects,
    WeakObjects_Local,
};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapBlock};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::Logger;
use crate::src::logging::tracing_flags::{TracingFlags, TracingFlags_gc_stats};
use crate::src::objects::casting::{
    Cast_ExternalString_HeapObject_Tagged, Cast_HeapObject_218a, Cast_HeapObject_Object_Tagged,
    Cast_Map_HeapObject_Tagged, Cast_Map_Object_Tagged, Cast_String__HeapObject_Tagged, Cast_String__Object_Tagged,
    Cast_ThinString_HeapObject_Tagged, Cast_ecb3, Is_BytecodeArray_HeapObject, SbxCast_LargePage_MutablePage,
    SbxCast_MutablePage_BasePage, SbxCast_NormalPage_BasePage, SbxCast_NormalPage_MutablePage,
    SbxCast_UncompiledData_d888, SbxCast_const_MutablePage_const_BasePage, TrustedCast_BytecodeArray_HeapObject_Tagged,
    TrustedCast_Code_HeapObject_Tagged, TrustedCast_Code_Object_Tagged, TrustedCast_InstructionStream_Object_Tagged,
    TrustedCast_UncompiledData_HeapObject_Tagged, TrustedCast_cd9e, TrustedCast_d4f4,
    UncheckedCast_InstructionStream_Object, UncheckedCast_TrustedObject_Object,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    OffHeapObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTableBase, HashTable_0777, ObjectHashTableBase_9f5f};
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
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC, UPDATE_WRITE_BARRIER};
use crate::src::objects::objects_body_descriptors::InstructionStream_BodyDescriptor;
use crate::src::objects::property_details::kInvalidEnumCacheSentinel;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, UncompiledData, UncompiledDataWithoutPreparseData};
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, MemsetTagged_CompressedObjectSlot,
    SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8,
    SlotBase_OffHeapObjectSlot_u32_4, TrustedPointerSlot, WriteProtectedSlot_CompressedObjectSlot,
    WriteProtectedSlot_ProtectedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, String_, ThinString};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, Tagged_Code, Tagged_DescriptorArray, Tagged_EphemeronHashTable, Tagged_ExposedTrustedObject,
    Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_InstructionStream, Tagged_JSFunction, Tagged_JSWeakRef,
    Tagged_Map, Tagged_MaybeObject, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_String_, Tagged_TransitionArray,
    Tagged_TrustedObject, Tagged_WeakCell, Tagged_af7b,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::visitors::{
    ClientObjectVisitor, ClientRootVisitor, ObjectVisitor, ObjectVisitorWithCageBases, Root, RootVisitor,
    RootVisitor_vtable, VisitorSynchronization_SyncTag, root,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::compactible_external_entity_table::{
    CompactibleExternalEntityTable_126c_Space, CompactibleExternalEntityTable_d881_Space,
};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTable_cae5_Space;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_Space};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::sandbox::segmented_table::SegmentedTable_b8f1;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::kBytecodeArrayTrustedPointerTag;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::{PrintF, PrintIsolate, TimedScope};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_3705;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_NormalPage_ptr_31cc;
use std::mem::offset_of;

impl MarkCompactCollector {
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
            } else if BasePage::owner_identity(page as *const BasePage) as i32 == NEW_SPACE as i32 {
                if !BasePage::is_quarantined(page as *const BasePage) {
                    BasePage::set_is_quarantined(page as *mut BasePage, true);
                }
            }
        }
    }

    // static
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
    pub unsafe fn RecordSlot_InstructionStreamSlot_0_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: InstructionStreamSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_InstructionStreamSlot_0(host_chunk, slot, value);
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_ProtectedPointerSlot_0_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
        value: Tagged_HeapObject,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        if (*host_chunk).ShouldSkipEvacuationSlotRecording() {
            return;
        }
        Self::RecordSlot_ProtectedPointerSlot_0(host_chunk, slot, value);
    }

    // static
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
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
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
            RememberedSet_1::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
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
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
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
            RememberedSet_1::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if BasePage::is_executable(value_page as *const BasePage) {
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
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
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_InstructionStreamSlot_0(
        host_chunk: *mut MemoryChunk,
        slot: InstructionStreamSlot,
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
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        }
    }

    #[inline(always)]
    pub unsafe fn RecordSlot_ProtectedPointerSlot_0(
        host_chunk: *mut MemoryChunk,
        slot: ProtectedPointerSlot,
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
            RememberedSet_4::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        } else if BasePage::is_trusted(host_page as *const BasePage)
            && BasePage::is_trusted(value_page as *const BasePage)
        {
            RememberedSet_5::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        } else if !BasePage::is_writable_shared(value_page as *const BasePage)
            || Isolate::is_shared_space_isolate(Heap::isolate(BasePage::heap(host_page as *const BasePage)))
        {
            RememberedSet_2::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot.base.base.address()));
        }
    }

    #[inline(always)]
    pub unsafe fn AddTransitionArray(this: *mut Self, array: Tagged_TransitionArray) {
        Worklist_Tagged_TransitionArray_64_Local::Push(
            &raw mut (*Self::local_weak_objects(this)).transition_arrays_local,
            array,
        );
    }

    // static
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
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    #[inline(always)]
    pub unsafe fn MarkObjectByPointer(this: *mut Self, root: Root, p: FullObjectSlot) {
        let object: Tagged_Object = p.op_deref();
        if !IsHeapObject(object) {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let target_worklist =
            MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector_), heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        MarkCompactCollector::MarkRootObject(
            (*this).collector_,
            root,
            heap_object,
            *optional_WorklistTarget::value(&raw const target_worklist),
        );
    }
}

pub unsafe fn NumberOfAvailableCores() -> i32 {
    if NumberOfAvailableCores_num_cores_guard.begin() {
        let this_1 = V8::GetCurrentPlatform();
        *NumberOfAvailableCores_num_cores.p() =
            ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1).wrapping_add(1);
        NumberOfAvailableCores_num_cores_guard.end();
    }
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

// This visitor is used for marking on the main thread. It is cheaper than
// the concurrent marking visitor because it does not snapshot JSObjects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainMarkingVisitor {
    pub base: FullMarkingVisitorBase_MainMarkingVisitor,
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

pub static MainMarkingVisitor_VTABLE: rt::Const<(rt::VTable<MainMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MainMarkingVisitor_vtable {
            destroy: MainMarkingVisitor::dtor,
            delete: |p0| unsafe {
                MainMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitPointers(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitInstructionStreamPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitCustomWeakPointers(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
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
                MarkingVisitorBase_MainMarkingVisitor::VisitCodeTarget(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitEmbeddedPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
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
                MarkingVisitorBase_MainMarkingVisitor::VisitExternalPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitCppHeapPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitTrustedPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                )
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitProtectedPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitTrustedPointerTableEntry(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                MarkingVisitorBase_MainMarkingVisitor::VisitMapPointer(
                    p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl MainMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FullMarkingVisitorBase_MainMarkingVisitor::dtor(this as *mut FullMarkingVisitorBase_MainMarkingVisitor);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet_CodeFlushMode,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        FullMarkingVisitorBase_MainMarkingVisitor::ctor(
            this as *mut FullMarkingVisitorBase_MainMarkingVisitor,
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
    pub unsafe fn RecordSlot_InstructionStreamSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: InstructionStreamSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_InstructionStreamSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_ProtectedPointerSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_ProtectedPointerSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordRelocSlot(
        this: *mut Self,
        host: Tagged_InstructionStream,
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
        (*this).local_marking_worklists_ = __Cr_unique_ptr_Local_3566e::new_default_delete_Local_0();
        WeakObjects::ctor(&raw mut (*this).weak_objects_);
        (*this).marking_visitor_ = unique_ptr_MainMarkingVisitor::new_a242();
        (*this).local_weak_objects_ = __Cr_unique_ptr_Local_e0e41::new_default_delete_Local_0();
        (*this).native_context_stats_ = NativeContextStats::new();
        (*this).evacuation_candidates_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).old_space_evacuation_pages_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).new_space_evacuation_pages_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).aborted_evacuation_candidates_due_to_oom_ = vector_pair_usize_NormalPage_ptr::new();
        (*this).aborted_evacuation_candidates_due_to_flags_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).promoted_large_pages_ = vector_LargePage_ptr::new();
        (*this).aborted_evacuation_candidates_due_to_running_code_ = flat_hash_set_NormalPage_ptr_31cc::new();
        (*this).key_to_values_ = flat_hash_map_3705::new();
        (*this).marking_state_ = Heap::marking_state((*this).heap_);
        (*this).non_atomic_marking_state_ = Heap::non_atomic_marking_state((*this).heap_);
        (*this).sweeper_ = Heap::sweeper((*this).heap_);
        (*this).epoch_ = 0;
        (*this).code_flush_mode_ = EnumSet_CodeFlushMode::new();
        (*this).empty_new_space_pages_to_be_swept_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).use_background_threads_in_cycle_ = false;
        (*this).in_conservative_stack_scanning_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_NormalPage_ptr_f8e8a::dtor(&raw mut (*this).empty_new_space_pages_to_be_swept_);
        flat_hash_map_3705::dtor(&raw mut (*this).key_to_values_);
        flat_hash_set_NormalPage_ptr_31cc::dtor(&raw mut (*this).aborted_evacuation_candidates_due_to_running_code_);
        vector_LargePage_ptr::dtor(&raw mut (*this).promoted_large_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::dtor(&raw mut (*this).aborted_evacuation_candidates_due_to_flags_);
        vector_pair_usize_NormalPage_ptr::dtor(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_);
        __Cr_vector_NormalPage_ptr_f8e8a::dtor(&raw mut (*this).new_space_evacuation_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::dtor(&raw mut (*this).old_space_evacuation_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::dtor(&raw mut (*this).evacuation_candidates_);
        NativeContextStats::dtor(&raw mut (*this).native_context_stats_);
        __Cr_unique_ptr_Local_e0e41::dtor(&raw mut (*this).local_weak_objects_);
        unique_ptr_MainMarkingVisitor::dtor(&raw mut (*this).marking_visitor_);
        WeakObjects::dtor(&raw mut (*this).weak_objects_);
        __Cr_unique_ptr_Local_3566e::dtor(&raw mut (*this).local_marking_worklists_);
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
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_NormalPage_ptr_ref_3f674(
            &raw mut (*this).evacuation_candidates_,
            &raw const p,
        );
    }
}

pub unsafe fn TraceFragmentation(space: *mut PagedSpace) {
    let number_of_pages = PagedSpaceBase::CountTotalPages(space as *const PagedSpaceBase);
    let reserved = number_of_pages.wrapping_mul(PagedSpaceBase::AreaSize(space as *const PagedSpaceBase)) as isize;
    let free = (reserved as usize).wrapping_sub(Space::SizeOfObjects(space as *const Space)) as isize;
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

// Helper function to get the bytecode flushing mode based on the flags. This
// is required because it is not safe to access flags in concurrent marker.
pub unsafe fn GetCodeFlushMode(isolate: *mut Isolate) -> EnumSet_CodeFlushMode {
    if Isolate::disable_bytecode_flushing(isolate) {
        return EnumSet_CodeFlushMode::new();
    }
    let mut code_flush_mode = EnumSet_CodeFlushMode::new();
    if (*v8_flags.p()).flush_bytecode.to_bool() {
        EnumSet_CodeFlushMode::Add(&raw mut code_flush_mode, code_flush_mode::kFlushBytecode);
    }
    if (*v8_flags.p()).flush_baseline_code.to_bool() {
        EnumSet_CodeFlushMode::Add(&raw mut code_flush_mode, code_flush_mode::kFlushBaselineCode);
    }
    if (*v8_flags.p()).stress_flush_code.to_bool() {
        EnumSet_CodeFlushMode::Add(&raw mut code_flush_mode, code_flush_mode::kForceFlush);
    }
    if Heap::IsLastResortGC(Isolate::heap(isolate)) {
        EnumSet_CodeFlushMode::Add(&raw mut code_flush_mode, code_flush_mode::kForceFlush);
    }
    code_flush_mode
}

impl MarkCompactCollector {
    pub unsafe fn StartMarking(this: *mut Self, mut schedule: shared_ptr_IncrementalMarkingSchedule) {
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
        unordered_map_5a3f::clear(EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set((*this).heap_)));
        CompactibleExternalEntityTable_d881_Space::StartCompactingIfNeeded(Heap::young_external_pointer_space(
            (*this).heap_,
        )
            as *mut CompactibleExternalEntityTable_d881_Space);
        CompactibleExternalEntityTable_d881_Space::StartCompactingIfNeeded(Heap::old_external_pointer_space(
            (*this).heap_,
        )
            as *mut CompactibleExternalEntityTable_d881_Space);
        CompactibleExternalEntityTable_126c_Space::StartCompactingIfNeeded(
            Heap::cpp_heap_pointer_space((*this).heap_) as *mut CompactibleExternalEntityTable_126c_Space
        );
        if Isolate::owns_shareable_data(Heap::isolate((*this).heap_)) {
            CompactibleExternalEntityTable_d881_Space::StartCompactingIfNeeded(Isolate::shared_external_pointer_space(
                Heap::isolate((*this).heap_),
            )
                as *mut CompactibleExternalEntityTable_d881_Space);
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
                shared_ptr_IncrementalMarkingSchedule::__Cr_new_shared_ptr_IncrementalMarkingSchedule_ref_44552(
                    schedule,
                ),
                Flags_GarbageCollectionFlagValues_u8::new_GarbageCollectionFlagValues(CppHeap::kNoFlags),
            );
        }
        let mut contexts = rt::room!(vector_usize);
        MemoryMeasurement::StartProcessing(&raw mut contexts, Heap::memory_measurement((*this).heap_));
        let _contexts = rt::guard(&raw mut contexts);
        if (*v8_flags.p()).stress_per_context_marking_worklist.to_bool() {
            vector_usize::__Cr_clear_4188d(&raw mut contexts);
            let _handle_scope = rt::scoped(HandleScope::new(Heap::isolate((*this).heap_)));
            {
                let mut range_1 = rt::room!(vector_Handle_NativeContext);
                Heap::FindAllNativeContexts(&raw mut range_1, (*this).heap_);
                let ___range3 = rt::guard(&raw mut range_1);
                for context in rt::values(
                    vector_Handle_NativeContext::begin(&raw mut range_1).__i_,
                    vector_Handle_NativeContext::end(&raw mut range_1).__i_,
                ) {
                    vector_usize::__Cr_push_back_usize_ref_dc848(
                        &raw mut contexts,
                        &mut HeapObject::ptr(&raw const (*context.op_arrow().op_arrow()).base.base),
                    );
                }
            }
        }
        GCTracer::NotifyMarkingStart(Heap::tracer((*this).heap_));
        (*this).code_flush_mode_ = GetCodeFlushMode(Heap::isolate((*this).heap_));
        MarkingWorklists::CreateContextWorklists(&raw mut (*this).marking_worklists_, &raw const contexts);
        __Cr_unique_ptr_Local_3566e::op_assign(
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
        __Cr_unique_ptr_Local_e0e41::op_assign(
            &raw mut (*this).local_weak_objects_,
            &mut rt::scoped(make_unique_Local_WeakObjects_ptr_0(Self::weak_objects(this))).0,
        );
        unique_ptr_MainMarkingVisitor::op_assign(
            &raw mut (*this).marking_visitor_,
            &mut rt::scoped(make_unique_dce4(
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
            let force_background_threads: bool = (*v8_flags.p()).parallel_pause_for_gc_in_background.to_bool()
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

    pub unsafe fn CollectGarbage(this: *mut Self) {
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
        let kTargetFragmentationPercentForReduceMemory: i32 =
            (*v8_flags.p()).compaction_target_fragmentation_percent_for_reduce_memory.to_i32();
        let kMaxEvacuatedBytesForReduceMemory =
            (*v8_flags.p()).compaction_max_evacuated_bytes_mb_for_reduce_memory.to_i32().wrapping_mul(MB) as usize;
        let kTargetFragmentationPercentForOptimizeMemory: i32 =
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
            if estimated_compaction_speed.base.base.base.base.base.has_value() {
                // Estimate the target fragmentation based on traced compaction speed
                // and a goal for a single page.
                let estimated_ms_per_area: f64 =
                    1.0 + area_size as f64 / *optional_f64::op_deref_const(&raw const estimated_compaction_speed);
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
        let in_standard_path: bool = !((*v8_flags.p()).manual_evacuation_candidates_selection.to_bool()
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
        vector_pair_usize_NormalPage_ptr::reserve(&raw mut pages, number_of_pages as usize);
        let range_1: *mut PagedSpace = space;
        let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
        while begin_1.op_ne(end_1) {
            'next: {
                let p = PageIterator::op_deref(&raw mut begin_1);
                if BasePage::never_evacuate(p as *const BasePage) || !BasePage::CanAllocateOnChunk(p as *const BasePage)
                {
                    break 'next;
                }
                if BasePage::is_pinned_for_testing(p as *const BasePage) {
                    break 'next;
                }
                rt::check!(
                    !BasePage::is_evacuation_candidate(p as *const BasePage),
                    V8_Fatal,
                    c"!p->is_evacuation_candidate()"
                );
                rt::check!(
                    MutablePage::slot_set_2_0(p as *mut MutablePage).is_null(),
                    V8_Fatal,
                    c"(p->slot_set<OLD_TO_OLD>()) == nullptr"
                );
                rt::check!(
                    MutablePage::typed_slot_set_2_0(p as *mut MutablePage).is_null(),
                    V8_Fatal,
                    c"(p->typed_slot_set<OLD_TO_OLD>()) == nullptr"
                );
                rt::check!(MutablePage::SweepingDone(p as *const MutablePage), V8_Fatal, c"p->SweepingDone()");
                if in_standard_path {
                    // Only the pages with at more than |free_bytes_threshold| free bytes are
                    // considered for evacuation.
                    if area_size.wrapping_sub(BasePage::allocated_bytes(p as *const BasePage)) >= free_bytes_threshold {
                        vector_pair_usize_NormalPage_ptr::push_back(
                            &raw mut pages,
                            &mut make_pair_usize_NormalPage_ptr_ref(BasePage::allocated_bytes(p as *const BasePage), p),
                        );
                    }
                } else {
                    vector_pair_usize_NormalPage_ptr::push_back(
                        &raw mut pages,
                        &mut make_pair_usize_NormalPage_ptr_ref(BasePage::allocated_bytes(p as *const BasePage), p),
                    );
                }
            }
            PageIterator::op_inc(&raw mut begin_1);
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
                let mut range_2 = rt::room!(vector_usize);
                RandomNumberGenerator::NextSample(
                    &raw mut range_2,
                    Isolate::fuzzer_rng(Heap::isolate((*this).heap_)),
                    vector_pair_usize_NormalPage_ptr::size(&raw const pages),
                    pages_to_mark_count,
                );
                let ___range4 = rt::guard(&raw mut range_2);
                for i in rt::values(
                    vector_usize::__Cr_begin_0d1a4(&raw mut range_2).__i_,
                    vector_usize::__Cr_end_cc3a1(&raw mut range_2).__i_,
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
            let estimated_released_pages: i32 = candidate_count.wrapping_sub(estimated_new_pages);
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
    pub unsafe fn call(this: *const Self, a: pair_usize_NormalPage_ptr, b: pair_usize_NormalPage_ptr) -> bool {
        a.first < b.first
    }
}

impl MarkCompactCollector {
    pub unsafe fn Prepare(this: *mut Self) {
        if !IncrementalMarking::IsMarking(Heap::incremental_marking((*this).heap_)) {
            Self::StartCompaction(this, mark_compact_collector_start_compaction_mode::kAtomic);
            Self::StartMarking(this, shared_ptr_IncrementalMarkingSchedule::new());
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

    pub unsafe fn FinishConcurrentMarking(this: *mut Self) {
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
    while it.op_ne(LargeObjectSpace::end(space as *mut LargeObjectSpace)) {
        let current = LargePageIterator::op_deref(&mut LargePageIterator::op_post_inc(&raw mut it, 0));
        let object = LargePage::GetObject(current);
        let object_size = HeapObject::Size(object.op_arrow()) as usize;
        LargeObjectSpace::ShrinkPageToObjectSize(space as *mut LargeObjectSpace, current, object, object_size);
        surviving_object_size = surviving_object_size.wrapping_add(object_size);
    }
    LargeObjectSpace::set_objects_size(space as *mut LargeObjectSpace, surviving_object_size);
}

impl MarkCompactCollector {
    pub unsafe fn Finish(this: *mut Self) {
        {
            let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_SWEEP,
                thread_kind::kMain,
            ));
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
                __Cr_vector_NormalPage_ptr_f8e8a::clear(&raw mut (*this).empty_new_space_pages_to_be_swept_);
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
        unique_ptr_MainMarkingVisitor::reset(
            &raw mut (*this).marking_visitor_,
            std::ptr::null_mut::<MainMarkingVisitor>(),
        );
        __Cr_unique_ptr_Local_3566e::reset(
            &raw mut (*this).local_marking_worklists_,
            std::ptr::null_mut::<MarkingWorklists_Local>(),
        );
        MarkingWorklists::ReleaseContextWorklists(&raw mut (*this).marking_worklists_);
        NativeContextStats::Clear(&raw mut (*this).native_context_stats_);
        raw_hash_set_3740::clear(&raw mut (*this).key_to_values_.base.base);
        rt::check!(
            Worklist_Ephemeron_64::IsEmpty(&raw const (*this).weak_objects_.current_ephemerons),
            V8_Fatal,
            c"weak_objects_.current_ephemerons.IsEmpty()"
        );
        Worklist_Ephemeron_64_Local::Publish(&raw mut (*(*this).local_weak_objects_.op_arrow()).next_ephemerons_local);
        __Cr_unique_ptr_Local_e0e41::reset(
            &raw mut (*this).local_weak_objects_,
            std::ptr::null_mut::<WeakObjects_Local>(),
        );
        Worklist_Ephemeron_64::Clear(&raw mut (*this).weak_objects_.next_ephemerons);
        Sweeper::StartMajorSweeperTasks((*this).sweeper_);
        // Release delayed pages now that the pointer-update phase is done.
        MemoryAllocator::ReleaseDelayedPages(Heap::memory_allocator((*this).heap_));
        // Shrink pages if possible after processing and filtering slots.
        ShrinkPagesToObjectSizes((*this).heap_, Heap::lo_space((*this).heap_));
        if (*this).have_code_to_deoptimize_ {
            // Some code objects were marked for deoptimization during the GC.
            Deoptimizer::DeoptimizeMarkedCode(isolate);
            (*this).have_code_to_deoptimize_ = false;
        }
    }

    pub unsafe fn SweepArrayBufferExtensions(this: *mut Self) {
        ArrayBufferSweeper::RequestSweep(
            Heap::array_buffer_sweeper((*this).heap_),
            array_buffer_sweeper_sweeping_type::kFull,
            array_buffer_sweeper_treat_all_young_as_promoted::kYes,
        );
    }
}

// This visitor is used to visit the body of special objects held alive by
// other roots.
//
// It is currently used for
// - InstructionStream held alive by the top optimized frame. This code cannot
// be deoptimized and thus have to be kept alive in an isolate way, i.e., it
// should not keep alive other code objects reachable through the weak list but
// they should keep alive its embedded pointers (which would otherwise be
// dropped).
// - Prefix of the string table.
// - If V8_COMPRESS_POINTERS, client Isolates' waiter queue node
// ExternalPointer_t in shared Isolates.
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
            Self::MarkObject(
                this,
                p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(
                    this as *const ObjectVisitorWithCageBases,
                )),
            );
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
        Self::MarkObject(
            this,
            slot.base.load(ObjectVisitorWithCageBases::code_cage_base(this as *const ObjectVisitorWithCageBases)),
        );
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
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        Self::MarkObject(this, Tagged_Object::new_TaggedImpl_1_usize(target.base.base));
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        Self::MarkObject(this, Tagged_Object::new_TaggedImpl_1_usize(RelocInfo::target_object(rinfo).base));
    }

    #[inline]
    pub unsafe fn VisitJSDispatchTableEntry(this: *mut Self, host: Tagged_HeapObject, handle: JSDispatchHandle) {
        let jdt: *mut JSDispatchTable =
            Isolate::js_dispatch_table(Heap::isolate(MarkCompactCollector::heap((*this).collector_)));
        JSDispatchTable::Mark(jdt, handle);
        if !op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
            Self::MarkObject(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(JSDispatchTable::GetCode(jdt, handle).base.base),
            );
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
        if !target_worklist.to_bool() {
            return;
        }
        MarkCompactCollector::MarkObject(
            (*this).collector_,
            heap_object,
            *optional_WorklistTarget::value(&raw const target_worklist),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_SharedHeapObjectVisitor {
    pub base: HeapVisitor_SharedHeapObjectVisitor,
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
    pub unsafe fn dtor(this: *mut Self) {
        HeapVisitor_SharedHeapObjectVisitor::dtor(this as *mut HeapVisitor_SharedHeapObjectVisitor);
    }

    #[inline]
    pub unsafe fn new(collector: *mut MarkCompactCollector) -> Self {
        let mut this = Self {
            base: HeapVisitor_SharedHeapObjectVisitor::new(Heap::isolate((*collector).heap_)),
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
        let object: Tagged_MaybeObject =
            p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base));
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
            Self::CheckForSharedObject(
                this,
                host,
                CompressedObjectSlot::new_CompressedMaybeObjectSlot(p.base),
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
            Self::CheckForSharedObject(
                this,
                host,
                p,
                p.load_PtrComprCageBase(ObjectVisitorWithCageBases::cage_base(&raw const (*this).base.base)),
            );
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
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
            Self::VisitPointer_CompressedMaybeObjectSlot(this, host, p);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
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
        if !object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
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
        RememberedSet_3::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot.base.address()));
        if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector_), heap_object).to_bool() {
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
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        // Visit all HeapObject pointers in [start, end).
        let isolate = Heap::isolate((*this).heap_);
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            let o: Tagged_Object = p.base.load(PtrComprCageBase::new_Isolate_ptr(isolate));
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
            SlotBase_OffHeapObjectSlot_u32_4::op_inc(&raw mut p.base.base);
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
            let o: Tagged_Object = p.op_deref();
            if IsHeapObject(o) {
                let heap_object = Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug());
                if IsExternalString_Tagged_HeapObject(heap_object) {
                    let string = Cast_ExternalString_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
                    ExternalString::VisitExternalPointers(
                        string.op_arrow(),
                        &raw mut (*this).visitor as *mut ObjectVisitor,
                    );
                }
            }
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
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
        let handle: u32 = slot.Relaxed_LoadHandle();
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
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

// Implementation of WeakObjectRetainer for mark compact GCs. All marked objects
// are retained.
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
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_1_Tagged_HeapObject(host, slot, object);
    }
}

// Visitor that can handle all recording of slots. In additon to regular slots
// recording for MarkCompact this includes:
// - Full handling of old to shared pointers.
// - Handling of aborted pages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordMigratedSlotVisitor {
    pub base: HeapVisitor_RecordMigratedSlotVisitor,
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
    pub unsafe fn dtor(this: *mut Self) {
        HeapVisitor_RecordMigratedSlotVisitor::dtor(this as *mut HeapVisitor_RecordMigratedSlotVisitor);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: HeapVisitor_RecordMigratedSlotVisitor::new(Heap::isolate(heap)), heap_: heap };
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
            Tagged_MaybeObject::new_Object(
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
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut start.base);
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
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut start.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
        let code: Tagged_Object =
            slot.base.load(ObjectVisitorWithCageBases::code_cage_base(&raw const (*this).base.base));
        Self::RecordMigratedSlot(this, host.base, Tagged_MaybeObject::new_Object(code), slot.base.base.address());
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
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        Self::RecordRelocSlot(this, host, rinfo, target.base);
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let object = RelocInfo::target_object(rinfo);
        WriteBarrier::GenerationalForRelocInfo(host, rinfo, object);
        WriteBarrier::SharedForRelocInfo(host, rinfo, object);
        Self::RecordRelocSlot(this, host, rinfo, object);
    }

    // Entries that are skipped for recording.
    #[inline]
    pub unsafe fn VisitExternalReference(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {}

    #[inline]
    pub unsafe fn VisitInternalReference(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {}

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
    pub unsafe fn VisitProtectedPointer(this: *mut Self, host: Tagged_TrustedObject, slot: ProtectedPointerSlot) {
        Self::RecordMigratedSlot(
            this,
            host.base,
            Tagged_MaybeObject::new_Object(slot.base.load()),
            slot.base.base.address(),
        );
    }

    #[inline]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_TrustedObject,
        slot: ProtectedMaybeObjectSlot,
    ) {
        Self::RecordMigratedSlot(this, host.base, slot.base.load(), slot.base.base.address());
    }

    #[inline]
    pub unsafe fn RecordRelocSlot(
        this: *mut Self,
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
        if !MemoryChunk::IsEvacuationCandidate(value_chunk) {
            return;
        }
        let host_chunk = MemoryChunk::FromHeapObject_InstructionStream(host);
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, value);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        let mut opt_guard = optional_MutexGuard::new();
        let _opt_guard = rt::guard(&raw mut opt_guard);
        if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
            optional_MutexGuard::emplace_Mutex_ref_0(&raw mut opt_guard, MutablePage::mutex(info.page_metadata));
        }
        RememberedSet_2::InsertTyped(info.page_metadata, info.slot_type, info.offset);
    }

    #[inline]
    pub unsafe fn RecordMigratedSlot(this: *mut Self, host: Tagged_HeapObject, value: Tagged_MaybeObject, slot: usize) {
        if !value.base.IsStrongOrWeak() {
            return;
        }
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        let value_chunk = MemoryChunk::FromAddress(value.base.ptr());
        if HeapLayout::InYoungGeneration_Tagged_MaybeObject(value) {
            let host_page =
                SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(host_chunk), SourceLocation::CurrentIfDebug());
            RememberedSet_0::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot));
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
                RememberedSet_4::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot));
            } else if BasePage::is_trusted(value_page as *const BasePage)
                && BasePage::is_trusted(host_page as *const BasePage)
            {
                if BasePage::is_writable_shared(value_page as *const BasePage) {
                    RememberedSet_6::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot));
                } else {
                    RememberedSet_5::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot));
                }
            } else {
                RememberedSet_2::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot));
            }
            return;
        }
        let host_page = MemoryChunk::Metadata_Isolate_ptr(host_chunk, Heap::isolate((*this).heap_));
        let value_page =
            MemoryChunk::Metadata_Isolate_ptr(value_chunk, Heap::isolate((*this).heap_)) as *const BasePage;
        if BasePage::is_writable_shared(value_page) && !BasePage::is_writable_shared(host_page) {
            if BasePage::is_trusted(value_page) && BasePage::is_trusted(host_page) {
                RememberedSet_6::Insert_1(
                    SbxCast_MutablePage_BasePage(host_page, SourceLocation::CurrentIfDebug()),
                    MemoryChunk::Offset(host_chunk, slot),
                );
            } else {
                RememberedSet_3::Insert_1(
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
        if dest as i32 == CODE_SPACE as i32 {
            Logger::CodeMoveEvent(
                Isolate::logger(Heap::isolate((*this).base.heap_)),
                TrustedCast_d4f4(src, SourceLocation::CurrentIfDebug()),
                TrustedCast_d4f4(dst, SourceLocation::CurrentIfDebug()),
            );
        } else if dest as i32 == OLD_SPACE as i32 || dest as i32 == TRUSTED_SPACE as i32 {
            if Is_BytecodeArray_HeapObject(dst) {
                let bytecode_array = TrustedCast_BytecodeArray_HeapObject_Tagged(dst, SourceLocation::CurrentIfDebug());
                Logger::BytecodeMoveEvent(
                    Isolate::logger(Heap::isolate((*this).base.heap_)),
                    TrustedCast_BytecodeArray_HeapObject_Tagged(src, SourceLocation::CurrentIfDebug()),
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
    pub rng_: optional_RandomNumberGenerator,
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
        vector_MigrationObserver_ptr::dtor(&raw mut (*this).observers_);
        HeapObjectVisitor::dtor(this as *mut HeapObjectVisitor);
    }

    #[inline]
    pub unsafe fn AddObserver(this: *mut Self, observer: *mut MigrationObserver) {
        (*this).migration_function_ = Some(Self::RawMigrateObject_1_plain);
        vector_MigrationObserver_ptr::push_back(&raw mut (*this).observers_, &raw const observer);
    }
}

pub type EvacuateVisitorBase_MigrationMode = u32;
impl EvacuateVisitorBase {
    pub const kFast: EvacuateVisitorBase_MigrationMode = 0;
    pub const kObserved: EvacuateVisitorBase_MigrationMode = 1;

    #[inline]
    pub unsafe fn RawMigrateObject_0(
        base: *mut Self,
        dst: Tagged_HeapObject,
        src: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        dest: AllocationSpace,
    ) {
        let size = *SafeHeapObjectSize::base_value_34c69(&raw mut object_size);
        let dst_addr: usize = dst.address();
        let src_addr: usize = src.address();
        if dest as i32 != CODE_SPACE as i32 {
            Heap::CopyBlock(dst_addr, src_addr, object_size);
            if 0 != Self::kFast as i32 {
                Self::ExecuteMigrationObservers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor_RecordMigratedSlotVisitor::Visit(
                (*base).record_visitor_ as *mut HeapVisitor_RecordMigratedSlotVisitor,
                HeapObject::map(dst.op_arrow()),
                dst,
                size as i32,
            );
            HeapObject::set_map_word_forwarded(src.op_arrow(), dst, kRelaxedStore);
        } else {
            {
                let mut writable_allocation = rt::room!(WritableJitAllocation);
                ThreadIsolation::RegisterInstructionStreamAllocation(
                    &raw mut writable_allocation,
                    dst_addr,
                    size as usize,
                    false,
                );
                let _writable_allocation = rt::guard(&raw mut writable_allocation);
                WritableJitAllocation::CopyData(
                    &raw mut writable_allocation,
                    0,
                    src_addr as *mut u8,
                    InstructionStream::kHeaderSize as usize,
                );
                WritableJitAllocation::CopyCode(
                    &raw mut writable_allocation,
                    InstructionStream::kHeaderSize as usize,
                    src_addr.wrapping_add(InstructionStream::kHeaderSize as usize) as *mut u8,
                    size.wrapping_sub(InstructionStream::kHeaderSize) as usize,
                );
                let istream = TrustedCast_d4f4(dst, SourceLocation::CurrentIfDebug());
                InstructionStream::Relocate(
                    istream.op_arrow(),
                    &raw mut writable_allocation,
                    dst_addr.wrapping_sub(src_addr) as isize,
                );
            }
            if 0 != Self::kFast as i32 {
                Self::ExecuteMigrationObservers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor_RecordMigratedSlotVisitor::Visit(
                (*base).record_visitor_ as *mut HeapVisitor_RecordMigratedSlotVisitor,
                HeapObject::map(dst.op_arrow()),
                dst,
                size as i32,
            );
            let mut jit_allocation = rt::room!(WritableJitAllocation);
            WritableJitAllocation::ForInstructionStream(
                &raw mut jit_allocation,
                TrustedCast_d4f4(src, SourceLocation::CurrentIfDebug()),
            );
            let _jit_allocation = rt::guard(&raw mut jit_allocation);
            WritableJitAllocation::WriteHeaderSlot_MapWord_0(
                &raw mut jit_allocation,
                MapWord::FromForwardingAddress(src, dst),
            );
        }
    }

    pub unsafe fn RawMigrateObject_0_plain(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: AllocationSpace) {
        Self::RawMigrateObject_0(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn RawMigrateObject_1(
        base: *mut Self,
        dst: Tagged_HeapObject,
        src: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        dest: AllocationSpace,
    ) {
        let size = *SafeHeapObjectSize::base_value_34c69(&raw mut object_size);
        let dst_addr: usize = dst.address();
        let src_addr: usize = src.address();
        if dest as i32 != CODE_SPACE as i32 {
            Heap::CopyBlock(dst_addr, src_addr, object_size);
            if 1 != Self::kFast as i32 {
                Self::ExecuteMigrationObservers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor_RecordMigratedSlotVisitor::Visit(
                (*base).record_visitor_ as *mut HeapVisitor_RecordMigratedSlotVisitor,
                HeapObject::map(dst.op_arrow()),
                dst,
                size as i32,
            );
            HeapObject::set_map_word_forwarded(src.op_arrow(), dst, kRelaxedStore);
        } else {
            {
                let mut writable_allocation = rt::room!(WritableJitAllocation);
                ThreadIsolation::RegisterInstructionStreamAllocation(
                    &raw mut writable_allocation,
                    dst_addr,
                    size as usize,
                    false,
                );
                let _writable_allocation = rt::guard(&raw mut writable_allocation);
                WritableJitAllocation::CopyData(
                    &raw mut writable_allocation,
                    0,
                    src_addr as *mut u8,
                    InstructionStream::kHeaderSize as usize,
                );
                WritableJitAllocation::CopyCode(
                    &raw mut writable_allocation,
                    InstructionStream::kHeaderSize as usize,
                    src_addr.wrapping_add(InstructionStream::kHeaderSize as usize) as *mut u8,
                    size.wrapping_sub(InstructionStream::kHeaderSize) as usize,
                );
                let istream = TrustedCast_d4f4(dst, SourceLocation::CurrentIfDebug());
                InstructionStream::Relocate(
                    istream.op_arrow(),
                    &raw mut writable_allocation,
                    dst_addr.wrapping_sub(src_addr) as isize,
                );
            }
            if 1 != Self::kFast as i32 {
                Self::ExecuteMigrationObservers(base, dest, src, dst, size as i32);
            }
            // In case the object's map gets relocated during GC we load the old map
            // here. This is fine since they store the same content.
            HeapVisitor_RecordMigratedSlotVisitor::Visit(
                (*base).record_visitor_ as *mut HeapVisitor_RecordMigratedSlotVisitor,
                HeapObject::map(dst.op_arrow()),
                dst,
                size as i32,
            );
            let mut jit_allocation = rt::room!(WritableJitAllocation);
            WritableJitAllocation::ForInstructionStream(
                &raw mut jit_allocation,
                TrustedCast_d4f4(src, SourceLocation::CurrentIfDebug()),
            );
            let _jit_allocation = rt::guard(&raw mut jit_allocation);
            WritableJitAllocation::WriteHeaderSlot_MapWord_0(
                &raw mut jit_allocation,
                MapWord::FromForwardingAddress(src, dst),
            );
        }
    }

    pub unsafe fn RawMigrateObject_1_plain(p0: *mut Self, p1: usize, p2: usize, p3: u32, p4: AllocationSpace) {
        Self::RawMigrateObject_1(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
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
        (*this).rng_ = optional_RandomNumberGenerator::new();
        (*this).migration_function_ = Some(Self::RawMigrateObject_0_plain);
    }

    #[inline]
    pub unsafe fn TryEvacuateObject(
        this: *mut Self,
        target_space: AllocationSpace,
        object: Tagged_HeapObject,
        size: SafeHeapObjectSize,
        target_object: *mut Tagged_HeapObject,
    ) -> bool {
        // GCMole suppression: TryEvacuateObject runs inside GC compaction and
        // cannot trigger re-entrant GC.
        let map = HeapObject::map(object.op_arrow());
        let mut allocation = AllocationResult::new();
        if target_space as i32 == OLD_SPACE as i32 && Self::ShouldPromoteIntoSharedHeap(this, map) {
            let alignment = HeapObject::RequiredAlignment_AllocationSpace(SHARED_SPACE, map);
            allocation = EvacuationAllocator::Allocate((*this).local_allocator_, SHARED_SPACE, size, alignment);
        } else {
            let alignment = HeapObject::RequiredAlignment_AllocationSpace(target_space, map);
            allocation = EvacuationAllocator::Allocate((*this).local_allocator_, target_space, size, alignment);
        }
        if allocation.To_HeapObject(target_object) {
            Self::MigrateObject(this, *target_object, object, size, target_space);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn ShouldPromoteIntoSharedHeap(this: *mut Self, map: Tagged_Map) -> bool {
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
        size: SafeHeapObjectSize,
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
    pub unsafe fn Visit(this: *mut Self, object: Tagged_HeapObject, mut size: SafeHeapObjectSize) -> bool {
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
        (*this).promoted_size_ =
            (*this).promoted_size_.wrapping_add(*SafeHeapObjectSize::base_value_34c69(&raw mut size) as isize);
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
        if Map::visitor_id(map.op_arrow()) as i32 == kVisitThinString as i32 {
            let actual = ThinString::unchecked_actual(
                Cast_ThinString_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
            if MarkCompactCollector::IsOnEvacuationCandidate(Tagged_MaybeObject::new_HeapObject(actual)) {
                return false;
            }
            HeapObject::set_map_word_forwarded(object.op_arrow(), actual, kRelaxedStore);
            return true;
        }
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
    pub unsafe fn Visit(this: *mut Self, object: Tagged_HeapObject, mut size: SafeHeapObjectSize) -> bool {
        HeapVisitor_RecordMigratedSlotVisitor::Visit(
            (*this).record_visitor_ as *mut HeapVisitor_RecordMigratedSlotVisitor,
            HeapObject::map(object.op_arrow()),
            object,
            *SafeHeapObjectSize::base_value_34c69(&raw mut size) as i32,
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
    pub unsafe fn Visit(this: *mut Self, object: Tagged_HeapObject, size: SafeHeapObjectSize) -> bool {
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
    pub unsafe fn Visit(this: *mut Self, object: Tagged_HeapObject, mut size: SafeHeapObjectSize) -> bool {
        let mut visitor = RecordMigratedSlotVisitor::new((*this).heap_);
        let map = HeapObject::map(object.op_arrow());
        (*this).live_object_size_ =
            (*this).live_object_size_.wrapping_add(*SafeHeapObjectSize::base_value_34c69(&raw mut size) as usize);
        HeapVisitor_RecordMigratedSlotVisitor::Visit(
            &raw mut visitor.base,
            map,
            object,
            *SafeHeapObjectSize::base_value_34c69(&raw mut size) as i32,
        );
        true
    }

    #[inline]
    pub unsafe fn live_object_size(this: *const Self) -> usize { (*this).live_object_size_ }
}

impl MarkCompactCollector {
    // static
    pub unsafe fn IsUnmarkedHeapObject(heap: *mut Heap, p: FullObjectSlot) -> bool {
        let o: Tagged_Object = p.op_deref();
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

    // static
    pub unsafe fn IsUnmarkedSharedHeapObject(client_heap: *mut Heap, p: FullObjectSlot) -> bool {
        let o: Tagged_Object = p.op_deref();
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

    pub unsafe fn MarkRoots(this: *mut Self, root_visitor: *mut RootVisitor) {
        let isolate = Heap::isolate((*this).heap_);
        // Mark the heap roots including global variables, stack variables,
        // etc., and all objects reachable from them.
        Heap::IterateRoots(
            (*this).heap_,
            root_visitor,
            EnumSet_SkipRoot { bits_: 900 },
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
            EnumSet_SkipRoot { bits_: 896 },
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
            let range_1: *mut NewSpace = new_space;
            let mut begin_1: PageIterator = ((**(range_1 as *const *const NewSpace_vtable)).begin)(range_1);
            let end_1: PageIterator = ((**(range_1 as *const *const NewSpace_vtable)).end)(range_1);
            while begin_1.op_ne(end_1) {
                let mut page = PageIterator::op_deref(&raw mut begin_1);
                let mut range_2 = HeapObjectRange::new(page);
                let mut begin_2 = HeapObjectRange::begin(&raw mut range_2);
                let end_2 = HeapObjectRange::end(&raw mut range_2);
                while HeapObjectRange_iterator::op_ne(&raw const begin_2, end_2) {
                    let mut obj = HeapObjectRange_iterator::op_deref(&raw mut begin_2);
                    HeapVisitor_SharedHeapObjectVisitor::Visit(&raw mut visitor.base, obj);
                    HeapObjectRange_iterator::op_inc(&raw mut begin_2);
                }
                PageIterator::op_inc(&raw mut begin_1);
            }
        }
        if !Heap::new_lo_space(client_heap).is_null() {
            let this_1 = Heap::new_lo_space(client_heap) as *mut LargeObjectSpace;
            let mut iterator: unique_ptr_ObjectIterator = LargeObjectSpace::GetObjectIterator(this_1, client_heap);
            let _iterator = rt::guard(&raw mut iterator);
            let this_2 = iterator.op_arrow();
            let mut obj: Tagged_HeapObject = ((**(this_2 as *const *const ObjectIterator_vtable)).Next)(this_2);
            while !obj.is_null() {
                HeapVisitor_SharedHeapObjectVisitor::Visit(&raw mut visitor.base, obj);
                let this_3 = iterator.op_arrow();
                obj = ((**(this_3 as *const *const ObjectIterator_vtable)).Next)(this_3);
            }
        }
        // In the old generation we can simply use the OLD_TO_SHARED remembered set to
        // find all incoming pointers into the shared heap.
        let mut page_iterator = OldGenerationMemoryChunkIterator::new(client_heap);
        let mut page = OldGenerationMemoryChunkIterator::next(&raw mut page_iterator);
        while !page.is_null() {
            let slot_count =
                RememberedSet_3::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_f1778(
                    page,
                    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2018 { collector: this, cage_base },
                    BasicSlotSet_4::FREE_EMPTY_BUCKETS,
                );
            if slot_count == 0 {
                MutablePage::ReleaseSlotSet(page, OLD_TO_SHARED);
            }
            let typed_slot_count = RememberedSet_3::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_adc50(
                page,
                MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2044 { collector: this, client_heap },
            );
            if typed_slot_count == 0 {
                MutablePage::ReleaseTypedSlotSet(page, OLD_TO_SHARED);
            }
            let protected_slot_count =
                RememberedSet_6::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_118e0(
                    page,
                    MarkCompactCollector_MarkObjectsFromClientHeap_Lambda_2069 { collector: this },
                    BasicSlotSet_4::FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                MutablePage::ReleaseSlotSet(page, TRUSTED_TO_SHARED_TRUSTED);
            }
            page = OldGenerationMemoryChunkIterator::next(&raw mut page_iterator);
        }
        // All ExternalString resources are stored in the shared external pointer
        // table. Mark entries from client heaps.
        let shared_table: *mut ExternalPointerTable = Isolate::shared_external_pointer_table(client);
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
        let obj: Tagged_MaybeObject = slot.Relaxed_Load((*this).cage_base);
        let mut heap_object = Tagged_HeapObject::new();
        if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object)
            && HeapLayout::InWritableSharedSpace(heap_object)
        {
            // If the object points to the black allocated shared page, don't
            // mark the object, but still keep the slot.
            if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector), heap_object).to_bool() {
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
            if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector), heap_object).to_bool() {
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
        let protected_slot = ProtectedPointerSlot::new(slot.base.address());
        let obj = Tagged_MaybeObject::new_Object(protected_slot.base.Relaxed_Load());
        let mut heap_object = Tagged_HeapObject::new();
        if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object)
            && HeapLayout::InWritableSharedSpace(heap_object)
        {
            // If the object points to the black allocated shared page,
            // don't mark the object, but still keep the slot.
            if MarkingHelper::ShouldMarkObject(MarkCompactCollector::heap((*this).collector), heap_object).to_bool() {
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
            Worklist_Ephemeron_64::Merge(
                &raw mut (*(*this).this_).weak_objects_.current_ephemerons,
                &raw mut (*(*this).this_).weak_objects_.next_ephemerons,
            );
            ConcurrentMarking::set_another_ephemeron_iteration(Heap::concurrent_marking((*(*this).this_).heap_), false);
            another_ephemeron_iteration_main_thread = false;
            let mut ephemeron = Ephemeron::new();
            // Drain current_ephemerons and push ephemerons where key and value are
            // still unreachable into next_ephemerons.
            while Worklist_Ephemeron_64_Local::Pop(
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
            Worklist_Ephemeron_64_Local::Publish(
                &raw mut (*MarkCompactCollector::local_weak_objects((*this).this_)).next_ephemerons_local,
            );
            rt::check!(
                Worklist_Ephemeron_64_Local::IsLocalAndGlobalEmpty(
                    &raw const (*MarkCompactCollector::local_weak_objects((*this).this_)).current_ephemerons_local
                ),
                V8_Fatal,
                c"local_weak_objects() ->current_ephemerons_local.IsLocalAndGlobalEmpty()"
            );
            rt::check!(
                Worklist_Ephemeron_64_Local::IsLocalEmpty(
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
    pub unsafe fn ReachTransitiveClosureWithEmbedder_0(this: *mut Self) -> bool {
        let mut total_objects_processed: usize = 0;
        loop {
            Self::ProcessCppHeapWorklist(this);
            // Drain marking worklist and push discovered ephemerons into
            // next_ephemerons.
            let mut objects_processed: usize = 0;
            let mut t_2: pair_usize_usize = Self::ProcessMarkingWorklist_0(this, TimeDelta::Max(), usize::MAX);
            tuple___ignore_type_ref_usize_ref::op_assign_usize_usize_0(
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
            let mut t_2: pair_usize_usize = Self::ProcessMarkingWorklist_1(this, TimeDelta::Max(), usize::MAX);
            tuple___ignore_type_ref_usize_ref::op_assign_usize_usize_0(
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

    pub unsafe fn MarkTransitiveClosureLinear(this: *mut Self) {
        let _gc_tracer_scope9 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR,
            thread_kind::kMain,
        ));
        // Update visitor to directly add new ephemerons to key_to_values_.
        MarkingVisitorBase_MainMarkingVisitor::SetKeyToValues(
            (*this).marking_visitor_.op_arrow() as *mut MarkingVisitorBase_MainMarkingVisitor,
            &raw mut (*this).key_to_values_,
        );
        let mut ephemeron = Ephemeron::new();
        while Worklist_Ephemeron_64_Local::Pop(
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
        rt::check!(
            Worklist_Ephemeron_64_Local::IsLocalAndGlobalEmpty(
                &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
            ),
            V8_Fatal,
            c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        rt::check!(
            Worklist_Ephemeron_64_Local::IsLocalAndGlobalEmpty(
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

    pub unsafe fn ProcessCppHeapWorklist(this: *mut Self) {
        let _gc_tracer_scope10 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_MARK_EMBEDDER_TRACING,
            thread_kind::kMain,
        ));
        CppHeap::AdvanceMarking(
            CppHeap::From((*(*this).heap_).cpp_heap_),
            TimeDelta::Max(),
            optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(usize::MAX),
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
    ) -> pair_usize_usize {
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
            let visited_size = HeapVisitor_MainMarkingVisitor::Visit(
                (*this).marking_visitor_.op_arrow() as *mut HeapVisitor_MainMarkingVisitor,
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
        __Cr_make_pair_usize_ref_usize_ref_usize_ref_usize_ref_525_b3765(bytes_processed, objects_processed)
    }

    pub unsafe fn ProcessMarkingWorklist_1(
        this: *mut Self,
        max_duration: TimeDelta,
        max_bytes_to_process: usize,
    ) -> pair_usize_usize {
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
            rt::check!(!IsFreeSpaceOrFiller(object), V8_Fatal, c"!IsFreeSpaceOrFiller(object)");
            let it =
                raw_hash_set_3740::find_Tagged_HeapObject(&raw mut (*this).key_to_values_.base.base, &raw const object);
            if container_internal_op_ne_iterator_ref_iterator_ref_c689b(
                &raw const it,
                &raw_hash_set_3740::end(&raw mut (*this).key_to_values_.base.base),
            ) {
                let range_1: *mut SmallVector_Tagged_HeapObject_1 =
                    &raw mut (*raw_hash_set_3740_iterator::op_arrow(&raw const it)).second;
                for value in rt::values(
                    SmallVector_Tagged_HeapObject_1::begin(range_1),
                    SmallVector_Tagged_HeapObject_1::end(range_1),
                ) {
                    let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
                    if target_worklist.to_bool() {
                        Self::MarkObject(this, value, *optional_WorklistTarget::value(&raw const target_worklist));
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
            let visited_size = HeapVisitor_MainMarkingVisitor::Visit(
                (*this).marking_visitor_.op_arrow() as *mut HeapVisitor_MainMarkingVisitor,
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
        __Cr_make_pair_usize_ref_usize_ref_usize_ref_usize_ref_525_b3765(bytes_processed, objects_processed)
    }

    pub unsafe fn ProcessEphemeron(this: *mut Self, key: Tagged_HeapObject, value: Tagged_HeapObject) -> bool {
        let result = Self::ApplyEphemeronSemantics(this, key, value);
        if result == mark_compact_collector_ephemeron_result::kUnresolved {
            Worklist_Ephemeron_64_Local::Push(
                &raw mut (*Self::local_weak_objects(this)).next_ephemerons_local,
                Ephemeron { key, value },
            );
            return true;
        }
        result == mark_compact_collector_ephemeron_result::kMarkedValue
    }

    pub unsafe fn ApplyEphemeronSemantics(
        this: *mut Self,
        key: Tagged_HeapObject,
        value: Tagged_HeapObject,
    ) -> MarkCompactCollector_EphemeronResult {
        // Usually values that should not be marked are not added to the ephemeron
        // worklist. However, minor collection during incremental marking may promote
        // strings from the younger generation into the shared heap. This
        // ShouldMarkObject call catches those cases.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
        if !target_worklist.to_bool() {
            // The value doesn't need to be marked in this GC, so no need to track
            // ephemeron further.
            return mark_compact_collector_ephemeron_result::kResolved;
        }
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState((*this).heap_, (*this).marking_state_, key) {
            if MarkingHelper::TryMarkAndPush_MarkingState(
                (*this).heap_,
                (*this).local_marking_worklists_.get(),
                (*this).marking_state_,
                *optional_WorklistTarget::value(&raw const target_worklist),
                value,
            ) {
                mark_compact_collector_ephemeron_result::kMarkedValue
            } else {
                mark_compact_collector_ephemeron_result::kResolved
            }
        } else if (*(*this).marking_state_).base.IsMarked(value) {
            mark_compact_collector_ephemeron_result::kResolved
        } else {
            mark_compact_collector_ephemeron_result::kUnresolved
        }
    }

    pub unsafe fn VerifyEphemeronMarking(this: *mut Self) {}

    pub unsafe fn ProcessTopOptimizedFrame(this: *mut Self, visitor: *mut ObjectVisitor, isolate: *mut Isolate) {
        {
            let mut it = rt::room!(StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(
                &raw mut it,
                isolate,
                Isolate::thread_local_top(isolate),
            );
            while !StackFrameIteratorBase::done(&raw const it.base) {
                if StackFrame::is_unoptimized_js(StackFrameIterator::frame(&raw const it)) {
                    return;
                }
                if StackFrame::is_optimized_js(StackFrameIterator::frame(&raw const it)) {
                    let lookup_result = StackFrame::GcSafeLookupCode(StackFrameIterator::frame(&raw const it));
                    if !GcSafeCode::has_instruction_stream(lookup_result.op_arrow()) {
                        return;
                    }
                    if !GcSafeCode::CanDeoptAt(
                        lookup_result.op_arrow(),
                        isolate,
                        StackFrame::maybe_unauthenticated_pc(StackFrameIterator::frame(&raw const it)),
                    ) {
                        let istream = UncheckedCast_InstructionStream_Object(GcSafeCode::raw_instruction_stream(
                            lookup_result.op_arrow(),
                        ));
                        InstructionStream_BodyDescriptor::IterateBody_ObjectVisitor(
                            HeapObject::map(&raw const (*istream.op_arrow()).base.base),
                            istream.base,
                            visitor,
                        );
                    }
                    return;
                }
                StackFrameIterator::Advance(&raw mut it);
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
        if (__atomic_base_u32_0::load(&raw const (*TracingFlags_gc_stats.p()).base.base, memory_order_relaxed)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {
            rt::large!(live, stringstream);
            stringstream::ctor(live);
            let _live = rt::guard(live);
            rt::large!(dead, stringstream);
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

pub unsafe fn ShouldRetainMap(heap: *mut Heap, marking_state: *mut MarkingState, map: Tagged_Map, age: i32) -> bool {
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
    pub unsafe fn RetainMaps(this: *mut Self) {
        // Retaining maps increases the chances of reusing map transitions at some
        // memory cost, hence disable it when trying to reduce memory footprint more
        // aggressively.
        let should_retain_maps: bool =
            !Heap::ShouldReduceMemory((*this).heap_) && (*v8_flags.p()).retain_maps_for_n_gc.to_i32() != 0;
        {
            let mut range_1 = rt::room!(vector_Tagged_WeakArrayList);
            Heap::FindAllRetainedMaps(&raw mut range_1, (*this).heap_);
            let ___range2 = rt::guard(&raw mut range_1);
            for retained_maps in rt::values(
                vector_Tagged_WeakArrayList::begin(&raw mut range_1).__i_,
                vector_Tagged_WeakArrayList::end(&raw mut range_1).__i_,
            ) {
                let retained_maps_len =
                    *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(retained_maps.op_arrow()));
                let mut i: u32 = 0;
                while i < retained_maps_len {
                    'next: {
                        let value = WeakArrayList::Get(retained_maps.op_arrow(), i);
                        let mut map_heap_object = Tagged_HeapObject::new();
                        if !value.base.GetHeapObjectIfWeak(&raw mut map_heap_object) {
                            break 'next;
                        }
                        let age: i32 =
                            WeakArrayList::Get(retained_maps.op_arrow(), i.wrapping_add(1)).base.ToSmi().value();
                        let mut new_age: i32 = 0;
                        let map = Cast_Map_HeapObject_Tagged(map_heap_object, SourceLocation::CurrentIfDebug());
                        if should_retain_maps
                            && MarkingHelper::IsUnmarkedAndNotAlwaysLive_MarkingState(
                                (*this).heap_,
                                (*this).marking_state_,
                                map.base,
                            )
                        {
                            if ShouldRetainMap((*this).heap_, (*this).marking_state_, map, age) {
                                if MarkingHelper::ShouldMarkObject((*this).heap_, map.base).to_bool() {
                                    MarkingHelper::TryMarkAndPush_MarkingState(
                                        (*this).heap_,
                                        (*this).local_marking_worklists_.get(),
                                        (*this).marking_state_,
                                        marking_helper_worklist_target::kRegular,
                                        map.base,
                                    );
                                }
                            }
                            new_age = if age > 0 { age.wrapping_sub(1) } else { 0 };
                        } else {
                            new_age = (*v8_flags.p()).retain_maps_for_n_gc.to_i32();
                        }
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
        let was_marked_incrementally: bool = !IncrementalMarking::IsStopped(Heap::incremental_marking((*this).heap_));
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
            Worklist_Ephemeron_64_Local::Publish(&raw mut (*Self::local_weak_objects(this)).next_ephemerons_local);
        }
        CppHeap::EnterFinalPause(CppHeap::From((*(*this).heap_).cpp_heap_), (*(*this).heap_).embedder_stack_state_);
        let mut root_visitor = rt::room!(RootMarkingVisitor);
        RootMarkingVisitor::ctor(&raw mut root_visitor, this);
        let _root_visitor = rt::guard(&raw mut root_visitor);
        {
            let _gc_tracer_scope13 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_ROOTS,
                thread_kind::kMain,
            ));
            Self::MarkRoots(this, &raw mut root_visitor as *mut RootVisitor);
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
            Self::MarkRootsFromConservativeStack(this, &raw mut root_visitor as *mut RootVisitor);
        }
        {
            let _gc_tracer_scope18 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::MC_MARK_FULL_CLOSURE_SERIAL,
                thread_kind::kMain,
            ));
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
                Worklist_Ephemeron_64_Local::IsLocalAndGlobalEmpty(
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
        __Cr_function_fn_06830::dtor(&raw mut (*this).action_);
        SmallVector_ParallelItem_ptr_4::dtor(&raw mut (*this).predecessors_);
        SmallVector_ParallelItem_ptr_4::dtor(&raw mut (*this).successors_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        action: *mut __Cr_function_fn_06830,
        dependencies: *mut SmallVector_ParallelItem_ptr_4,
    ) {
        (*this).name_ = name;
        SmallVector_ParallelItem_ptr_4::ctor(&raw mut (*this).successors_);
        SmallVector_ParallelItem_ptr_4::ctor_SmallVector_ParallelItem_ptr_4_ref(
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
        __Cr_function_fn_06830::call(&raw const (*this).action_, this, delegate);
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
        vector_unique_ptr_ParallelItem::dtor(&raw mut (*this).all_items_);
        vector_ParallelItem_ptr::dtor(&raw mut (*this).ready_items_);
        Mutex::dtor(&raw mut (*this).ready_items_mutex_);
        JobTask::dtor(this as *mut JobTask);
    }

    // v8::JobTask overrides.
    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut item = std::ptr::null_mut::<ParallelItem>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).ready_items_mutex_));
            if vector_ParallelItem_ptr::empty(&raw const (*this).ready_items_) {
                return;
            }
            item = *vector_ParallelItem_ptr::back(&raw mut (*this).ready_items_);
            rt::check!(!ParallelItem::is_done(item), V8_Fatal, c"!item->is_done()");
            vector_ParallelItem_ptr::pop_back(&raw mut (*this).ready_items_);
            let range_1: *const SmallVector_ParallelItem_ptr_4 = ParallelItem::predecessors(item);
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
        let mut added_to_ready: bool = false;
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*this).ready_items_mutex_));
            ParallelItem::SetDone(item);
            let range_2: *const SmallVector_ParallelItem_ptr_4 = ParallelItem::successors(item);
            for dependent_item in rt::values(
                SmallVector_ParallelItem_ptr_4::begin_const(range_2),
                SmallVector_ParallelItem_ptr_4::end_const(range_2),
            ) {
                if ParallelItem::AllPredecessorFinished(dependent_item) {
                    vector_ParallelItem_ptr::__Cr_push_back_ParallelItem_ptr_ref_c82fe(
                        &raw mut (*this).ready_items_,
                        &raw const dependent_item,
                    );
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
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).ready_items_mutex_));
        let wanted: usize = vector_ParallelItem_ptr::size(&raw const (*this).ready_items_).wrapping_add(worker_count);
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
            vector_ParallelItem_ptr::__Cr_push_back_ParallelItem_ptr_ref_716c0(
                &raw mut (*this).ready_items_,
                &mut item.get(),
            );
        }
        let result: *mut ParallelItem = item.get();
        vector_unique_ptr_ParallelItem::push_back(&raw mut (*this).all_items_, &raw mut item);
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
            let range_2: *const SmallVector_ParallelItem_ptr_4 = ParallelItem::successors((*item).op_arrow());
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
        SmallVector_ParallelItem_ptr_4::dtor(&raw mut (*this).dependencies_);
        __Cr_function_fn_06830::dtor(&raw mut (*this).action_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8, action: *mut __Cr_function_fn_06830) {
        (*this).name_ = name;
        (*this).action_ = __Cr_function_fn_06830::__Cr_new_function_fn_ref_84cf4(action);
        SmallVector_ParallelItem_ptr_4::ctor(&raw mut (*this).dependencies_);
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
        let ptr: *mut ParallelItem = item.get();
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
    pub unsafe fn ClearNonLiveReferences(this: *mut Self) {
        let _gc_tracer_scope19 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), GCTracer_Scope::MC_CLEAR, thread_kind::kMain));
        let mut parallel_clearing_job = make_unique_6997(this);
        let _parallel_clearing_job = rt::guard(&raw mut parallel_clearing_job);
        let isolate = Heap::isolate((*this).heap_);
        let mut string_table_removed_count = atomic_i32::new_i32(0);
        // Clear Isolate::topmost_script_having_context slot if it's not alive.
        let maybe_caller_context =
            Tagged_Object::new_TaggedImpl_1_usize(Isolate::topmost_script_having_context(isolate).base.base);
        if maybe_caller_context.base.IsHeapObject()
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
        if cached_context.base.IsHeapObject()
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
            let target_chunk_count: i32 =
                capacity.wrapping_add(kMinStringTableChunkSize).wrapping_sub(1) / kMinStringTableChunkSize;
            let chunk_count: i32 = kMaxStringTableChunks.min(target_chunk_count).max(1);
            let chunk_size: i32 = rt::div(capacity.wrapping_add(chunk_count).wrapping_sub(1), chunk_count);
            for chunk in 0..chunk_count {
                let start: i32 = chunk.wrapping_mul(chunk_size);
                let end: i32 = capacity.min(start.wrapping_add(chunk_size));
                let item: *mut ParallelItem = {
                    rt::large_temp!(t_2, __Cr_function_fn_06830);
                    rt::large_temp!(t_1, ParallelItemBuilder);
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
                    ParallelItemBuilder::Enqueue(t_1.live(), &raw const parallel_clearing_job)
                };
            }
        }
        let clear_external_string_table: *mut ParallelItem = {
            rt::large_temp!(t_4, __Cr_function_fn_06830);
            rt::large_temp!(t_3, ParallelItemBuilder);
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
            rt::large_temp!(t_6, __Cr_function_fn_06830);
            rt::large_temp!(t_5, ParallelItemBuilder);
            MakeParallelItem(t_5.p(), c"ClearWeakGlobalHandles".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_1296a(
                    t_6.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2875 { this_: this, isolate },
                );
                t_6.live()
            });
            ParallelItemBuilder::Enqueue(t_5.live(), &raw const parallel_clearing_job)
        };
        let process_old_code_candidates_item: *mut ParallelItem = {
            rt::large_temp!(t_8, __Cr_function_fn_06830);
            rt::large_temp!(t_7, ParallelItemBuilder);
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
            rt::large_temp!(t_10, __Cr_function_fn_06830);
            rt::large_temp!(t_9, ParallelItemBuilder);
            MakeParallelItem(t_9.p(), c"MarkDependentCodeForDeoptimization".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_479eb(
                    t_10.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2911 { this_: this },
                );
                t_10.live()
            });
            ParallelItemBuilder::Enqueue(t_9.live(), &raw const parallel_clearing_job)
        };
        {
            rt::large_temp!(t_12, __Cr_function_fn_06830);
            rt::large_temp!(t_11, ParallelItemBuilder);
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
            )
        };
        // TODO(olivf, 42204201): If we make the bytecode accessible from the dispatch
        // table this could also be implemented during JSDispatchTable::Sweep.
        {
            rt::large_temp!(t_14, __Cr_function_fn_06830);
            rt::large_temp!(t_13, ParallelItemBuilder);
            MakeParallelItem(t_13.p(), c"ClearFlushedJsFunctions".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_1c4c3(
                    t_14.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2968 { this_: this },
                );
                t_14.live()
            });
            ParallelItemBuilder::Enqueue(t_13.live(), &raw const parallel_clearing_job)
        };
        let process_all_weak_references: *mut ParallelItem = {
            rt::large_temp!(t_16, __Cr_function_fn_06830);
            rt::large_temp!(t_15, ParallelItemBuilder);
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
            rt::large_temp!(t_18, __Cr_function_fn_06830);
            rt::large_temp!(t_17, ParallelItemBuilder);
            MakeParallelItem(t_17.p(), c"ClearMaps".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_e6b0d(
                    t_18.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_2988 { this_: this },
                );
                t_18.live()
            });
            ParallelItemBuilder::Enqueue(t_17.live(), &raw const parallel_clearing_job)
        };
        let item: *mut ParallelItem = {
            rt::large_temp!(t_20, __Cr_function_fn_06830);
            rt::large_temp!(t_19, ParallelItemBuilder);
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
            )
        };
        let item: *mut ParallelItem = {
            rt::large_temp!(t_22, __Cr_function_fn_06830);
            rt::large_temp!(t_21, ParallelItemBuilder);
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
            )
        };
        let item: *mut ParallelItem = {
            rt::large_temp!(t_24, __Cr_function_fn_06830);
            rt::large_temp!(t_23, ParallelItemBuilder);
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
            )
        };
        {
            rt::large_temp!(t_26, __Cr_function_fn_06830);
            rt::large_temp!(t_25, ParallelItemBuilder);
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
            )
        };
        {
            rt::large_temp!(t_28, __Cr_function_fn_06830);
            rt::large_temp!(t_27, ParallelItemBuilder);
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
            )
        };
        {
            rt::large_temp!(t_30, __Cr_function_fn_06830);
            rt::large_temp!(t_29, ParallelItemBuilder);
            MakeParallelItem(t_29.p(), c"SweepWasmCodePointerTable".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_d2292(
                    t_30.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3121 { this_: this },
                );
                t_30.live()
            });
            ParallelItemBuilder::Enqueue(t_29.live(), &raw const parallel_clearing_job)
        };
        {
            rt::large_temp!(t_32, __Cr_function_fn_06830);
            rt::large_temp!(t_31, ParallelItemBuilder);
            MakeParallelItem(t_31.p(), c"ClearWeakCollections".as_ptr(), {
                __Cr_function_fn_06830::__Cr_ctor_Lambda_void_Lambda_647_a675f(
                    t_32.p(),
                    MarkCompactCollector_ClearNonLiveReferences_Lambda_3130 { this_: this },
                );
                t_32.live()
            });
            ParallelItemBuilder::Enqueue(t_31.live(), &raw const parallel_clearing_job)
        };
        {
            rt::large_temp!(t_34, __Cr_function_fn_06830);
            rt::large_temp!(t_33, ParallelItemBuilder);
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
            )
        };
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
                __Cr_unique_ptr_JobTask_1a2db::new_e14a(&raw mut parallel_clearing_job),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c60e.p() }),
            );
            let _job = rt::guard(&raw mut job);
            let this_35 = job.op_arrow();
            ((**(this_35 as *const *const JobHandle_vtable)).Join)(this_35);
        }
        // Finish clearing the string table after all parallel jobs have completed.
        if Isolate::OwnsStringTables(isolate) {
            let removed =
                __atomic_base_i32_0::load(&raw const string_table_removed_count.base.base, memory_order_relaxed);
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
            __atomic_base_i32_1::fetch_add(
                (*this).string_table_removed_count as *mut __atomic_base_i32_1,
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
        let mut allow_deoptimization = rt::room!(AllowDeoptimization);
        AllowDeoptimization::ctor_Isolate_ptr(&raw mut allow_deoptimization, Heap::isolate((*(*this).this_).heap_));
        let _allow_deoptimization = rt::guard(&raw mut allow_deoptimization);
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
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table((*this).isolate);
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
    pub compile_lazy: *mut Tagged_Code,
    pub mark_flushed: *mut Tagged_Code,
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
            2 * SegmentedTable_b8f1::kEntriesPerSegment,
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
        while Worklist_HeapObjectAndCode_64_Local::Pop(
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
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        let mut dispatch_handle_in_code = DispatchHandleAndCode::new();
        while Worklist_DispatchHandleAndCode_64_Local::Pop(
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
    pub unsafe fn call(this: *const Self, code: Tagged_Code) {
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
    pub unsafe fn ClearPotentialSimpleMapTransition(this: *mut Self, dead_target: Tagged_Map) {
        let potential_parent = Map::constructor_or_back_pointer(dead_target.op_arrow());
        if IsMap(potential_parent) {
            let parent = Cast_Map_Object_Tagged(potential_parent, SourceLocation::CurrentIfDebug());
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
        map: Tagged_Map,
        dead_target: Tagged_Map,
    ) {
        // Take ownership of the descriptor array.
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        let descriptors = Map::instance_descriptors(map.op_arrow());
        if descriptors.base.base.op_eq_1_usize(Map::instance_descriptors(dead_target.op_arrow()).base.base)
            && number_of_own_descriptors > 0
        {
            Self::TrimDescriptorArray(this, map, descriptors);
        }
    }

    pub unsafe fn SpecialClearMapSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        map: Tagged_Map,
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
            let location = CompressedMaybeObjectSlot::new_CompressedHeapObjectSlot(slot.base);
            if Map::is_stable(map.op_arrow()) && FieldType::kFieldTypesCanBeClearedOnGC {
                location.store(Tagged_MaybeObject::new_FieldType(FieldType::None_()));
            } else {
                location.store(Tagged_MaybeObject::new_FieldType(FieldType::Any()));
            }
            return true;
        }
        false
    }

    pub unsafe fn FlushBytecodeFromSFI(this: *mut Self, shared_info: Tagged_SharedFunctionInfo) {
        // Retain objects required for uncompiled data.
        let inferred_name = SharedFunctionInfo::inferred_name(shared_info.op_arrow());
        let start_position = SharedFunctionInfo::StartPosition(shared_info.op_arrow());
        let end_position = SharedFunctionInfo::EndPosition(shared_info.op_arrow());
        {
            rt::large_temp!(t_1, __Cr_function_fn_667c0);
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
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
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
        let compiled_data_start: usize = compiled_data.address();
        let compiled_data_size = HeapObject::Size(compiled_data.op_arrow());
        let chunk = MutablePage::FromAddress(Heap::isolate((*this).heap_), compiled_data_start);
        // Clear any recorded slots for the compiled data as being invalid.
        RememberedSet_0::RemoveRange(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
        );
        RememberedSet_1::RemoveRange(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
        );
        RememberedSet_3::RemoveRange(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
        );
        RememberedSet_2::RemoveRange(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
        );
        RememberedSet_5::RemoveRange(
            chunk,
            compiled_data_start,
            compiled_data_start.wrapping_add(compiled_data_size as usize),
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
        );
        // Swap the map, using set_map_after_allocation to avoid verify heap checks
        // which are not necessary since we are doing this during the GC atomic pause.
        HeapObject::set_map_after_allocation_Isolate(
            compiled_data.op_arrow(),
            Heap::isolate((*this).heap_),
            Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new((*this).heap_).uncompiled_data_without_preparse_data_map()),
            SKIP_WRITE_BARRIER,
        );
        // Create a filler object for any left over space in the bytecode array.
        if !HeapLayout::InAnyLargeSpace(compiled_data) {
            let aligned_filler_offset = size_of::<UncompiledDataWithoutPreparseData>() as i32;
            Heap::CreateFillerObjectAt(
                (*this).heap_,
                compiled_data.address().wrapping_add(aligned_filler_offset as usize),
                compiled_data_size.wrapping_sub(aligned_filler_offset),
                ClearFreedMemoryMode::new(false),
                optional_AllocationType::new(),
            );
        }
        // Initialize the uncompiled data.
        let uncompiled_data =
            TrustedCast_UncompiledData_HeapObject_Tagged(compiled_data, SourceLocation::CurrentIfDebug());
        // We allocate the new handle here.
        {
            rt::large_temp!(t_2, __Cr_function_fn_667c0);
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
        if MarkingHelper::GetLivenessMode((*this).heap_, uncompiled_data.base) == marking_helper_liveness_mode::kMarkbit
        {
            MarkingStateBase_MarkingState_0::TryMarkAndAccountLiveBytes(
                (*this).marking_state_ as *mut MarkingStateBase_MarkingState_0,
                uncompiled_data.base,
            );
        }
        // Mark the new entry in the trusted pointer table as alive.
        let table: *mut TrustedPointerTable = Isolate::trusted_pointer_table(Heap::isolate((*this).heap_));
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
    pub unsafe fn ProcessOldCodeCandidates(this: *mut Self) {
        let mut flushing_candidate = Tagged_SharedFunctionInfo::new();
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
                    TrustedPointerTagRange::new(kBytecodeArrayTrustedPointerTag),
                );
                let trusted_obj = UncheckedCast_TrustedObject_Object(Tagged_Object::new_usize(obj_addr));
                let uncompiled_data = SbxCast_UncompiledData_d888(trusted_obj, SourceLocation::CurrentIfDebug());
                // Update the SFI UncompiledData. This effectively updates us from
                // old_handle to new_handle.
                SharedFunctionInfo::set_uncompiled_data(
                    flushing_candidate.op_arrow(),
                    uncompiled_data,
                    UPDATE_WRITE_BARRIER,
                );
            }
            let mut is_bytecode_live = false;
            if (*v8_flags.p()).flush_baseline_code.to_bool()
                && SharedFunctionInfo::HasBaselineCode(flushing_candidate.op_arrow())
            {
                is_bytecode_live = Self::ProcessOldBaselineSFI(this, flushing_candidate);
            } else {
                is_bytecode_live = Self::ProcessOldBytecodeSFI(this, flushing_candidate);
            }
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

    pub unsafe fn ProcessOldBytecodeSFI(this: *mut Self, flushing_candidate: Tagged_SharedFunctionInfo) -> bool {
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

    pub unsafe fn ProcessOldBaselineSFI(this: *mut Self, flushing_candidate: Tagged_SharedFunctionInfo) -> bool {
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
        let mut is_bytecode_live: bool = false;
        if !bytecode_already_decompiled {
            let bytecode =
                SharedFunctionInfo::GetBytecodeArrayForGC(flushing_candidate.op_arrow(), Heap::isolate((*this).heap_));
            is_bytecode_live = MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                bytecode.base,
            );
        }
        if !MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
            (*this).heap_,
            (*this).non_atomic_marking_state_,
            baseline_istream.base,
        ) {
            if is_bytecode_live || bytecode_already_decompiled {
                // Reset the function_data field to the BytecodeArray, InterpreterData,
                // or UncompiledData found on the baseline code. We can skip this step
                // if the BytecodeArray is not live and not already decompiled, because
                // FlushBytecodeFromSFI below will set the function_data field.
                SharedFunctionInfo::FlushBaselineCode(flushing_candidate.op_arrow());
            }
        }
        if !is_bytecode_live {
            Self::FlushSFI(this, flushing_candidate, bytecode_already_decompiled);
        }
        is_bytecode_live
    }

    pub unsafe fn FlushSFI(this: *mut Self, sfi: Tagged_SharedFunctionInfo, bytecode_already_decompiled: bool) {
        if bytecode_already_decompiled {
            {
                rt::large_temp!(t_1, __Cr_function_fn_667c0);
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
    pub unsafe fn ClearFlushedJsFunctions(this: *mut Self) {
        let mut flushed_js_function = Tagged_JSFunction::new();
        while Worklist_Tagged_JSFunction_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).flushed_js_functions_local,
            &raw mut flushed_js_function,
        ) {
            let mut gc_notify_updated_slot = MarkCompactCollector_ClearFlushedJsFunctions_Lambda { _empty: 0 };
            {
                rt::large_temp!(t_1, __Cr_optional_function_fn_d5052);
                JSFunction::ResetIfCodeFlushed(flushed_js_function.op_arrow(), Heap::isolate((*this).heap_), {
                    __Cr_optional_function_fn_d5052::ctor_Lambda_ref_0(t_1.p(), &raw mut gc_notify_updated_slot);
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
    pub unsafe fn ClearFullMapTransitions(this: *mut Self) {
        let mut array = Tagged_TransitionArray::new();
        let isolate = Heap::isolate((*this).heap_);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        while Worklist_Tagged_TransitionArray_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).transition_arrays_local,
            &raw mut array,
        ) {
            let num_transitions = TransitionArray::number_of_transitions(array.op_arrow());
            if num_transitions > 0 {
                let mut map = Tagged_Map::new();
                // The array might contain "undefined" elements because it's not yet
                // filled. Allow it.
                if TransitionArray::GetTargetIfExists(array.op_arrow(), 0, isolate, &raw mut map) {
                    let constructor_or_back_pointer = Map::constructor_or_back_pointer(map.op_arrow());
                    if IsSmi_Tagged_Object(constructor_or_back_pointer) {
                        continue;
                    }
                    let parent = Cast_Map_Object_Tagged(
                        Map::constructor_or_back_pointer(map.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let parent_is_alive = MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState(
                        (*this).heap_,
                        (*this).non_atomic_marking_state_,
                        parent.base,
                    );
                    let descriptors: Tagged_DescriptorArray = if parent_is_alive {
                        Map::instance_descriptors(parent.op_arrow())
                    } else {
                        Tagged_DescriptorArray::new()
                    };
                    let descriptors_owner_died = Self::CompactTransitionArray(this, parent, array, descriptors);
                    if descriptors_owner_died {
                        Self::TrimDescriptorArray(this, parent, descriptors);
                    }
                }
            }
        }
    }

    // Returns false if no maps have died, or if the transition array is
    // still being deserialized.
    pub unsafe fn TransitionArrayNeedsCompaction(
        this: *mut Self,
        transitions: Tagged_TransitionArray,
        num_transitions: i32,
    ) -> bool {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Heap::isolate((*this).heap_));
        for i in 0..num_transitions {
            let raw_target = TransitionArray::GetRawTarget(transitions.op_arrow(), i);
            if raw_target.base.IsSmi() {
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
        map: Tagged_Map,
        transitions: Tagged_TransitionArray,
        descriptors: Tagged_DescriptorArray,
    ) -> bool {
        let num_transitions = TransitionArray::number_of_transitions(transitions.op_arrow());
        if !Self::TransitionArrayNeedsCompaction(this, transitions, num_transitions) {
            return false;
        }
        let roots = ReadOnlyRoots::new_Isolate_ptr(Heap::isolate((*this).heap_));
        let mut descriptors_owner_died: bool = false;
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
                    && Map::instance_descriptors(target.op_arrow()).base.base.op_eq_1_usize(descriptors.base.base)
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
                    raw_target.base.GetHeapObject(),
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
            let old_capacity = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*transitions.op_arrow()).base.base.base,
            ));
            let new_capacity = TransitionArray::ToKeyIndex(transition_index) as u32;
            Heap::RightTrimArray_TransitionArray((*this).heap_, transitions, new_capacity, old_capacity);
            TransitionArray::SetNumberOfTransitions(transitions.op_arrow(), transition_index);
        }
        descriptors_owner_died
    }
}

pub unsafe fn RightTrimDescriptorArray(heap: *mut Heap, array: Tagged_DescriptorArray, descriptors_to_trim: i32) {
    let old_nof_all_descriptors = DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32;
    let new_nof_all_descriptors: i32 = old_nof_all_descriptors.wrapping_sub(descriptors_to_trim);
    let start: usize = DescriptorArray::GetDescriptorSlot(array.op_arrow(), new_nof_all_descriptors).base.address();
    let end: usize = DescriptorArray::GetDescriptorSlot(array.op_arrow(), old_nof_all_descriptors).base.address();
    let chunk = MutablePage::FromHeapObject(Heap::isolate(heap), array.base);
    RememberedSet_0::RemoveRange(chunk, start, end, BasicSlotSet_4::KEEP_EMPTY_BUCKETS);
    RememberedSet_1::RemoveRange(chunk, start, end, BasicSlotSet_4::KEEP_EMPTY_BUCKETS);
    RememberedSet_3::RemoveRange(chunk, start, end, BasicSlotSet_4::KEEP_EMPTY_BUCKETS);
    RememberedSet_2::RemoveRange(chunk, start, end, BasicSlotSet_4::KEEP_EMPTY_BUCKETS);
    let aligned_start = start;
    let aligned_end = end;
    if aligned_start < aligned_end {
        Heap::CreateFillerObjectAt(
            heap,
            aligned_start,
            aligned_end.wrapping_sub(aligned_start) as i32,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new(),
        );
    }
    if ShouldZapGarbage() {
        ZapBlock(start, aligned_start.wrapping_sub(start), kZapValue);
    }
    DescriptorArray::set_number_of_all_descriptors(array.op_arrow(), new_nof_all_descriptors as i16, kReleaseStore);
}

pub unsafe fn TrimEnumCache(heap: *mut Heap, map: Tagged_Map, descriptors: Tagged_DescriptorArray) {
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
    let keys_length =
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*keys.op_arrow()).base.base));
    if live_enum as u32 >= keys_length {
        return;
    }
    Heap::RightTrimArray_FixedArray(heap, keys, live_enum as u32, keys_length);
    let indices = EnumCache::indices(enum_cache.op_arrow());
    let indices_length =
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(&raw const (*indices.op_arrow()).base.base));
    if live_enum as u32 >= indices_length {
        return;
    }
    Heap::RightTrimArray_FixedArray(heap, indices, live_enum as u32, indices_length);
}

impl MarkCompactCollector {
    pub unsafe fn TrimDescriptorArray(this: *mut Self, map: Tagged_Map, descriptors: Tagged_DescriptorArray) {
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            return;
        }
        let can_trim: bool = !Heap::IsGCWithStack((*this).heap_)
            && (Heap::ShouldReduceMemory((*this).heap_) || (*v8_flags.p()).stress_descriptor_array_trimming.to_bool());
        let to_trim: i32 = (DescriptorArray::number_of_all_descriptors(descriptors.op_arrow()) as i32)
            .wrapping_sub(number_of_own_descriptors);
        if to_trim > 0 {
            DescriptorArray::set_number_of_descriptors(descriptors.op_arrow(), number_of_own_descriptors as i16);
            if can_trim {
                RightTrimDescriptorArray((*this).heap_, descriptors, to_trim);
            } else {
                MemsetTagged_CompressedObjectSlot(
                    DescriptorArray::GetDescriptorSlot(descriptors.op_arrow(), number_of_own_descriptors).base,
                    Tagged_MaybeObject::new_ReadOnly_Undefined(ReadOnlyRoots::new((*this).heap_).undefined_value()),
                    to_trim.wrapping_mul(DescriptorArray::kEntrySize) as usize,
                );
            }
            TrimEnumCache((*this).heap_, map, descriptors);
            DescriptorArray::Sort(descriptors.op_arrow());
        }
        Map::set_owns_descriptors(map.op_arrow(), true);
    }

    pub unsafe fn ClearWeakCollections(this: *mut Self) {
        let mut table = Tagged_EphemeronHashTable::new();
        while Worklist_Tagged_EphemeronHashTable_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local,
            &raw mut table,
        ) {
            let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key = Cast_HeapObject_Object_Tagged(
                    HashTable_0777::KeyAt(&raw mut (*table.op_arrow()).base.base, i),
                    SourceLocation::CurrentIfDebug(),
                );
                if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                    (*this).heap_,
                    (*this).non_atomic_marking_state_,
                    key,
                ) {
                    ObjectHashTableBase_9f5f::RemoveEntry(table.op_arrow() as *mut ObjectHashTableBase_9f5f, i);
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
    }

    pub unsafe fn ClearWeakReferences_d5e8(
        this: *mut Self,
        worklist: *mut Worklist_HeapObjectAndSlot_64_Local,
        cleared_weak_ref: Tagged_HeapObjectReference,
    ) {
        let mut slot = HeapObjectAndSlot::new();
        while Worklist_HeapObjectAndSlot_64_Local::Pop(worklist, &raw mut slot) {
            let mut value = Tagged_HeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::new_CompressedHeapObjectSlot(slot.slot.base);
            if location.load().base.GetHeapObjectIfWeak(&raw mut value) {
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
                    location.store(Tagged_MaybeObject::new_HeapObjectReference(cleared_weak_ref));
                }
            }
        }
    }

    pub unsafe fn ClearWeakReferences_edbf(
        this: *mut Self,
        worklist: *mut Worklist_TrustedObjectAndSlot_64_Local,
        cleared_weak_ref: Tagged_HeapObjectReference,
    ) {
        let mut slot = TrustedObjectAndSlot::new();
        while Worklist_TrustedObjectAndSlot_64_Local::Pop(worklist, &raw mut slot) {
            let mut value = Tagged_HeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as [Protected]MaybeObjectSlot.
            let location = slot.slot;
            if location.base.load().base.GetHeapObjectIfWeak(&raw mut value) {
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
                    location.base.store(Tagged_MaybeObject::new_HeapObjectReference(cleared_weak_ref));
                }
            }
        }
    }

    pub unsafe fn ClearTrivialWeakReferences(this: *mut Self) {
        let cleared_weak_ref = Tagged_HeapObjectReference::new_ClearedWeakValue(ClearedValue());
        Self::ClearWeakReferences_d5e8(
            this,
            &raw mut (*Self::local_weak_objects(this)).weak_references_trivial_local,
            cleared_weak_ref,
        );
    }

    pub unsafe fn ClearTrustedWeakReferences(this: *mut Self) {
        let cleared_weak_ref = Tagged_HeapObjectReference::new_ClearedWeakValue(ClearedTrustedValue());
        Self::ClearWeakReferences_edbf(
            this,
            &raw mut (*Self::local_weak_objects(this)).weak_references_trusted_local,
            cleared_weak_ref,
        );
    }

    pub unsafe fn ClearNonTrivialWeakReferences(this: *mut Self) {
        let mut slot = HeapObjectAndSlot::new();
        let cleared_weak_ref = Tagged_HeapObjectReference::new_ClearedWeakValue(ClearedValue());
        while Worklist_HeapObjectAndSlot_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).weak_references_non_trivial_local,
            &raw mut slot,
        ) {
            let mut value = Tagged_HeapObject::new();
            // The slot could have been overwritten, so we have to treat it
            // as MaybeObjectSlot.
            let location = CompressedMaybeObjectSlot::new_CompressedHeapObjectSlot(slot.slot.base);
            if location.op_deref().base.GetHeapObjectIfWeak(&raw mut value) {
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
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(location.base),
                        value,
                    );
                } else if !Self::SpecialClearMapSlot(
                    this,
                    slot.heap_object,
                    Cast_Map_HeapObject_Tagged(value, SourceLocation::CurrentIfDebug()),
                    slot.slot,
                ) {
                    slot.slot.store(cleared_weak_ref);
                }
            }
        }
    }

    pub unsafe fn ProcessJSWeakRefs(this: *mut Self, delegate: *mut JobDelegate) {
        let mut weak_ref = Tagged_JSWeakRef::new();
        let isolate = Heap::isolate((*this).heap_);
        while Worklist_Tagged_JSWeakRef_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).js_weak_refs_local,
            &raw mut weak_ref,
        ) {
            let target = Cast_HeapObject_218a(JSWeakRef::target(weak_ref.op_arrow()), SourceLocation::CurrentIfDebug());
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                target,
            ) {
                JSWeakRef::set_target(
                    weak_ref.op_arrow(),
                    Tagged_af7b::new_ReadOnly_Undefined(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
                    SKIP_WRITE_BARRIER,
                );
            } else {
                // The value of the JSWeakRef is alive.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_ref.op_arrow()).target_ as *const TaggedImpl_0_u32,
                );
                Self::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(weak_ref.base, slot, target);
            }
        }
        let mut weak_cell = Tagged_WeakCell::new();
        while Worklist_Tagged_WeakCell_64_Local::Pop(
            &raw mut (*Self::local_weak_objects(this)).weak_cells_local,
            &raw mut weak_cell,
        ) {
            let gc_notify_updated_slot = MarkCompactCollector_ProcessJSWeakRefs_Lambda { _empty: 0 };
            let target = Cast_HeapObject_218a(WeakCell::target(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
            if MarkingHelper::IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
                (*this).heap_,
                (*this).non_atomic_marking_state_,
                target,
            ) {
                // The value of the WeakCell is dead.
                let finalization_registry =
                    Cast_ecb3(WeakCell::finalization_registry(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
                if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.op_arrow()) {
                    {
                        rt::large_temp!(t_1, __Cr_function_fn_667c0);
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
                    &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl_0_u32,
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
                    Cast_ecb3(WeakCell::finalization_registry(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
                JSFinalizationRegistry::internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_17b02(finalization_registry.op_arrow(), unregister_token, isolate, JSFinalizationRegistry::kKeepMatchedCellsInRegistry, gc_notify_updated_slot, SKIP_WRITE_BARRIER_FOR_GC);
            } else {
                // The unregister_token is alive.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl_0_u32,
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
    // static
    pub unsafe fn ShouldRecordRelocSlot(
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) -> bool {
        let source_chunk = MemoryChunk::FromHeapObject_InstructionStream(host);
        let target_chunk = MemoryChunk::FromHeapObject_HeapObject(target);
        MemoryChunk::IsEvacuationCandidate(target_chunk) && !(*source_chunk).ShouldSkipEvacuationSlotRecording()
    }

    // static
    pub unsafe fn ProcessRelocInfo(
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) -> MarkCompactCollector_RecordRelocSlotInfo {
        let mut result = rt::room!(MarkCompactCollector_RecordRelocSlotInfo);
        let rmode = RelocInfo::rmode(rinfo);
        let mut addr: usize = 0;
        let mut slot_type: SlotType = 0;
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
        let source_chunk = MemoryChunk::FromHeapObject_InstructionStream(host);
        let source_page_metadata =
            SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
        let offset = MemoryChunk::Offset(source_chunk, addr);
        result.page_metadata = source_page_metadata;
        result.slot_type = slot_type;
        result.offset = offset as u32;
        result
    }

    // static
    pub unsafe fn RecordRelocSlot(host: Tagged_InstructionStream, rinfo: *mut RelocInfo, target: Tagged_HeapObject) {
        if !Self::ShouldRecordRelocSlot(host, rinfo, target) {
            return;
        }
        let info = Self::ProcessRelocInfo(host, rinfo, target);
        // Access to TypeSlots need to be protected, since LocalHeaps might
        // publish code in the background thread.
        let mut opt_guard = optional_MutexGuard::new();
        let _opt_guard = rt::guard(&raw mut opt_guard);
        if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
            optional_MutexGuard::emplace_Mutex_ref_0(&raw mut opt_guard, MutablePage::mutex(info.page_metadata));
        }
        RememberedSet_2::InsertTyped(info.page_metadata, info.slot_type, info.offset);
    }
}

// MakeSlotValue for slots that cannot be weak.
// Only STRONG reference type is accepted. Attempts to use WEAK reference type
// will fail to compile due to missing template instantiation.
pub unsafe fn MakeSlotValue_CompressedObjectSlot_1(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

pub unsafe fn MakeSlotValue_FullObjectSlot_1(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

pub unsafe fn MakeSlotValue_InstructionStreamSlot_1(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

pub unsafe fn MakeSlotValue_OffHeapObjectSlot_1(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

pub unsafe fn MakeSlotValue_ProtectedPointerSlot_1(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

pub unsafe fn MakeSlotValue_dc93(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

pub unsafe fn MakeSlotValue_e619(heap_object: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)
}

// MakeSlotValue for slots that can be weak.
pub unsafe fn MakeSlotValue_CompressedMaybeObjectSlot_1(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_HeapObject(heap_object)
}

pub unsafe fn MakeSlotValue_CompressedMaybeObjectSlot_0(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(heap_object))
}

pub unsafe fn MakeSlotValue_FullMaybeObjectSlot_1(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_HeapObject(heap_object)
}

pub unsafe fn MakeSlotValue_FullMaybeObjectSlot_0(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(heap_object))
}

pub unsafe fn MakeSlotValue_ProtectedMaybeObjectSlot_1(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
    Tagged_MaybeObject::new_HeapObject(heap_object)
}

pub unsafe fn MakeSlotValue_ProtectedMaybeObjectSlot_0(heap_object: Tagged_HeapObject) -> Tagged_MaybeObject {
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
    let target = MakeSlotValue_CompressedMaybeObjectSlot_1(map_word.ToForwardingAddress(heap_obj));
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
    let target = MakeSlotValue_CompressedObjectSlot_1(map_word.ToForwardingAddress(heap_obj));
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
    let target = MakeSlotValue_FullMaybeObjectSlot_1(map_word.ToForwardingAddress(heap_obj));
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
    let target = MakeSlotValue_FullObjectSlot_1(map_word.ToForwardingAddress(heap_obj));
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
    let target = MakeSlotValue_ProtectedMaybeObjectSlot_1(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_InstructionStreamSlot(
    cage_base: PtrComprCageBase,
    slot: InstructionStreamSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue_InstructionStreamSlot_1(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_OffHeapObjectSlot(
    cage_base: PtrComprCageBase,
    slot: OffHeapObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue_OffHeapObjectSlot_1(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_ProtectedPointerSlot(
    cage_base: PtrComprCageBase,
    slot: ProtectedPointerSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue_ProtectedPointerSlot_1(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_1_a0ce(
    cage_base: PtrComprCageBase,
    slot: WriteProtectedSlot_CompressedObjectSlot,
    heap_obj: Tagged_HeapObject,
) {
    if HeapLayout::InReadOnlySpace(heap_obj) {
        return;
    }
    let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
    if !map_word.IsForwardingAddress() {
        return;
    }
    let target = MakeSlotValue_dc93(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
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
    let target = MakeSlotValue_e619(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.Relaxed_Store(target);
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
    let target = MakeSlotValue_CompressedMaybeObjectSlot_0(map_word.ToForwardingAddress(heap_obj));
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
    let target = MakeSlotValue_FullMaybeObjectSlot_0(map_word.ToForwardingAddress(heap_obj));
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
    let target = MakeSlotValue_ProtectedMaybeObjectSlot_0(map_word.ToForwardingAddress(heap_obj));
    // Needs to be atomic for map space compaction: This slot could be a map
    // word which we update while loading the map word for updating the slot
    // on another page.
    slot.base.Relaxed_Store(target);
}

#[inline]
pub unsafe fn UpdateSlot_CompressedMaybeObjectSlot(cage_base: PtrComprCageBase, slot: CompressedMaybeObjectSlot) {
    let obj: Tagged_MaybeObject = slot.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak(&raw mut heap_obj) {
        UpdateSlot_0_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.GetHeapObjectIfStrong(&raw mut heap_obj) {
        UpdateSlot_1_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateSlot_FullMaybeObjectSlot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj: Tagged_MaybeObject = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak(&raw mut heap_obj) {
        UpdateSlot_0_FullMaybeObjectSlot(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.GetHeapObjectIfStrong(&raw mut heap_obj) {
        UpdateSlot_1_FullMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateSlot_ProtectedMaybeObjectSlot(cage_base: PtrComprCageBase, slot: ProtectedMaybeObjectSlot) {
    let obj: Tagged_MaybeObject = slot.base.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak(&raw mut heap_obj) {
        UpdateSlot_0_ProtectedMaybeObjectSlot(cage_base, slot, heap_obj);
        return;
    }
    if obj.base.GetHeapObjectIfStrong(&raw mut heap_obj) {
        UpdateSlot_1_ProtectedMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateSlot_19d2(cage_base: PtrComprCageBase, slot: WriteProtectedSlot_CompressedObjectSlot) {
    let obj: Tagged_Object = slot.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfStrong(&raw mut heap_obj) {
        UpdateSlot_1_a0ce(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateOldToSharedSlot_CompressedMaybeObjectSlot(
    cage_base: PtrComprCageBase,
    slot: CompressedMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj: Tagged_MaybeObject = slot.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfWeak(&raw mut heap_obj) {
        UpdateSlot_0_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    if obj.base.GetHeapObjectIfStrong(&raw mut heap_obj) {
        UpdateSlot_1_CompressedMaybeObjectSlot(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    REMOVE_SLOT
}

#[inline]
pub unsafe fn UpdateOldToSharedSlot_ProtectedPointerSlot(
    cage_base: PtrComprCageBase,
    slot: ProtectedPointerSlot,
) -> SlotCallbackResult {
    let obj: Tagged_Object = slot.base.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObjectIfStrong(&raw mut heap_obj) {
        UpdateSlot_1_ProtectedPointerSlot(cage_base, slot, heap_obj);
        return if HeapLayout::InWritableSharedSpace(heap_obj) { KEEP_SLOT } else { REMOVE_SLOT };
    }
    REMOVE_SLOT
}

#[inline]
pub unsafe fn UpdateStrongSlot_CompressedObjectSlot(cage_base: PtrComprCageBase, slot: CompressedObjectSlot) {
    let obj: Tagged_Object = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_obj) {
        UpdateSlot_1_CompressedObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_FullMaybeObjectSlot(cage_base: PtrComprCageBase, slot: FullMaybeObjectSlot) {
    let obj: Tagged_MaybeObject = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_obj) {
        UpdateSlot_1_FullMaybeObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_FullObjectSlot(cage_base: PtrComprCageBase, slot: FullObjectSlot) {
    let obj: Tagged_Object = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_obj) {
        UpdateSlot_1_FullObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_OffHeapObjectSlot(cage_base: PtrComprCageBase, slot: OffHeapObjectSlot) {
    let obj: Tagged_Object = slot.base.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_obj) {
        UpdateSlot_1_OffHeapObjectSlot(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongSlot_f20c(cage_base: PtrComprCageBase, slot: WriteProtectedSlot_ProtectedPointerSlot) {
    let obj: Tagged_Object = slot.Relaxed_Load(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_obj) {
        UpdateSlot_1_f33f(cage_base, slot, heap_obj);
    }
}

#[inline]
pub unsafe fn UpdateStrongOldToSharedSlot(
    cage_base: PtrComprCageBase,
    slot: FullMaybeObjectSlot,
) -> SlotCallbackResult {
    let obj: Tagged_MaybeObject = slot.Relaxed_Load_PtrComprCageBase(cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_obj) {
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
    slot: InstructionStreamSlot,
) {
    let obj: Tagged_Object = slot.base.Relaxed_Load_PtrComprCageBase(code_cage_base);
    let mut heap_obj = Tagged_HeapObject::new();
    if obj.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_obj) {
        UpdateSlot_1_InstructionStreamSlot(cage_base, slot, heap_obj);
        let code = TrustedCast_Code_HeapObject_Tagged(
            HeapObject::FromAddress(slot.base.base.address().wrapping_sub(Code::kInstructionStreamOffset as usize)),
            SourceLocation::CurrentIfDebug(),
        );
        let instruction_stream = Code::instruction_stream(code.op_arrow());
        Code::UpdateInstructionStart(code.op_arrow(), isolate, instruction_stream);
    }
}

// Visitor for updating root pointers and to-space pointers.
// It does not expect to encounter pointers to dead objects.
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
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut p.base);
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
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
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
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        let mut p = start;
        while p.base.base.op_lt(end.base.base) {
            Self::UpdateRootSlotInternal_OffHeapObjectSlot(
                this,
                ObjectVisitorWithCageBases::cage_base(this as *const ObjectVisitorWithCageBases),
                p,
            );
            SlotBase_OffHeapObjectSlot_u32_4::op_inc(&raw mut p.base.base);
        }
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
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
        slot: OffHeapObjectSlot,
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

pub unsafe fn UpdateReferenceInExternalStringTableEntry(heap: *mut Heap, p: FullObjectSlot) -> Tagged_String_ {
    let old_string = Cast_HeapObject_Object_Tagged(p.op_deref(), SourceLocation::CurrentIfDebug());
    let map_word = HeapObject::map_word_RelaxedLoadTag(old_string.op_arrow(), kRelaxedLoad);
    if map_word.IsForwardingAddress() {
        let new_string =
            Cast_String__HeapObject_Tagged(map_word.ToForwardingAddress(old_string), SourceLocation::CurrentIfDebug());
        return new_string;
    }
    Cast_String__Object_Tagged(p.op_deref(), SourceLocation::CurrentIfDebug())
}

pub unsafe fn UpdateReferenceInExternalStringTableEntry_plain(p0: *mut Heap, p1: usize) -> Tagged_String_ {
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
                back_inserter_vector_NormalPage_ptr(&raw mut (*this).new_space_evacuation_pages_),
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
        __Cr_vector_NormalPage_ptr_f8e8a::op_assign(
            &raw mut (*this).old_space_evacuation_pages_,
            &raw mut (*this).evacuation_candidates_,
        );
        __Cr_vector_NormalPage_ptr_f8e8a::clear(&raw mut (*this).evacuation_candidates_);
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
        vector_pair_usize_NormalPage_ptr::clear(&raw mut (*this).aborted_evacuation_candidates_due_to_oom_);
        __Cr_vector_NormalPage_ptr_f8e8a::clear(&raw mut (*this).aborted_evacuation_candidates_due_to_flags_);
        raw_hash_set_FlatHashSetPolicy_NormalPage_ptr::clear(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
        );
        // New space.
        if !Heap::new_space((*this).heap_).is_null() {}
        for p in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(p as *const BasePage) {
                EvacuateNewToOldSpacePageVisitor::Move(p);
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
                let space = Heap::paged_new_space((*this).heap_);
                if PagedNewSpace::ShouldReleaseEmptyPage(space) {
                    Self::ReleasePage(this, PagedNewSpace::paged_space(space) as *mut PagedSpaceBase, p);
                } else {
                    Sweeper::SweepEmptyNewSpacePage((*this).sweeper_, p);
                }
            }
        }
        __Cr_vector_NormalPage_ptr_f8e8a::clear(&raw mut (*this).new_space_evacuation_pages_);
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
        vector_LargePage_ptr::clear(&raw mut (*this).promoted_large_pages_);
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
        __Cr_vector_NormalPage_ptr_f8e8a::clear(&raw mut (*this).old_space_evacuation_pages_);
        (*this).compacting_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Evacuator {
    pub heap_: *mut Heap,
    // Locally cached collector data.
    pub local_allocator_: EvacuationAllocator,
    pub record_visitor_: RecordMigratedSlotVisitor,
    // Visitors for the corresponding spaces.
    pub new_space_visitor_: EvacuateNewSpaceVisitor,
    pub new_to_old_page_visitor_: EvacuateNewToOldSpacePageVisitor,
    pub old_space_visitor_: EvacuateOldSpaceVisitor,
    // Book keeping info.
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
        if BasePage::owner_identity(metadata as *const BasePage) as i32 == NEW_SPACE as i32 {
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
        let mut success: bool = false;
        {
            let _timed_scope = rt::scoped(TimedScope::new(&raw mut evacuation_time));
            success = Self::RawEvacuatePage(this, page);
        }
        Self::ReportCompactionProgress(this, evacuation_time, saved_live_bytes);
        if (*v8_flags.p()).trace_evacuation.to_bool() {
            let chunk = BasePage::Chunk(page as *mut BasePage);
            PrintIsolate(Heap::isolate((*this).heap_) as *mut rt::c_void, c"evacuation[%p]: page=%p new_space=%d page_evacuation=%d executable=%d can_promote=%d live_bytes=%ld time=%f success=%d\n".as_ptr(), rt::va!(this as *mut rt::c_void, page as *mut rt::c_void, MemoryChunk::InNewSpace(chunk) as i32, BasePage::will_be_promoted(page as *const BasePage) as i32, BasePage::is_executable(page as *const BasePage) as i32, if !Heap::new_space((*this).heap_).is_null() && MemoryChunk::InNewSpace(chunk) {
                let this_1 = Heap::new_space((*this).heap_) as *const NewSpace;
                ((**(this_1 as *const *const NewSpace_vtable)).IsPromotionCandidate)(this_1, page)
            } else { false } as i32, saved_live_bytes, evacuation_time, success as i32));
        }
    }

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
    pub unsafe fn VisitMarkedObjects_EvacuateNewSpaceVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateNewSpaceVisitor,
        failed_object: *mut Tagged_HeapObject,
    ) -> bool {
        let mut range_1 = LiveObjectRange_0::new(page);
        let mut begin_1 = LiveObjectRange_0::begin(&raw mut range_1);
        let end_1 = LiveObjectRange_0::end(&raw mut range_1);
        while LiveObjectRange_0_iterator::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_0_iterator::op_deref(&raw mut begin_1);
            let object: *mut Tagged_HeapObject = get_0_4e2f(&raw mut parts);
            let size: *mut SafeHeapObjectSize = get_1_d657(&raw mut parts);
            if !EvacuateNewSpaceVisitor::Visit(visitor, *object, *size) {
                *failed_object = *object;
                return false;
            }
            LiveObjectRange_0_iterator::op_inc(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn VisitMarkedObjects_EvacuateOldSpaceVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateOldSpaceVisitor,
        failed_object: *mut Tagged_HeapObject,
    ) -> bool {
        let mut range_1 = LiveObjectRange_0::new(page);
        let mut begin_1 = LiveObjectRange_0::begin(&raw mut range_1);
        let end_1 = LiveObjectRange_0::end(&raw mut range_1);
        while LiveObjectRange_0_iterator::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_0_iterator::op_deref(&raw mut begin_1);
            let object: *mut Tagged_HeapObject = get_0_4e2f(&raw mut parts);
            let size: *mut SafeHeapObjectSize = get_1_d657(&raw mut parts);
            if !EvacuateOldSpaceVisitor::Visit(visitor, *object, *size) {
                *failed_object = *object;
                return false;
            }
            LiveObjectRange_0_iterator::op_inc(&raw mut begin_1);
        }
        true
    }

    pub unsafe fn VisitMarkedObjectsNoFail_EvacuateNewToOldSpacePageVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateNewToOldSpacePageVisitor,
    ) {
        let mut range_1 = LiveObjectRange_0::new(page);
        let mut begin_1 = LiveObjectRange_0::begin(&raw mut range_1);
        let end_1 = LiveObjectRange_0::end(&raw mut range_1);
        while LiveObjectRange_0_iterator::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_0_iterator::op_deref(&raw mut begin_1);
            let object: *mut Tagged_HeapObject = get_0_4e2f(&raw mut parts);
            let size: *mut SafeHeapObjectSize = get_1_d657(&raw mut parts);
            let success = EvacuateNewToOldSpacePageVisitor::Visit(visitor, *object, *size);
            LiveObjectRange_0_iterator::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn VisitMarkedObjectsNoFail_EvacuateRecordOnlyVisitor(
        page: *mut NormalPage,
        visitor: *mut EvacuateRecordOnlyVisitor,
    ) {
        let mut range_1 = LiveObjectRange_0::new(page);
        let mut begin_1 = LiveObjectRange_0::begin(&raw mut range_1);
        let end_1 = LiveObjectRange_0::end(&raw mut range_1);
        while LiveObjectRange_0_iterator::op_ne(&raw const begin_1, end_1) {
            let mut parts = LiveObjectRange_0_iterator::op_deref(&raw mut begin_1);
            let object: *mut Tagged_HeapObject = get_0_4e2f(&raw mut parts);
            let size: *mut SafeHeapObjectSize = get_1_d657(&raw mut parts);
            let success = EvacuateRecordOnlyVisitor::Visit(visitor, *object, *size);
            LiveObjectRange_0_iterator::op_inc(&raw mut begin_1);
        }
    }
}

impl Evacuator {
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
                    let success = EvacuateNewToOldSpacePageVisitor::Visit(
                        &raw mut (*this).new_to_old_page_visitor_,
                        object,
                        SafeHeapObjectSize::base_new_u32_ref_d5f9d(HeapObject::Size(object.op_arrow()) as u32),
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
    pub remaining_evacuation_items_: atomic_usize,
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
        vector_b750::dtor(&raw mut (*this).evacuation_items_);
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
        (*this).evacuation_items_ = vector_b750::new_vector_b750_ref(evacuation_items);
        (*this).remaining_evacuation_items_ =
            atomic_usize::new_usize(vector_b750::size(&raw const (*this).evacuation_items_));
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
        let evacuator: *mut Evacuator = (*vector_unique_ptr_Evacuator::op_index(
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
        while __atomic_base_usize_0::load(
            &raw const (*this).remaining_evacuation_items_.base.base,
            memory_order_relaxed,
        ) > 0
        {
            let mut index = IndexGenerator::GetNext(&raw mut (*this).generator_);
            if !index.__Cr_to_bool_const_8ddb6() {
                return;
            }
            let mut i = *optional_usize::__Cr_op_deref_ab5e7(&raw mut index);
            while i < vector_b750::size(&raw const (*this).evacuation_items_) {
                let work_item: *mut pair_ParallelWorkItem_MutablePage_ptr =
                    vector_b750::op_index(&raw mut (*this).evacuation_items_, i);
                if !ParallelWorkItem::TryAcquire(&raw mut (*work_item).first) {
                    break;
                }
                Evacuator::EvacuatePage(evacuator, (*work_item).second);
                if __atomic_base_usize_1::fetch_sub(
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
        let mut wanted_num_workers: usize =
            __atomic_base_usize_0::load(&raw const (*this).remaining_evacuation_items_.base.base, memory_order_relaxed)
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
    let mut profiling_observer = optional_ProfilingMigrationObserver::new();
    let _profiling_observer = rt::guard(&raw mut profiling_observer);
    if Isolate::log_object_relocation(Heap::isolate(heap)) {
        optional_ProfilingMigrationObserver::emplace_Heap_ptr_ref_0(&raw mut profiling_observer, &raw mut heap);
    }
    let mut evacuators = vector_unique_ptr_Evacuator::new();
    let _evacuators = rt::guard(&raw mut evacuators);
    let wanted_num_tasks = NumberOfParallelCompactionTasks(heap);
    for _ in 0..wanted_num_tasks {
        let mut evacuator = make_unique_Evacuator_Heap_ptr_ref_0(heap);
        let _evacuator = rt::guard(&raw mut evacuator);
        if optional_ProfilingMigrationObserver::to_bool(&raw const profiling_observer) {
            Evacuator::AddObserver(
                evacuator.op_arrow(),
                optional_ProfilingMigrationObserver::value(&raw mut profiling_observer) as *mut MigrationObserver,
            );
        }
        vector_unique_ptr_Evacuator::push_back(&raw mut evacuators, &raw mut evacuator);
    }
    let mut page_evacuation_job =
        make_unique_10e4(Heap::isolate(heap), collector, &raw mut evacuators, evacuation_items);
    let _page_evacuation_job = rt::guard(&raw mut page_evacuation_job);
    {
        rt::temp!(t_2, unique_ptr_JobHandle);
        *t_2.p() = Platform::CreateJob(
            V8::GetCurrentPlatform(),
            task_priority::kUserBlocking,
            __Cr_unique_ptr_JobTask_1a2db::new_a8df(&raw mut page_evacuation_job),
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

// NewSpacePages with more live bytes than this threshold qualify for fast
// evacuation.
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
    let should_move_page: bool = ((*v8_flags.p()).page_promotion.to_bool()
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
    }).wrapping_add(1), live_bytes, optional_f64::value_or_i32(&mut GCTracer::CompactionSpeedInBytesPerMillisecond(Heap::tracer(Isolate::heap(isolate))), &mut 0), aborted_pages));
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
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        let object: Tagged_Object = p.op_deref();
        if !object.base.IsHeapObject() {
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
        if BasePage::owner_identity(page as *const BasePage) as i32 == NEW_SPACE as i32 {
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
        let force_page_promotion: bool =
            Heap::IsGCWithStack((*this).heap_) && !(*v8_flags.p()).compact_with_stack.to_bool();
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
        let mut begin_2 = raw_hash_set_FlatHashSetPolicy_NormalPage_ptr::begin(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
        );
        let end_2 = raw_hash_set_FlatHashSetPolicy_NormalPage_ptr::end(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
        );
        while container_internal_op_ne_iterator_ref_iterator_ref_ceb67(&raw const begin_2, &raw const end_2) {
            let mut page = *raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_iterator::op_deref(&raw const begin_2);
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
        for mut page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).new_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).new_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                continue;
            }
            live_bytes =
                (live_bytes as usize).wrapping_add(MutablePage::live_bytes(page as *const MutablePage)) as isize;
            vector_b750::emplace_back_ParallelWorkItem_07a4(
                &raw mut evacuation_items,
                &mut ParallelWorkItem::new(),
                &raw mut page,
            );
        }
        for mut page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).old_space_evacuation_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).old_space_evacuation_pages_).__i_,
        ) {
            if BasePage::evacuation_was_aborted(page as *const BasePage) {
                continue;
            }
            live_bytes =
                (live_bytes as usize).wrapping_add(MutablePage::live_bytes(page as *const MutablePage)) as isize;
            vector_b750::emplace_back_ParallelWorkItem_07a4(
                &raw mut evacuation_items,
                &mut ParallelWorkItem::new(),
                &raw mut page,
            );
        }
        // Promote young generation large objects.
        let new_lo_space = Heap::new_lo_space((*this).heap_);
        if !new_lo_space.is_null() {
            let mut it = LargeObjectSpace::begin(new_lo_space as *mut LargeObjectSpace);
            while it.op_ne(LargeObjectSpace::end(new_lo_space as *mut LargeObjectSpace)) {
                let mut current = LargePageIterator::op_deref(&mut LargePageIterator::op_post_inc(&raw mut it, 0));
                let object = LargePage::GetObject(current);
                if (*(*this).marking_state_).base.IsMarked(object) {
                    OldLargeObjectSpace::PromoteNewLargeObject(Heap::lo_space((*this).heap_), current);
                    BasePage::set_will_be_promoted(current as *mut BasePage, true);
                    vector_LargePage_ptr::__Cr_push_back_LargePage_ptr_ref_c58cf(
                        &raw mut (*this).promoted_large_pages_,
                        &raw const current,
                    );
                    vector_b750::emplace_back_ParallelWorkItem_f9be(
                        &raw mut evacuation_items,
                        &mut ParallelWorkItem::new(),
                        &raw mut current,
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
                &mut rt::scoped(vector_b750::new_vector_b750_ref(&raw mut evacuation_items)).0,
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
        if object.base.IsHeapObject() {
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
    pub remaining_updating_items_: atomic_usize,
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
        vector_unique_ptr_UpdatingItem::dtor(&raw mut (*this).updating_items_);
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
        (*this).updating_items_ =
            vector_unique_ptr_UpdatingItem::new_vector_unique_ptr_UpdatingItem_ref(updating_items);
        (*this).remaining_updating_items_ =
            atomic_usize::new_usize(vector_unique_ptr_UpdatingItem::size(&raw const (*this).updating_items_));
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
        while __atomic_base_usize_0::load(&raw const (*this).remaining_updating_items_.base.base, memory_order_relaxed)
            > 0
        {
            let mut index = IndexGenerator::GetNext(&raw mut (*this).generator_);
            if !index.__Cr_to_bool_const_8ddb6() {
                return;
            }
            let mut i = *optional_usize::__Cr_op_deref_ab5e7(&raw mut index);
            while i < vector_unique_ptr_UpdatingItem::size(&raw const (*this).updating_items_) {
                let work_item: *mut unique_ptr_UpdatingItem =
                    vector_unique_ptr_UpdatingItem::op_index(&raw mut (*this).updating_items_, i);
                if !ParallelWorkItem::TryAcquire(&raw mut (*(*work_item).op_arrow()).base) {
                    break;
                }
                let this_1 = (*work_item).op_arrow();
                RememberedSetUpdatingItem::Process(this_1 as *mut RememberedSetUpdatingItem);
                if __atomic_base_usize_1::fetch_sub(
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
        let items =
            __atomic_base_usize_0::load(&raw const (*this).remaining_updating_items_.base.base, memory_order_relaxed);
        if !(*v8_flags.p()).parallel_pointer_update.to_bool()
            || !MarkCompactCollector::UseBackgroundThreadsInCycle((*this).collector_)
        {
            return items.min(1);
        }
        let kMaxPointerUpdateTasks: usize = 8;
        let max_concurrency: usize = kMaxPointerUpdateTasks.min(items);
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
        if !slot.load_PtrComprCageBase(cage_base).base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
            return;
        }
        if HeapLayout::InWritableSharedSpace(heap_object) {
            RememberedSet_3::Insert_1(page, BasePage::Offset(page as *const BasePage, slot.base.address()));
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
            RememberedSet_3::InsertTyped(page, slot_type, offset as u32);
        }
    }

    #[inline]
    pub unsafe fn CheckAndUpdateOldToNewSlot_CompressedMaybeObjectSlot(
        this: *mut Self,
        slot: CompressedMaybeObjectSlot,
        cage_base: PtrComprCageBase,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if !slot.op_deref().base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
            return;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return;
        }
        if !FlagValues::sticky_mark_bits.to_bool() {}
        UpdateSlot_CompressedMaybeObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn CheckAndUpdateOldToNewSlot_FullMaybeObjectSlot(
        this: *mut Self,
        slot: FullMaybeObjectSlot,
        cage_base: PtrComprCageBase,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if !slot.op_deref().base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
            return;
        }
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            return;
        }
        if !FlagValues::sticky_mark_bits.to_bool() {}
        UpdateSlot_FullMaybeObjectSlot(cage_base, slot);
    }

    #[inline]
    pub unsafe fn UpdateUntypedPointers(this: *mut Self) {
        Self::UpdateUntypedOldToNewPointers_0(this);
        Self::UpdateUntypedOldToNewPointers_1(this);
        Self::UpdateUntypedOldToOldPointers(this);
        Self::UpdateUntypedTrustedToCodePointers(this);
        Self::UpdateUntypedTrustedToTrustedPointers(this);
    }

    #[inline]
    pub unsafe fn UpdateUntypedOldToNewPointers_0(this: *mut Self) {
        if MutablePage::slot_set_0_1((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        // Marking bits are cleared already when the page is already swept. This
        // is fine since in that case the sweeper has already removed dead invalid
        // objects as well.
        RememberedSet_0::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_87e39(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda { this_: this, cage_base },
            BasicSlotSet_4::KEEP_EMPTY_BUCKETS,
        );
        // Full GCs will empty new space, so [old_to_new_type] is empty.
        MutablePage::ReleaseSlotSet((*this).page_, 0);
    }

    #[inline]
    pub unsafe fn UpdateUntypedOldToNewPointers_1(this: *mut Self) {
        if MutablePage::slot_set_1_1((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        // Marking bits are cleared already when the page is already swept. This
        // is fine since in that case the sweeper has already removed dead invalid
        // objects as well.
        RememberedSet_1::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_fecf5(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda { this_: this, cage_base },
            BasicSlotSet_4::KEEP_EMPTY_BUCKETS,
        );
        // Full GCs will empty new space, so [old_to_new_type] is empty.
        MutablePage::ReleaseSlotSet((*this).page_, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda {
    pub this_: *mut RememberedSetUpdatingItem,
    pub cage_base: PtrComprCageBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda {
    pub this_: *mut RememberedSetUpdatingItem,
    pub cage_base: PtrComprCageBase,
}

impl RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_0_Lambda {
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

impl RememberedSetUpdatingItem_UpdateUntypedOldToNewPointers_1_Lambda {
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
        if MutablePage::slot_set_2_1((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        if BasePage::is_executable((*this).page_ as *const BasePage) {
            // When updating pointer in an InstructionStream (in particular, the
            // pointer to relocation info), we need to use WriteProtectedSlots that
            // ensure that the code page is unlocked.
            let mut jit_page = rt::room!(WritableJitPage);
            WritableJitPage::ctor(
                &raw mut jit_page,
                BasePage::area_start((*this).page_ as *const BasePage),
                BasePage::area_size((*this).page_ as *const BasePage),
            );
            let _jit_page = rt::guard(&raw mut jit_page);
            RememberedSet_2::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_e946a(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5287 {
                    jit_page: &raw mut jit_page,
                    cage_base: &raw const cage_base,
                },
                BasicSlotSet_4::KEEP_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet_2::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_41619(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedOldToOldPointers_Lambda_5300 {
                    cage_base: &raw const cage_base,
                    this_: this,
                },
                BasicSlotSet_4::KEEP_EMPTY_BUCKETS,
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
            WriteProtectedSlot_CompressedObjectSlot::new(&raw mut jit_allocation, slot.base.address()),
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
        if MutablePage::slot_set_4_1((*this).page_).is_null() {
            return;
        }
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            OutsideSandbox(BasePage::ChunkAddress((*this).page_ as *const BasePage)),
            V8_Fatal,
            c"OutsideSandbox(page_->ChunkAddress())"
        );
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        let code_cage_base = PtrComprCageBase::new(Isolate::code_cage_base(Heap::isolate((*this).heap_)));
        RememberedSet_4::Iterate_0_Lambda(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateUntypedTrustedToCodePointers_Lambda {
                cage_base,
                code_cage_base,
                isolate: IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
            },
            BasicSlotSet_4::FREE_EMPTY_BUCKETS,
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
            InstructionStreamSlot::new(slot.base.address()),
        );
        // Always keep slot since all slots are dropped at once after
        // iteration.
        KEEP_SLOT
    }
}

impl RememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn UpdateUntypedTrustedToTrustedPointers(this: *mut Self) {
        if MutablePage::slot_set_5_1((*this).page_).is_null() {
            return;
        }
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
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
            let mut jit_page = rt::room!(WritableJitPage);
            WritableJitPage::ctor(
                &raw mut jit_page,
                BasePage::area_start((*this).page_ as *const BasePage),
                BasePage::area_size((*this).page_ as *const BasePage),
            );
            let _jit_page = rt::guard(&raw mut jit_page);
            RememberedSet_5::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_f9538(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5377 {
                    jit_page: &raw mut jit_page,
                    unused_cage_base: &raw const unused_cage_base,
                },
                BasicSlotSet_4::FREE_EMPTY_BUCKETS,
            );
        } else {
            RememberedSet_5::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_d15b2(
                (*this).page_,
                RememberedSetUpdatingItem_UpdateUntypedTrustedToTrustedPointers_Lambda_5391 {
                    unused_cage_base: &raw const unused_cage_base,
                },
                BasicSlotSet_4::FREE_EMPTY_BUCKETS,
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
            WriteProtectedSlot_ProtectedPointerSlot::new(&raw mut jit_allocation, slot.base.address()),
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
        let mut jit_page = rt::room!(WritableJitPage);
        ThreadIsolation::LookupWritableJitPage(
            &raw mut jit_page,
            BasePage::area_start((*this).page_ as *const BasePage),
            BasePage::area_size((*this).page_ as *const BasePage),
        );
        let _jit_page = rt::guard(&raw mut jit_page);
        Self::UpdateTypedOldToNewPointers(this, &raw mut jit_page);
        Self::UpdateTypedOldToOldPointers(this, &raw mut jit_page);
    }

    #[inline]
    pub unsafe fn UpdateTypedOldToNewPointers(this: *mut Self, jit_page: *mut WritableJitPage) {
        if MutablePage::typed_slot_set_0_1((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        let check_and_update_old_to_new_slot_fn =
            RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5424 { this_: this, cage_base };
        RememberedSet_0::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_dcdcc(
            (*this).page_,
            RememberedSetUpdatingItem_UpdateTypedOldToNewPointers_Lambda_5430 {
                this_: this,
                check_and_update_old_to_new_slot_fn: &raw const check_and_update_old_to_new_slot_fn,
                jit_page,
            },
        );
        // Full GCs will empty new space, so OLD_TO_NEW is empty.
        MutablePage::ReleaseTypedSlotSet((*this).page_, OLD_TO_NEW);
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
        if MutablePage::typed_slot_set_2_1((*this).page_).is_null() {
            return;
        }
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Heap::isolate((*this).heap_));
        RememberedSet_2::IterateTyped_Lambda(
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

pub unsafe fn CollectRememberedSetUpdatingItems_CodeLargeObjectSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut CodeLargeObjectSpace,
) {
    let range_1: *mut CodeLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = LargePageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_CodeSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut CodeSpace,
) {
    let range_1: *mut CodeSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = PageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_OldLargeObjectSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut OldLargeObjectSpace,
) {
    let range_1: *mut OldLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = LargePageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_OldSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut OldSpace,
) {
    let range_1: *mut OldSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = PageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_SharedLargeObjectSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut SharedLargeObjectSpace,
) {
    let range_1: *mut SharedLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = LargePageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_SharedSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut SharedSpace,
) {
    let range_1: *mut SharedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = PageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_SharedTrustedLargeObjectSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut SharedTrustedLargeObjectSpace,
) {
    let range_1: *mut SharedTrustedLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = LargePageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_SharedTrustedSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut SharedTrustedSpace,
) {
    let range_1: *mut SharedTrustedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = PageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_TrustedLargeObjectSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut TrustedLargeObjectSpace,
) {
    let range_1: *mut TrustedLargeObjectSpace = space;
    let mut begin_1 = LargeObjectSpace::begin(range_1 as *mut LargeObjectSpace);
    let end_1 = LargeObjectSpace::end(range_1 as *mut LargeObjectSpace);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = LargePageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        LargePageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CollectRememberedSetUpdatingItems_TrustedSpace(
    items: *mut vector_unique_ptr_UpdatingItem,
    space: *mut TrustedSpace,
) {
    let range_1: *mut TrustedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        'next: {
            let page = PageIterator::op_deref(&raw mut begin_1) as *mut MutablePage;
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
                    &mut rt::scoped(make_unique_854c(BaseSpace::heap(space as *const BaseSpace), page)).0,
                );
            }
        }
        PageIterator::op_inc(&raw mut begin_1);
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
                EnumSet_SkipRoot { bits_: 769 },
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
            CollectRememberedSetUpdatingItems_OldSpace(&raw mut updating_items, Heap::old_space((*this).heap_));
            CollectRememberedSetUpdatingItems_CodeSpace(&raw mut updating_items, Heap::code_space((*this).heap_));
            if !Heap::shared_space((*this).heap_).is_null() {
                CollectRememberedSetUpdatingItems_SharedSpace(
                    &raw mut updating_items,
                    Heap::shared_space((*this).heap_),
                );
            }
            CollectRememberedSetUpdatingItems_OldLargeObjectSpace(
                &raw mut updating_items,
                Heap::lo_space((*this).heap_),
            );
            CollectRememberedSetUpdatingItems_CodeLargeObjectSpace(
                &raw mut updating_items,
                Heap::code_lo_space((*this).heap_),
            );
            if !Heap::shared_lo_space((*this).heap_).is_null() {
                CollectRememberedSetUpdatingItems_SharedLargeObjectSpace(
                    &raw mut updating_items,
                    Heap::shared_lo_space((*this).heap_),
                );
            }
            CollectRememberedSetUpdatingItems_TrustedSpace(&raw mut updating_items, Heap::trusted_space((*this).heap_));
            CollectRememberedSetUpdatingItems_TrustedLargeObjectSpace(
                &raw mut updating_items,
                Heap::trusted_lo_space((*this).heap_),
            );
            if !Heap::shared_trusted_space((*this).heap_).is_null() {
                CollectRememberedSetUpdatingItems_SharedTrustedSpace(
                    &raw mut updating_items,
                    Heap::shared_trusted_space((*this).heap_),
                );
            }
            if !Heap::shared_trusted_lo_space((*this).heap_).is_null() {
                CollectRememberedSetUpdatingItems_SharedTrustedLargeObjectSpace(
                    &raw mut updating_items,
                    Heap::shared_trusted_lo_space((*this).heap_),
                );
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
                        &mut rt::scoped(make_unique_fa98((*this).heap_, page)).0,
                    );
                }
            }
            let mut pointers_updating_job =
                make_unique_5c65(Heap::isolate((*this).heap_), this, &raw mut updating_items);
            let _pointers_updating_job = rt::guard(&raw mut pointers_updating_job);
            {
                rt::temp!(t_2, unique_ptr_JobHandle);
                *t_2.p() = Platform::CreateJob(
                    V8::GetCurrentPlatform(),
                    task_priority::kUserBlocking,
                    __Cr_unique_ptr_JobTask_1a2db::new_fc1d(&raw mut pointers_updating_job),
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
        let mut chunk_iterator = rt::room!(MemoryChunkIterator);
        MemoryChunkIterator::ctor(&raw mut chunk_iterator, Isolate::heap(client));
        let _chunk_iterator = rt::guard(&raw mut chunk_iterator);
        while MemoryChunkIterator::HasNext(&raw mut chunk_iterator) {
            let page = MemoryChunkIterator::Next(&raw mut chunk_iterator);
            let slot_count =
                RememberedSet_3::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_3ea18(
                    page,
                    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5617 { cage_base },
                    BasicSlotSet_4::FREE_EMPTY_BUCKETS,
                );
            let owner = BasePage::owner_identity(page as *const BasePage);
            if slot_count == 0 || owner as i32 == NEW_SPACE as i32 || owner as i32 == NEW_LO_SPACE as i32 {
                MutablePage::ReleaseSlotSet(page, OLD_TO_SHARED);
            }
            let unused_cage_base = PtrComprCageBase::new(kNullAddress);
            let protected_slot_count =
                RememberedSet_6::internal_Iterate_0_Lambda_MutablePage_ptr_Lambda_EmptyBucketMode_194_9b616(
                    page,
                    MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5632 { unused_cage_base },
                    BasicSlotSet_4::FREE_EMPTY_BUCKETS,
                );
            if protected_slot_count == 0 {
                MutablePage::ReleaseSlotSet(page, TRUSTED_TO_SHARED_TRUSTED);
            }
            if !BasePage::is_executable(page as *const BasePage) {
                continue;
            }
            let mut jit_page = rt::room!(WritableJitPage);
            ThreadIsolation::LookupWritableJitPage(
                &raw mut jit_page,
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage),
            );
            let _jit_page = rt::guard(&raw mut jit_page);
            let typed_slot_count = RememberedSet_3::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_94390(
                page,
                MarkCompactCollector_UpdatePointersInClientHeap_Lambda_5649 {
                    this_: this,
                    jit_page: &raw mut jit_page,
                },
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
        let protected_slot = ProtectedPointerSlot::new(slot.base.address());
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
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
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
    pub unsafe fn call(this: *const Self, content: usize) -> Tagged_ExposedTrustedObject {
        let heap_obj =
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(content), SourceLocation::CurrentIfDebug());
        let map_word = HeapObject::map_word_RelaxedLoadTag(heap_obj.op_arrow(), kRelaxedLoad);
        if !map_word.IsForwardingAddress() {
            return Tagged_ExposedTrustedObject::new();
        }
        let relocated_object: Tagged_HeapObject = map_word.ToForwardingAddress(heap_obj);
        TrustedCast_cd9e(relocated_object, SourceLocation::CurrentIfDebug())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683 {
    pub process_entry: MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673,
}

impl MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5683 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: *mut TrustedPointerTable, space: *mut ExternalEntityTable_cae5_Space) {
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
    pub unsafe fn call(this: *const Self, handle: JSDispatchHandle) {
        let code_address = JSDispatchTable::GetCodeAddress((*this).jdt, handle);
        let entrypoint_address = JSDispatchTable::GetEntrypoint((*this).jdt, handle);
        let relocated_code = Tagged_TrustedObject::new_ExposedTrustedObject(
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5673::call((*this).process_entry, code_address),
        );
        let code_object_was_relocated: bool = !relocated_code.base.is_null();
        let mut code = TrustedCast_Code_Object_Tagged(
            if code_object_was_relocated {
                Tagged_Object::new_TaggedImpl_1_usize(relocated_code.base.base)
            } else {
                Tagged_Object::new_usize(code_address)
            },
            SourceLocation::CurrentIfDebug(),
        );
        let instruction_stream_was_relocated: bool = Code::instruction_start(code.op_arrow()) != entrypoint_address;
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
    pub code: *mut Tagged_Code,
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
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        vector_pair_usize_NormalPage_ptr::push_back(
            &raw mut (*this).aborted_evacuation_candidates_due_to_oom_,
            &mut make_pair_usize_ref_NormalPage_ptr_ref(failed_start, page),
        );
    }

    pub unsafe fn ReportAbortedEvacuationCandidateDueToFlags(this: *mut Self, page: *mut NormalPage) {
        if BasePage::evacuation_was_aborted(page as *const BasePage) {
            // There could be multiple references leading to pages that should be
            // aborted.
            return;
        }
        NormalPage::AbortEvacuation(page);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_NormalPage_ptr_ref_3f674(
            &raw mut (*this).aborted_evacuation_candidates_due_to_flags_,
            &raw const page,
        );
    }

    pub unsafe fn ReportAbortedEvacuationCandidateDueToRunningCode(this: *mut Self, page: *mut NormalPage) {
        raw_hash_set_FlatHashSetPolicy_NormalPage_ptr::insert(
            &raw mut (*this).aborted_evacuation_candidates_due_to_running_code_.base,
            page,
        );
    }
}

pub unsafe fn ReRecordPage(heap: *mut Heap, failed_start: usize, page: *mut NormalPage) {
    // Remove mark bits in evacuated area.
    MarkingBitmap::ClearRange_1(
        MutablePage::marking_bitmap(page as *mut MutablePage),
        MarkingBitmap::AddressToIndex(BasePage::area_start(page as *const BasePage)),
        MarkingBitmap::LimitAddressToIndex(failed_start),
    );
    // Remove outdated slots.
    RememberedSet_0::RemoveRange(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        BasicSlotSet_4::FREE_EMPTY_BUCKETS,
    );
    RememberedSet_0::RemoveRangeTyped(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
    );
    RememberedSet_1::RemoveRange(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        BasicSlotSet_4::FREE_EMPTY_BUCKETS,
    );
    RememberedSet_3::RemoveRange(
        page as *mut MutablePage,
        BasePage::area_start(page as *const BasePage),
        failed_start,
        BasicSlotSet_4::FREE_EMPTY_BUCKETS,
    );
    RememberedSet_3::RemoveRangeTyped(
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
}

impl MarkCompactCollector {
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
        let aborted_pages: usize =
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
        while it.op_ne(PagedSpaceBase::end(paged_space as *mut PagedSpaceBase)) {
            let p = PageIterator::op_deref(&mut PageIterator::op_post_inc(&raw mut it, 0));
            if MutablePage::live_bytes(p as *const MutablePage) > 0 {
                // Non-empty pages will be evacuated/promoted.
                continue;
            }
            if PagedSpaceForNewSpace::ShouldReleaseEmptyPage(paged_space) {
                Self::ReleasePage(this, paged_space as *mut PagedSpaceBase, p);
            } else {
                __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_NormalPage_ptr_ref_3f674(
                    &raw mut (*this).empty_new_space_pages_to_be_swept_,
                    &raw const p,
                );
            }
        }
    }

    pub unsafe fn ResetAndRelinkBlackAllocatedPage(this: *mut Self, space: *mut PagedSpace, page: *mut NormalPage) {
        let mut scope = optional_RwxMemoryWriteScope::new();
        let _scope = rt::guard(&raw mut scope);
        if BasePage::is_executable(page as *const BasePage) {
            optional_RwxMemoryWriteScope::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_1ef07(
                &raw mut scope,
                c"For writing flags.".as_ptr() as *const [i8; 19],
            );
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
        let mut unused_page_present: bool = false;
        let sweeper = Heap::sweeper((*this).heap_);
        // Loop needs to support deletion if live bytes == 0 for a page.
        let mut it = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
        while it.op_ne(PagedSpaceBase::end(space as *mut PagedSpaceBase)) {
            let p = PageIterator::op_deref(&mut PageIterator::op_post_inc(&raw mut it, 0));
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
        if FlagValues::sticky_mark_bits.to_bool()
            && BaseSpace::identity(space as *const BaseSpace) as i32 == OLD_SPACE as i32
        {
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
    if BaseSpace::identity(space as *const BaseSpace) as i32 == LO_SPACE as i32 {
        return true;
    }
    // Old-to-new slots may also point to shared spaces. Delay releasing so that
    // updating slots in dead old objects can access the dead shared objects.
    if BaseSpace::identity(space as *const BaseSpace) as i32 == SHARED_LO_SPACE as i32 {
        return true;
    }
    false
}

impl MarkCompactCollector {
    pub unsafe fn SweepLargeSpace(this: *mut Self, space: *mut LargeObjectSpace) {
        let mut surviving_object_size: usize = 0;
        let delay_freeing = ShouldDelayFreeingEmptyPages(space);
        let add_to_pool: bool = (*v8_flags.p()).large_page_pool.to_bool()
            && BaseSpace::identity(space as *const BaseSpace) as i32 == NEW_LO_SPACE as i32;
        let mut free_mode: MemoryAllocator_FreeMode = 0;
        if add_to_pool {
            free_mode = memory_allocator_free_mode::kDelayThenPool;
        } else if delay_freeing {
            free_mode = memory_allocator_free_mode::kDelayThenRelease;
        } else {
            free_mode = memory_allocator_free_mode::kImmediately;
        }
        let mut it = LargeObjectSpace::begin(space);
        while it.op_ne(LargeObjectSpace::end(space)) {
            let current = LargePageIterator::op_deref(&mut LargePageIterator::op_post_inc(&raw mut it, 0));
            let object = LargePage::GetObject(current);
            if !(*(*this).marking_state_).base.IsMarked(object) {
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

    pub unsafe fn VisitRunningCode(
        this: *mut Self,
        code_slot: FullObjectSlot,
        istream_or_smi_zero_slot: FullObjectSlot,
    ) {
        let istream_or_smi_zero: Tagged_Object = istream_or_smi_zero_slot.op_deref();
        let code = TrustedCast_Code_Object_Tagged(code_slot.op_deref(), SourceLocation::CurrentIfDebug());
        // We must not remove deoptimization literals which may be needed in
        // order to successfully deoptimize.
        Code::IterateDeoptimizationLiterals(code.op_arrow(), this as *mut RootVisitor);
        if istream_or_smi_zero.base.op_ne_1_usize(Smi::zero().base) {
            let istream =
                TrustedCast_InstructionStream_Object_Tagged(istream_or_smi_zero, SourceLocation::CurrentIfDebug());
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

// Collector for young and old generation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCompactCollector {
    pub heap_: *mut Heap,
    pub mutex_: Mutex,
    pub page_parallel_job_semaphore_: Semaphore,
    pub uses_shared_heap_: bool,
    pub is_shared_space_isolate_: bool,
    // True if we are collecting slots to perform evacuation from evacuation
    // candidates.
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
    // Candidates for pages that should be evacuated.
    pub evacuation_candidates_: __Cr_vector_NormalPage_ptr_f8e8a,
    // Pages that are actually processed during evacuation.
    pub old_space_evacuation_pages_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub new_space_evacuation_pages_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub aborted_evacuation_candidates_due_to_oom_: vector_pair_usize_NormalPage_ptr,
    pub aborted_evacuation_candidates_due_to_flags_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub promoted_large_pages_: vector_LargePage_ptr,
    pub aborted_evacuation_candidates_due_to_running_code_: flat_hash_set_NormalPage_ptr_31cc,
    // Map which stores ephemeron pairs for the linear-time algorithm.
    pub key_to_values_: flat_hash_map_3705,
    pub marking_state_: *mut MarkingState,
    pub non_atomic_marking_state_: *mut NonAtomicMarkingState,
    pub sweeper_: *mut Sweeper,
    // Counts the number of major mark-compact collections. The counter is
    // incremented right after marking. This is used for:
    // - marking descriptor arrays. See NumberOfMarkedDescriptors. Only the lower
    //   two bits are used, so it is okay if this counter overflows and wraps
    //   around.
    pub epoch_: u32,
    // Bytecode flushing is disabled when the code coverage mode is changed. Since
    // that can happen while a GC is happening and we need the
    // code_flush_mode_ to remain the same through out a GC, we record this at
    // the start of each GC.
    pub code_flush_mode_: EnumSet_CodeFlushMode,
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
    pub const kUnresolved: i32 = 0;
    pub const kMarkedValue: i32 = 1;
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
    pub unsafe fn code_flush_mode(this: *const Self) -> EnumSet_CodeFlushMode { (*this).code_flush_mode_ }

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
