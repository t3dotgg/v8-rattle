// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/scavenger.cc, src/heap/scavenger.h

use crate::include::v8_callbacks::crash_key_size;
use crate::include::v8_internal::{MB, kArrayBufferExtensionTag};
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, Platform, Platform_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort___wrap_iter_pair_usize_usize_ptr;
use crate::lib::__atomic::atomic::{
    __atomic_base_bool_0, __atomic_base_usize_0, __atomic_base_usize_1, atomic_bool, atomic_usize,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_ca912, __Cr_source_location___impl_value_d88da, source_location,
};
use crate::lib::string_view::string_view;
use crate::src::base::enum_set::EnumSet_SkipRoot;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    AllocationSpace, GarbageCollector, NEW_LO_SPACE, NEW_SPACE, OLD_SPACE, SHARED_SPACE, TrustedPointerMode,
    compaction_space_kind, garbage_collector, kRelaxedLoad, kRelaxedStore, kTaggedSize, thread_kind,
};
use crate::src::copies::base::logging::CmpEQImpl_AllocationSpace_AllocationSpace;
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_19edd, __Cr_function_fn_667c0, __Cr_function_fn_e5c12,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_PinnedObjectEntry_ptr, __wrap_iter_pair_usize_usize_ptr,
    op_eq___wrap_iter_const_PinnedObjectEntry_ptr_ref, op_eq___wrap_iter_pair_usize_usize_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_5edb, make_unique_JobTask_c7b8, make_unique_ScavengerJobTask_8024,
    make_unique_Scavenger_d554, unique_ptr_JobHandle, unique_ptr_QuarantinedPageSweeper,
};
use crate::src::copies::lib::__optional::optional::{
    optional_AllocationType, optional_DisallowSandboxAccess, optional_RandomNumberGenerator, optional_Tagged_Object,
};
use crate::src::copies::lib::__utility::pair::{
    get_0_usize_usize, get_1_usize_usize, pair_0cf4, pair_ParallelWorkItem_MutablePage_ptr, pair_b12d,
};
use crate::src::copies::lib::__vector::vector::{
    PinnedObjects, vector_4946, vector_6a07, vector_b750, vector_pair_usize_usize, vector_unique_ptr_Scavenger,
};
use crate::src::copies::lib::tuple::{get_0_17f7, get_1_e628, get_2_58fe};
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_bbf4, __hash_map_iterator_3c02, __hash_map_iterator_e778,
    op_eq___hash_map_const_iterator_bbf4_ref, op_eq___hash_map_iterator_3c02_ref, op_eq___hash_map_iterator_e778_ref,
    unordered_map_5a3f, unordered_map_9342, unordered_map_MemoryChunk_ptr_0661,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_1c542, raw_hash_set_FlatHashSetPolicy_i32,
    raw_hash_set_FlatHashSetPolicy_i32_iterator,
};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferSweeper, array_buffer_sweeper_sweeping_type, array_buffer_sweeper_treat_all_young_as_promoted,
};
use crate::src::heap::base::basic_slot_set::{KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base::worklist::{
    Worklist_MutablePage_ptr_64, Worklist_MutablePage_ptr_64_Local, Worklist_ScavengedObjectListEntry_256,
    Worklist_ScavengedObjectListEntry_256_Local, Worklist_Tagged_EphemeronHashTable_128,
    Worklist_Tagged_EphemeronHashTable_128_Local, Worklist_Tagged_JSWeakRef_64, Worklist_Tagged_JSWeakRef_64_Local,
    Worklist_Tagged_WeakCell_64, Worklist_Tagged_WeakCell_64_Local,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitorBase_50d8;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::kDoNotLinkCategory;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope};
use crate::src::heap::heap::{
    ClearStaleLeftTrimmedPointerVisitor, Heap, Heap_StackScanMode, WeakObjectRetainer, heap_iterate_roots_mode,
    heap_stack_scan_mode,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    HeapVisitor_ScavengerCopiedObjectVisitor, HeapVisitor_ScavengerPromotedObjectVisitor, MaybeObjectSize,
    NewSpaceVisitor_ScavengerCopiedObjectVisitor, NewSpaceVisitor_ScavengerPromotedObjectVisitor,
};
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{MutablePage, OLD_TO_NEW};
use crate::src::heap::new_spaces::{NewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, OldSpace, PagedSpaceBase};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet_0, RememberedSet_1, RememberedSet_3, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::SlotType;
use crate::src::heap::spaces::{PageIterator, Space, Space_vtable};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapBlock, ZapValue};
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_JSWeakRef_HeapObject_Tagged, Cast_WeakCell_HeapObject_Tagged, Cast_ecb3,
    GCSafeCast_185c, GCSafeCast_62f9, GCSafeCast_8931, GCSafeCast_AccessorInfo, GCSafeCast_AllocationSite,
    GCSafeCast_ArrayList, GCSafeCast_AtomRegExpData, GCSafeCast_BigInt, GCSafeCast_ByteArray, GCSafeCast_BytecodeArray,
    GCSafeCast_BytecodeWrapper, GCSafeCast_CallSiteInfo, GCSafeCast_Cell, GCSafeCast_ClosureFeedbackCellArray,
    GCSafeCast_Code, GCSafeCast_CodeWrapper, GCSafeCast_ConsString, GCSafeCast_Context, GCSafeCast_ContextCell,
    GCSafeCast_CoverageInfo, GCSafeCast_CppGCManagedBase, GCSafeCast_CppHeapExternalObject, GCSafeCast_DataHandler,
    GCSafeCast_DebugInfo, GCSafeCast_DescriptorArray, GCSafeCast_DoubleStringCache, GCSafeCast_EmbedderDataArray,
    GCSafeCast_EphemeronHashTable, GCSafeCast_ExternalString, GCSafeCast_FeedbackCell, GCSafeCast_FeedbackMetadata,
    GCSafeCast_FeedbackVector, GCSafeCast_FixedArray, GCSafeCast_FixedDoubleArray, GCSafeCast_Foreign,
    GCSafeCast_FunctionTemplateInfo, GCSafeCast_HashSeedWrapper, GCSafeCast_HeapNumber, GCSafeCast_Hole,
    GCSafeCast_InstructionStream, GCSafeCast_InterceptorInfo, GCSafeCast_InterpreterData, GCSafeCast_IrRegExpData,
    GCSafeCast_JSArrayBuffer, GCSafeCast_JSDataViewOrRabGsabDataView, GCSafeCast_JSDate, GCSafeCast_JSExternalObject,
    GCSafeCast_JSFinalizationRegistry, GCSafeCast_JSFunction, GCSafeCast_JSGlobalProxy, GCSafeCast_JSObject,
    GCSafeCast_JSProxy, GCSafeCast_JSRegExp, GCSafeCast_JSTypedArray, GCSafeCast_JSWeakCollection,
    GCSafeCast_JSWeakRef, GCSafeCast_Map, GCSafeCast_MegaDomHandler, GCSafeCast_NativeContext,
    GCSafeCast_ObjectBoilerplateDescription, GCSafeCast_Oddball, GCSafeCast_OnHeapBasicBlockProfilerData,
    GCSafeCast_PreparseData, GCSafeCast_PropertyArray, GCSafeCast_PropertyCell, GCSafeCast_ProtectedFixedArray,
    GCSafeCast_ProtectedWeakFixedArray, GCSafeCast_PrototypeInfo, GCSafeCast_PrototypeSharedClosureInfo,
    GCSafeCast_RegExpBoilerplateDescription, GCSafeCast_RegExpData, GCSafeCast_RegExpDataWrapper,
    GCSafeCast_RegExpMatchInfo, GCSafeCast_ScopeInfo, GCSafeCast_ScriptContextTable, GCSafeCast_SeqOneByteString,
    GCSafeCast_SeqTwoByteString, GCSafeCast_SharedFunctionInfo, GCSafeCast_SharedFunctionInfoWrapper,
    GCSafeCast_SlicedString, GCSafeCast_SloppyArgumentsElements, GCSafeCast_SmallOrderedHashMap,
    GCSafeCast_SmallOrderedHashSet, GCSafeCast_SmallOrderedNameDictionary, GCSafeCast_SortState,
    GCSafeCast_SourceTextModule, GCSafeCast_SwissNameDictionary, GCSafeCast_Symbol, GCSafeCast_SyntheticModule,
    GCSafeCast_ThinString, GCSafeCast_TransitionArray, GCSafeCast_TrustedByteArray, GCSafeCast_TrustedFixedArray,
    GCSafeCast_TrustedForeign, GCSafeCast_TrustedWeakFixedArray, GCSafeCast_TurbofanBitsetType,
    GCSafeCast_TurbofanHeapConstantType, GCSafeCast_TurbofanOtherNumberConstantType, GCSafeCast_TurbofanRangeType,
    GCSafeCast_TurbofanUnionType, GCSafeCast_TurboshaftFloat64RangeType, GCSafeCast_TurboshaftFloat64SetType,
    GCSafeCast_TurboshaftWord32RangeType, GCSafeCast_TurboshaftWord32SetType, GCSafeCast_TurboshaftWord64RangeType,
    GCSafeCast_TurboshaftWord64SetType, GCSafeCast_UncompiledDataWithPreparseData, GCSafeCast_UninitializedHeapNumber,
    GCSafeCast_WasmArray, GCSafeCast_WasmCapiFunctionData, GCSafeCast_WasmContinuationObject, GCSafeCast_WasmCustomMap,
    GCSafeCast_WasmDispatchTable, GCSafeCast_WasmDispatchTableForImports, GCSafeCast_WasmExportedFunctionData,
    GCSafeCast_WasmFastApiCallData, GCSafeCast_WasmFuncRef, GCSafeCast_WasmGlobalObject, GCSafeCast_WasmImportData,
    GCSafeCast_WasmInstanceObject, GCSafeCast_WasmInternalFunction, GCSafeCast_WasmMemoryObject, GCSafeCast_WasmNull,
    GCSafeCast_WasmResumeData, GCSafeCast_WasmStackObject, GCSafeCast_WasmStringViewIter, GCSafeCast_WasmStruct,
    GCSafeCast_WasmSuspenderObject, GCSafeCast_WasmSuspendingObject, GCSafeCast_WasmTableObject,
    GCSafeCast_WasmTagObject, GCSafeCast_WasmTrustedInstanceData, GCSafeCast_WasmTypeInfo, GCSafeCast_WeakArrayList,
    GCSafeCast_WeakCell, GCSafeCast_WeakFixedArray, GCSafeCast_WeakHomomorphicFixedArray, SbxCast_MutablePage_BasePage,
    UncheckedCast_ConsString_HeapObject, UncheckedCast_EphemeronHashTable_HeapObject, UncheckedCast_String__HeapObject,
    UncheckedCast_ThinString_HeapObject,
};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::hash_table::{HashTableBase, HashTable_0777, ObjectHashTableBase_9f5f};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::map::{
    Map, ObjectFields, kVisitSeqOneByteString, kVisitSeqTwoByteString, kVisitShortcutCandidate, kVisitThinString,
    object_fields,
};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{
    UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot, UpdateHeapObjectReferenceSlot_FullHeapObjectSlot,
};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC};
use crate::src::objects::slots::{
    ExternalPointerSlot, FullHeapObjectSlot, FullMaybeObjectSlot, FullObjectSlot,
    SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8,
    TrustedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, ThinString};
use crate::src::objects::tagged::{
    Tagged_466b, Tagged_AccessorInfo, Tagged_AllocationSite, Tagged_ArrayList, Tagged_AtomRegExpData, Tagged_BigInt,
    Tagged_ByteArray, Tagged_BytecodeArray, Tagged_BytecodeWrapper, Tagged_CallSiteInfo, Tagged_Cell,
    Tagged_ClosureFeedbackCellArray, Tagged_Code, Tagged_CodeWrapper, Tagged_ConsString, Tagged_Context,
    Tagged_ContextCell, Tagged_CoverageInfo, Tagged_CppGCManagedBase, Tagged_CppHeapExternalObject, Tagged_DataHandler,
    Tagged_DebugInfo, Tagged_DescriptorArray, Tagged_DoubleStringCache, Tagged_EmbedderDataArray,
    Tagged_EphemeronHashTable, Tagged_ExternalString, Tagged_FeedbackCell, Tagged_FeedbackMetadata,
    Tagged_FeedbackVector, Tagged_FixedArray, Tagged_FixedDoubleArray, Tagged_Foreign, Tagged_FunctionTemplateInfo,
    Tagged_HashSeedWrapper, Tagged_HeapNumber, Tagged_HeapObject, Tagged_Hole, Tagged_InstructionStream,
    Tagged_InterceptorInfo, Tagged_InterpreterData, Tagged_IrRegExpData, Tagged_JSArrayBuffer,
    Tagged_JSDataViewOrRabGsabDataView, Tagged_JSDate, Tagged_JSExternalObject, Tagged_JSFinalizationRegistry,
    Tagged_JSFunction, Tagged_JSGlobalProxy, Tagged_JSObject, Tagged_JSProxy, Tagged_JSRegExp, Tagged_JSTypedArray,
    Tagged_JSWeakCollection, Tagged_JSWeakRef, Tagged_Map, Tagged_MaybeObject, Tagged_MegaDomHandler,
    Tagged_NativeContext, Tagged_Object, Tagged_ObjectBoilerplateDescription, Tagged_Oddball,
    Tagged_OnHeapBasicBlockProfilerData, Tagged_PreparseData, Tagged_PropertyArray, Tagged_PropertyCell,
    Tagged_ProtectedFixedArray, Tagged_ProtectedWeakFixedArray, Tagged_PrototypeInfo,
    Tagged_PrototypeSharedClosureInfo, Tagged_RegExpBoilerplateDescription, Tagged_RegExpData,
    Tagged_RegExpDataWrapper, Tagged_RegExpMatchInfo, Tagged_ScopeInfo, Tagged_ScriptContextTable,
    Tagged_SeqOneByteString, Tagged_SeqTwoByteString, Tagged_SharedFunctionInfo, Tagged_SharedFunctionInfoWrapper,
    Tagged_SlicedString, Tagged_SloppyArgumentsElements, Tagged_SmallOrderedHashMap, Tagged_SmallOrderedHashSet,
    Tagged_SmallOrderedNameDictionary, Tagged_SortState, Tagged_SourceTextModule, Tagged_String_,
    Tagged_SwissNameDictionary, Tagged_Symbol, Tagged_SyntheticModule, Tagged_ThinString, Tagged_TransitionArray,
    Tagged_TrustedByteArray, Tagged_TrustedFixedArray, Tagged_TrustedForeign, Tagged_TrustedWeakFixedArray,
    Tagged_TurbofanBitsetType, Tagged_TurbofanHeapConstantType, Tagged_TurbofanOtherNumberConstantType,
    Tagged_TurbofanRangeType, Tagged_TurbofanUnionType, Tagged_TurboshaftFloat64RangeType,
    Tagged_TurboshaftFloat64SetType, Tagged_TurboshaftWord32RangeType, Tagged_TurboshaftWord32SetType,
    Tagged_TurboshaftWord64RangeType, Tagged_TurboshaftWord64SetType, Tagged_UncompiledDataWithPreparseData,
    Tagged_UninitializedHeapNumber, Tagged_WasmArray, Tagged_WasmCapiFunctionData, Tagged_WasmContinuationObject,
    Tagged_WasmCustomMap, Tagged_WasmDispatchTable, Tagged_WasmDispatchTableForImports,
    Tagged_WasmExportedFunctionData, Tagged_WasmFastApiCallData, Tagged_WasmFuncRef, Tagged_WasmGlobalObject,
    Tagged_WasmImportData, Tagged_WasmInstanceObject, Tagged_WasmInternalFunction, Tagged_WasmMemoryObject,
    Tagged_WasmNull, Tagged_WasmResumeData, Tagged_WasmStackObject, Tagged_WasmStringViewIter, Tagged_WasmStruct,
    Tagged_WasmSuspenderObject, Tagged_WasmSuspendingObject, Tagged_WasmTableObject, Tagged_WasmTagObject,
    Tagged_WasmTrustedInstanceData, Tagged_WasmTypeInfo, Tagged_WeakArrayList, Tagged_WeakCell, Tagged_WeakFixedArray,
    Tagged_WeakHomomorphicFixedArray, Tagged_af7b, Tagged_b477, Tagged_c912,
};
use crate::src::objects::tagged_impl::{TaggedImpl_0_u32, TaggedImpl_1_usize};
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::compactible_external_entity_table::evacuate_mark_mode;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::utils::utils::{PrintIsolate, TimedScope};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;

pub unsafe fn AddToRememberedSet_0(heap: *const Heap, host: Tagged_HeapObject, slot: usize) {
    let chunk = MemoryChunk::FromHeapObject_HeapObject(host);
    let page = SbxCast_MutablePage_BasePage(
        MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate(heap)),
        SourceLocation::CurrentIfDebug(),
    );
    RememberedSet_0::Insert_0(page, MemoryChunk::Offset(chunk, slot));
}

pub unsafe fn AddToRememberedSet_3(heap: *const Heap, host: Tagged_HeapObject, slot: usize) {
    let chunk = MemoryChunk::FromHeapObject_HeapObject(host);
    let page = SbxCast_MutablePage_BasePage(
        MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate(heap)),
        SourceLocation::CurrentIfDebug(),
    );
    RememberedSet_3::Insert_0(page, MemoryChunk::Offset(chunk, slot));
}

pub unsafe fn HeapObjectWillBeOld(heap: *const Heap, object: Tagged_HeapObject) -> bool {
    if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
        return true;
    }
    if HeapLayout::InAnyLargeSpace(object) {
        return true;
    }
    if HeapLayout::IsSelfForwarded(object)
        && BasePage::will_be_promoted(BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(heap), object))
    {
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn IsUnscavengedHeapObject(object: Tagged_Object) -> bool {
    Heap::InFromPage(object)
        && !HeapObject::map_word_RelaxedLoadTag(
            Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            kRelaxedLoad,
        )
        .IsForwardingAddress()
}

pub unsafe fn IsUnscavengedHeapObjectSlot(heap: *mut Heap, p: FullObjectSlot) -> bool {
    IsUnscavengedHeapObject(p.op_deref())
}

pub unsafe fn IsUnscavengedHeapObjectSlot_plain(p0: *mut Heap, p1: usize) -> bool {
    IsUnscavengedHeapObjectSlot(p0, rt::same_bytes(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor {
    pub _empty: u8,
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn Process(
        heap: *mut Heap,
        js_weak_refs: *mut Worklist_Tagged_JSWeakRef_64,
        weak_cells: *mut Worklist_Tagged_WeakCell_64,
    ) {
        let mut weak_object_retainer = ScavengerWeakObjectsProcessor_Retainer::new(heap);
        // Iterate the weak list of dirty finalization registries. Dead registries
        // are dropped from the list, and addresses of live scavenged registries are
        // updated.
        Heap::ProcessDirtyJSFinalizationRegistries(heap, &raw mut weak_object_retainer as *mut WeakObjectRetainer);
        // Clear the target field of JSWeakRef if the target is dead.
        Self::ProcessJSWeakRefs(heap, js_weak_refs);
        // For each WeakCell:
        // 1) If the target is dead, clear the target field, mark the finalization
        // registry as dirty, and schedule it to be cleaned up (in a task). 2) If
        // the unregister token is dead, clear the token field and remove the cell
        // from the registry's token-to-cell map.
        Self::ProcessWeakCells(heap, weak_cells);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_Retainer {
    pub base: WeakObjectRetainer,
    pub heap_: *const Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_Retainer_vtable {
    pub destroy: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer),
    pub delete: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer),
    pub RetainAs: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer, usize) -> Tagged_Object,
    pub ShouldRecordSlots: unsafe fn(*const ScavengerWeakObjectsProcessor_Retainer) -> bool,
    pub RecordSlot: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer, usize, usize, usize),
}

pub static ScavengerWeakObjectsProcessor_Retainer_VTABLE: rt::Const<(
    rt::VTable<ScavengerWeakObjectsProcessor_Retainer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerWeakObjectsProcessor_Retainer_vtable {
        destroy: ScavengerWeakObjectsProcessor_Retainer::dtor,
        delete: |p0| unsafe {
            ScavengerWeakObjectsProcessor_Retainer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RetainAs: |p0, p1| unsafe { ScavengerWeakObjectsProcessor_Retainer::RetainAs(p0, rt::same_bytes(p1)) },
        ShouldRecordSlots: ScavengerWeakObjectsProcessor_Retainer::ShouldRecordSlots,
        RecordSlot: |p0, p1, p2, p3| unsafe {
            ScavengerWeakObjectsProcessor_Retainer::RecordSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
    },
},));

impl ScavengerWeakObjectsProcessor_Retainer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakObjectRetainer::dtor(this as *mut WeakObjectRetainer); }

    #[inline]
    pub unsafe fn new(heap: *const Heap) -> Self {
        let mut this = Self { base: WeakObjectRetainer::new(), heap_: heap };
        this.base.vptr = &raw const ScavengerWeakObjectsProcessor_Retainer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn RetainAs(this: *mut Self, object: Tagged_Object) -> Tagged_Object {
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)) {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        if !Heap::InFromPage_Tagged_HeapObject(heap_object) {
            return object;
        }
        let map_word = HeapObject::map_word_RelaxedLoadTag(heap_object.op_arrow(), kRelaxedLoad);
        let retained_as: Tagged_HeapObject = map_word.ToForwardingAddress(heap_object);
        Tagged_Object::new_TaggedImpl_1_usize(retained_as.base)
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
        // `JSFinalizationRegistry` objects are generally long living and thus are
        // unlikely to be young.
        if HeapObjectWillBeOld((*this).heap_, host) && !HeapObjectWillBeOld((*this).heap_, object) {
            AddToRememberedSet_0((*this).heap_, host, slot.base.address());
        }
    }
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_0dd2e(
        heap: *const Heap,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        dead_callback: ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda,
    ) {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if Heap::InFromPage_Tagged_HeapObject(object) {
            if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(object.base)) {
                // The object is dead.
                ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
                let new_object: Tagged_HeapObject = map_word.ToForwardingAddress(object);
                slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
                if HeapObjectWillBeOld(heap, host) {
                    if !HeapObjectWillBeOld(heap, new_object) {
                        AddToRememberedSet_0(heap, host, slot.base.address());
                    } else if HeapLayout::InWritableSharedSpace(new_object) {
                        AddToRememberedSet_3(heap, host, slot.base.address());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_b1963(
        heap: *const Heap,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        dead_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232,
    ) {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if Heap::InFromPage_Tagged_HeapObject(object) {
            if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(object.base)) {
                // The object is dead.
                ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
                let new_object: Tagged_HeapObject = map_word.ToForwardingAddress(object);
                slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
                if HeapObjectWillBeOld(heap, host) {
                    if !HeapObjectWillBeOld(heap, new_object) {
                        AddToRememberedSet_0(heap, host, slot.base.address());
                    } else if HeapLayout::InWritableSharedSpace(new_object) {
                        AddToRememberedSet_3(heap, host, slot.base.address());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_2393b(
        heap: *const Heap,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        dead_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253,
    ) {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if Heap::InFromPage_Tagged_HeapObject(object) {
            if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(object.base)) {
                // The object is dead.
                ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
                let new_object: Tagged_HeapObject = map_word.ToForwardingAddress(object);
                slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
                if HeapObjectWillBeOld(heap, host) {
                    if !HeapObjectWillBeOld(heap, new_object) {
                        AddToRememberedSet_0(heap, host, slot.base.address());
                    } else if HeapLayout::InWritableSharedSpace(new_object) {
                        AddToRememberedSet_3(heap, host, slot.base.address());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessJSWeakRefs(heap: *mut Heap, js_weak_refs: *mut Worklist_Tagged_JSWeakRef_64) {
        let on_dead_target_callback = ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda { heap };
        let mut local_js_weak_refs = Worklist_Tagged_JSWeakRef_64_Local::new(js_weak_refs);
        let _local_js_weak_refs = rt::guard(&raw mut local_js_weak_refs);
        let mut js_weak_ref = Tagged_JSWeakRef::new();
        while Worklist_Tagged_JSWeakRef_64_Local::Pop(&raw mut local_js_weak_refs, &raw mut js_weak_ref) {
            Self::internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_0dd2e(
                heap,
                js_weak_ref.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*js_weak_ref.op_arrow()).target_ as *const TaggedImpl_0_u32,
                ),
                on_dead_target_callback,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda {
    pub heap: *mut Heap,
}

impl ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, host: Tagged_HeapObject, p2: Tagged_HeapObject) {
        JSWeakRef::set_target(
            Cast_JSWeakRef_HeapObject_Tagged(host, SourceLocation::CurrentIfDebug()).op_arrow(),
            Tagged_af7b::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(Heap::isolate((*this).heap)).undefined_value(),
            ),
            SKIP_WRITE_BARRIER,
        );
    }
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn ProcessWeakCells(heap: *mut Heap, weak_cells: *mut Worklist_Tagged_WeakCell_64) {
        let on_slot_updated_callback = ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222 { heap };
        let on_dead_target_callback =
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232 { heap, on_slot_updated_callback };
        let on_dead_unregister_token_callback =
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253 { heap, on_slot_updated_callback };
        let mut local_weak_cells = Worklist_Tagged_WeakCell_64_Local::new(weak_cells);
        let _local_weak_cells = rt::guard(&raw mut local_weak_cells);
        let mut weak_cell = Tagged_WeakCell::new();
        while Worklist_Tagged_WeakCell_64_Local::Pop(&raw mut local_weak_cells, &raw mut weak_cell) {
            Self::internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_b1963(
                heap,
                weak_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl_0_u32,
                ),
                on_dead_target_callback,
            );
            Self::internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_2393b(
                heap,
                weak_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl_0_u32,
                ),
                on_dead_unregister_token_callback,
            );
        }
        Heap::PostFinalizationRegistryCleanupTaskIfNeeded(heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222 {
    pub heap: *mut Heap,
}

impl ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        if HeapObjectWillBeOld((*this).heap, object) && !HeapObjectWillBeOld((*this).heap, target) {
            AddToRememberedSet_0((*this).heap, object, slot.base.address());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232 {
    pub heap: *mut Heap,
    pub on_slot_updated_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
}

impl ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232 {
    #[inline]
    pub unsafe fn call(this: *const Self, host: Tagged_HeapObject, p2: Tagged_HeapObject) {
        let weak_cell = Cast_WeakCell_HeapObject_Tagged(host, SourceLocation::CurrentIfDebug());
        // The WeakCell is liove but its value is dead. WeakCell retains the
        // JSFinalizationRegistry, so it's also guaranteed to be live.
        let finalization_registry =
            Cast_ecb3(WeakCell::finalization_registry(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
        if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.op_arrow()) {
            {
                rt::large_temp!(t_1, __Cr_function_fn_667c0);
                Heap::EnqueueDirtyJSFinalizationRegistry(
                    (*this).heap,
                    finalization_registry,
                    {
                        __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_8950d(
                            t_1.p(),
                            (*this).on_slot_updated_callback,
                        );
                        t_1.live()
                    },
                    SKIP_WRITE_BARRIER_FOR_GC,
                );
            }
        }
        // We're modifying the pointers in WeakCell and JSFinalizationRegistry
        // during GC; thus we need to record the slots it writes. The normal
        // write barrier is not enough, since it's disabled before GC.
        WeakCell::internal_Nullify_Lambda_Isolate_ptr_Lambda_306_ac363(
            weak_cell.op_arrow(),
            Heap::isolate((*this).heap),
            (*this).on_slot_updated_callback,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253 {
    pub heap: *mut Heap,
    pub on_slot_updated_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
}

impl ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253 {
    #[inline]
    pub unsafe fn call(this: *const Self, host: Tagged_HeapObject, dead_unregister_token: Tagged_HeapObject) {
        let weak_cell = Cast_WeakCell_HeapObject_Tagged(host, SourceLocation::CurrentIfDebug());
        // The unregister token is dead. Remove any corresponding entries in
        // the key map. Multiple WeakCell with the same token will have all
        // their unregister_token field set to undefined when processing the
        // first WeakCell. Like above, we're modifying pointers during GC, so
        // record the slots.
        let finalization_registry =
            Cast_ecb3(WeakCell::finalization_registry(weak_cell.op_arrow()), SourceLocation::CurrentIfDebug());
        JSFinalizationRegistry::internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_5c5b1(finalization_registry.op_arrow(), dead_unregister_token, Heap::isolate((*this).heap), JSFinalizationRegistry::kKeepMatchedCellsInRegistry, (*this).on_slot_updated_callback, SKIP_WRITE_BARRIER_FOR_GC);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger {
    pub heap_: *mut Heap,
    pub local_empty_chunks_: Worklist_MutablePage_ptr_64_Local,
    pub local_copied_list_: Worklist_ScavengedObjectListEntry_256_Local,
    pub local_promoted_list_: Worklist_ScavengedObjectListEntry_256_Local,
    pub local_ephemeron_table_list_: Worklist_Tagged_EphemeronHashTable_128_Local,
    pub local_js_weak_refs_list_: Worklist_Tagged_JSWeakRef_64_Local,
    pub local_weak_cells_list_: Worklist_Tagged_WeakCell_64_Local,
    pub local_ephemeron_remembered_set_: unordered_map_5a3f,
    pub local_surviving_new_large_objects_: unordered_map_9342,
    pub copied_size_: usize,
    pub promoted_size_: usize,
    pub allocator_: EvacuationAllocator,
    pub rng_: optional_RandomNumberGenerator,
    pub is_logging_: bool,
    pub shared_string_table_: bool,
    pub mark_shared_heap_: bool,
    pub shortcut_strings_: bool,
    pub should_handle_weak_objects_weakly_: bool,
    pub promote_all_young_objects_: bool,
}

impl rt::Destroy for Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scavenger) { Scavenger::dtor(this) }
}

impl Scavenger {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        EvacuationAllocator::dtor(&raw mut (*this).allocator_);
        unordered_map_9342::dtor(&raw mut (*this).local_surviving_new_large_objects_);
        unordered_map_5a3f::dtor(&raw mut (*this).local_ephemeron_remembered_set_);
        Worklist_Tagged_WeakCell_64_Local::dtor(&raw mut (*this).local_weak_cells_list_);
        Worklist_Tagged_JSWeakRef_64_Local::dtor(&raw mut (*this).local_js_weak_refs_list_);
        Worklist_Tagged_EphemeronHashTable_128_Local::dtor(&raw mut (*this).local_ephemeron_table_list_);
        Worklist_ScavengedObjectListEntry_256_Local::dtor(&raw mut (*this).local_promoted_list_);
        Worklist_ScavengedObjectListEntry_256_Local::dtor(&raw mut (*this).local_copied_list_);
        Worklist_MutablePage_ptr_64_Local::dtor(&raw mut (*this).local_empty_chunks_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengedObjectListEntry {
    pub heap_object: Tagged_HeapObject,
    pub map: Tagged_Map,
    pub size: SafeHeapObjectSize,
}

impl Scavenger_ScavengedObjectListEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { heap_object: Tagged_HeapObject::new(), map: Tagged_Map::new(), size: rt::room!(SafeHeapObjectSize) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).heap_object = (*p1).heap_object;
        (*this).map = (*p1).map;
        (*this).size = (*p1).size;
        this
    }
}

impl Scavenger {
    #[inline]
    pub unsafe fn bytes_copied(this: *const Self) -> usize { (*this).copied_size_ }

    #[inline]
    pub unsafe fn bytes_promoted(this: *const Self) -> usize { (*this).promoted_size_ }

    #[inline]
    pub unsafe fn promote_all_young_objects(this: *const Self) -> bool { (*this).promote_all_young_objects_ }
}

pub type Scavenger_PromotionHeapChoice = u32;
impl Scavenger {
    pub const kPromoteIntoLocalHeap: Scavenger_PromotionHeapChoice = 0;
    pub const kPromoteIntoSharedHeap: Scavenger_PromotionHeapChoice = 1;

    // Number of objects to process before interrupting for potentially waking
    // up other tasks.
    pub const kInterruptThreshold: i32 = 128;

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap_ }

    #[inline(always)]
    pub unsafe fn ShouldHandleWeakObjectsWeakly(this: *const Self) -> bool {
        (*this).should_handle_weak_objects_weakly_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    pub base: NewSpaceVisitor_ScavengerCopiedObjectVisitor,
    pub scavenger_: *mut Scavenger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_vtable {
    pub destroy: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1),
    pub delete: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1),
    pub VisitPointers: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize, usize),
    pub VisitInstructionStreamPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitCustomWeakPointers:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitEphemeron:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, i32, usize, usize),
    pub VisitCodeTarget:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, *mut RelocInfo),
    pub VisitExternalReference:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, *mut RelocInfo),
    pub VisitInternalReference:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, *mut RelocInfo),
    pub VisitOffHeapTarget:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, *mut RelocInfo),
    pub VisitExternalPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitTrustedPointer: unsafe fn(
        *mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
        usize,
        TrustedPointerSlot,
        TrustedPointerMode,
    ),
    pub VisitProtectedPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitProtectedPointer_2:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, u32),
    pub VisitJSDispatchTableEntry_2:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1, usize),
}

pub static ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_vtable {
        destroy: ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::dtor,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitInstructionStreamPointer(
                p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitCustomWeakPointers(
                p0,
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
            NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitCodeTarget(
                p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitEmbeddedPointer(
                p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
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
            ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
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
            NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitMapPointer(
                p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
                rt::same_bytes(p1),
            )
        },
    },
},));

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NewSpaceVisitor_ScavengerCopiedObjectVisitor::dtor(this as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    pub base: NewSpaceVisitor_ScavengerPromotedObjectVisitor,
    pub scavenger_: *mut Scavenger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_vtable {
    pub destroy: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0),
    pub delete: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0),
    pub VisitPointers: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize, usize),
    pub VisitPointers_2:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize, usize),
    pub VisitInstructionStreamPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitCustomWeakPointers:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitCustomWeakPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitEphemeron:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, i32, usize, usize),
    pub VisitCodeTarget:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, *mut RelocInfo),
    pub VisitExternalReference:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, *mut RelocInfo),
    pub VisitInternalReference:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, *mut RelocInfo),
    pub VisitOffHeapTarget:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, *mut RelocInfo),
    pub VisitExternalPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitTrustedPointer: unsafe fn(
        *mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
        usize,
        TrustedPointerSlot,
        TrustedPointerMode,
    ),
    pub VisitProtectedPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitProtectedPointer_2:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, u32),
    pub VisitJSDispatchTableEntry_2:
        unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0, usize),
}

pub static ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_vtable {
        destroy: ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::dtor,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitInstructionStreamPointer(
                p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitCustomWeakPointers(
                p0,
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
            NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitCodeTarget(
                p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitEmbeddedPointer(
                p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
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
            ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitExternalPointer(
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
            NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitMapPointer(
                p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
                rt::same_bytes(p1),
            )
        },
    },
},));

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NewSpaceVisitor_ScavengerPromotedObjectVisitor::dtor(
            this as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
        );
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor_ScavengerCopiedObjectVisitor::new(Heap::isolate(Scavenger::heap(scavenger))),
            scavenger_: scavenger,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor_ScavengerPromotedObjectVisitor::new(Heap::isolate(Scavenger::heap(scavenger))),
            scavenger_: scavenger,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn UsePrecomputedObjectSize() -> bool { true }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn UsePrecomputedObjectSize() -> bool { true }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        if Scavenger::ShouldHandleWeakObjectsWeakly((*this).scavenger_) {
            return;
        }
        // Strongify the weak pointers.
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        if Scavenger::ShouldHandleWeakObjectsWeakly((*this).scavenger_) {
            return;
        }
        // Strongify the weak pointers.
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let handle: u32 = slot.Relaxed_LoadHandle();
        let heap = Scavenger::heap((*this).scavenger_);
        let table: *mut ExternalPointerTable = Isolate::external_pointer_table(Heap::isolate(heap));
        // For survivor objects, mark their EPT entries when they are
        // copied. Scavenger then sweeps the young EPT space at the end of
        // collection, reclaiming unmarked EPT entries.
        ExternalPointerTable::Mark(
            table,
            Heap::young_external_pointer_space(heap),
            handle,
            slot.base.address(),
            slot.tag_range(),
        );
        let array_buffer_extension: *mut ArrayBufferExtension =
            if slot.tag_range().op_eq(ExternalPointerTagRange::new(kArrayBufferExtensionTag)) {
                ExternalPointerTable::Get(table, handle, ExternalPointerTagRange::new(kArrayBufferExtensionTag))
                    as *mut ArrayBufferExtension
            } else {
                std::ptr::null_mut::<ArrayBufferExtension>()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::YoungMark(array_buffer_extension);
        }
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let mut handle: u32 = slot.Relaxed_LoadHandle();
        let heap = Scavenger::heap((*this).scavenger_);
        let table: *mut ExternalPointerTable = Isolate::external_pointer_table(Heap::isolate(heap));
        // When promoting, we evacuate the entry from new to old space.
        // Entries in the young EPT space are allocated unmarked and Scavenger
        // never runs during incremental marking, so the entry must be unmarked.
        handle = ExternalPointerTable::Evacuate(
            table,
            Heap::young_external_pointer_space(heap),
            Heap::old_external_pointer_space(heap),
            handle,
            slot.base.address(),
            evacuate_mark_mode::kLeaveUnmarked,
            slot.tag_range(),
        );
        let array_buffer_extension: *mut ArrayBufferExtension =
            if slot.tag_range().op_eq(ExternalPointerTagRange::new(kArrayBufferExtensionTag)) {
                ExternalPointerTable::Get(table, handle, ExternalPointerTagRange::new(kArrayBufferExtensionTag))
                    as *mut ArrayBufferExtension
            } else {
                std::ptr::null_mut::<ArrayBufferExtension>()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::YoungMarkPromoted(array_buffer_extension);
        }
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitJSWeakRef(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_JSWeakRef,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordJSWeakRefIfNeeded_1((*this).scavenger_, object);
        HeapVisitor_ScavengerCopiedObjectVisitor::VisitJSWeakRef(
            &raw mut (*(this as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor)).base.base,
            map,
            object,
            maybe_size,
        )
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitJSWeakRef(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_JSWeakRef,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordJSWeakRefIfNeeded_0((*this).scavenger_, object);
        HeapVisitor_ScavengerPromotedObjectVisitor::VisitJSWeakRef(
            &raw mut (*(this as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor)).base.base,
            map,
            object,
            maybe_size,
        )
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitWeakCell(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_WeakCell,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordWeakCellIfNeeded_1((*this).scavenger_, object);
        HeapVisitor_ScavengerCopiedObjectVisitor::VisitWeakCell(
            &raw mut (*(this as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor)).base.base,
            map,
            object,
            maybe_size,
        )
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitWeakCell(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_WeakCell,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordWeakCellIfNeeded_0((*this).scavenger_, object);
        HeapVisitor_ScavengerPromotedObjectVisitor::VisitWeakCell(
            &raw mut (*(this as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor)).base.base,
            map,
            object,
            maybe_size,
        )
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn Cast_AccessorInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_AccessorInfo {
        GCSafeCast_AccessorInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_AllocationSite(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_AllocationSite {
        GCSafeCast_AllocationSite(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ArrayList(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ArrayList {
        GCSafeCast_ArrayList(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_AtomRegExpData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_AtomRegExpData {
        GCSafeCast_AtomRegExpData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_BigInt(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_BigInt {
        GCSafeCast_BigInt(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ByteArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ByteArray {
        GCSafeCast_ByteArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_BytecodeArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_BytecodeArray {
        GCSafeCast_BytecodeArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_BytecodeWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_BytecodeWrapper {
        GCSafeCast_BytecodeWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CallSiteInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CallSiteInfo {
        GCSafeCast_CallSiteInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Cell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Cell {
        GCSafeCast_Cell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ClosureFeedbackCellArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_ClosureFeedbackCellArray {
        GCSafeCast_ClosureFeedbackCellArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Code(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Code {
        GCSafeCast_Code(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CodeWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CodeWrapper {
        GCSafeCast_CodeWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ConsString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ConsString {
        GCSafeCast_ConsString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Context(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Context {
        GCSafeCast_Context(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ContextCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ContextCell {
        GCSafeCast_ContextCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CoverageInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CoverageInfo {
        GCSafeCast_CoverageInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CppGCManagedBase(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CppGCManagedBase {
        GCSafeCast_CppGCManagedBase(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CppHeapExternalObject(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_CppHeapExternalObject {
        GCSafeCast_CppHeapExternalObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DataHandler(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DataHandler {
        GCSafeCast_DataHandler(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DebugInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DebugInfo {
        GCSafeCast_DebugInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DescriptorArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DescriptorArray {
        GCSafeCast_DescriptorArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DoubleStringCache(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DoubleStringCache {
        GCSafeCast_DoubleStringCache(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_EmbedderDataArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_EmbedderDataArray {
        GCSafeCast_EmbedderDataArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_EphemeronHashTable(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_EphemeronHashTable {
        GCSafeCast_EphemeronHashTable(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ExternalString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ExternalString {
        GCSafeCast_ExternalString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FeedbackCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FeedbackCell {
        GCSafeCast_FeedbackCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FeedbackMetadata(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FeedbackMetadata {
        GCSafeCast_FeedbackMetadata(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FeedbackVector(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FeedbackVector {
        GCSafeCast_FeedbackVector(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FixedArray {
        GCSafeCast_FixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FixedDoubleArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FixedDoubleArray {
        GCSafeCast_FixedDoubleArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Foreign(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Foreign {
        GCSafeCast_Foreign(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FunctionTemplateInfo(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_FunctionTemplateInfo {
        GCSafeCast_FunctionTemplateInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_HashSeedWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_HashSeedWrapper {
        GCSafeCast_HashSeedWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_HeapNumber(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_HeapNumber {
        GCSafeCast_HeapNumber(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Hole(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Hole {
        GCSafeCast_Hole(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_InstructionStream(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_InstructionStream {
        GCSafeCast_InstructionStream(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_InterceptorInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_InterceptorInfo {
        GCSafeCast_InterceptorInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_InterpreterData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_InterpreterData {
        GCSafeCast_InterpreterData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_IrRegExpData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_IrRegExpData {
        GCSafeCast_IrRegExpData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSArrayBuffer(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSArrayBuffer {
        GCSafeCast_JSArrayBuffer(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSDataViewOrRabGsabDataView(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_JSDataViewOrRabGsabDataView {
        GCSafeCast_JSDataViewOrRabGsabDataView(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSDate(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSDate {
        GCSafeCast_JSDate(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSExternalObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSExternalObject {
        GCSafeCast_JSExternalObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSFinalizationRegistry(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_JSFinalizationRegistry {
        GCSafeCast_JSFinalizationRegistry(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSFunction(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSFunction {
        GCSafeCast_JSFunction(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSGlobalProxy(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSGlobalProxy {
        GCSafeCast_JSGlobalProxy(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSObject {
        GCSafeCast_JSObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSProxy(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSProxy {
        GCSafeCast_JSProxy(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSRegExp(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSRegExp {
        GCSafeCast_JSRegExp(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSTypedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSTypedArray {
        GCSafeCast_JSTypedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSWeakCollection(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSWeakCollection {
        GCSafeCast_JSWeakCollection(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSWeakRef(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSWeakRef {
        GCSafeCast_JSWeakRef(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Map(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Map {
        GCSafeCast_Map(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_MegaDomHandler(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_MegaDomHandler {
        GCSafeCast_MegaDomHandler(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_NativeContext(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_NativeContext {
        GCSafeCast_NativeContext(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ObjectBoilerplateDescription(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_ObjectBoilerplateDescription {
        GCSafeCast_ObjectBoilerplateDescription(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Oddball(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Oddball {
        GCSafeCast_Oddball(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_OnHeapBasicBlockProfilerData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_OnHeapBasicBlockProfilerData {
        GCSafeCast_OnHeapBasicBlockProfilerData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PreparseData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PreparseData {
        GCSafeCast_PreparseData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PropertyArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PropertyArray {
        GCSafeCast_PropertyArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PropertyCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PropertyCell {
        GCSafeCast_PropertyCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ProtectedFixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ProtectedFixedArray {
        GCSafeCast_ProtectedFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ProtectedWeakFixedArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_ProtectedWeakFixedArray {
        GCSafeCast_ProtectedWeakFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PrototypeInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PrototypeInfo {
        GCSafeCast_PrototypeInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PrototypeSharedClosureInfo(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_PrototypeSharedClosureInfo {
        GCSafeCast_PrototypeSharedClosureInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpBoilerplateDescription(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_RegExpBoilerplateDescription {
        GCSafeCast_RegExpBoilerplateDescription(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_RegExpData {
        GCSafeCast_RegExpData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpDataWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_RegExpDataWrapper {
        GCSafeCast_RegExpDataWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpMatchInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_RegExpMatchInfo {
        GCSafeCast_RegExpMatchInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ScopeInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ScopeInfo {
        GCSafeCast_ScopeInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ScriptContextTable(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ScriptContextTable {
        GCSafeCast_ScriptContextTable(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SeqOneByteString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SeqOneByteString {
        GCSafeCast_SeqOneByteString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SeqTwoByteString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SeqTwoByteString {
        GCSafeCast_SeqTwoByteString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SharedFunctionInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SharedFunctionInfo {
        GCSafeCast_SharedFunctionInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SharedFunctionInfoWrapper(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_SharedFunctionInfoWrapper {
        GCSafeCast_SharedFunctionInfoWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SlicedString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SlicedString {
        GCSafeCast_SlicedString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SloppyArgumentsElements(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_SloppyArgumentsElements {
        GCSafeCast_SloppyArgumentsElements(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SmallOrderedHashMap(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SmallOrderedHashMap {
        GCSafeCast_SmallOrderedHashMap(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SmallOrderedHashSet(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SmallOrderedHashSet {
        GCSafeCast_SmallOrderedHashSet(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SmallOrderedNameDictionary(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_SmallOrderedNameDictionary {
        GCSafeCast_SmallOrderedNameDictionary(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SortState(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SortState {
        GCSafeCast_SortState(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SourceTextModule(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SourceTextModule {
        GCSafeCast_SourceTextModule(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SwissNameDictionary(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SwissNameDictionary {
        GCSafeCast_SwissNameDictionary(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Symbol(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Symbol {
        GCSafeCast_Symbol(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SyntheticModule(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SyntheticModule {
        GCSafeCast_SyntheticModule(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ThinString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ThinString {
        GCSafeCast_ThinString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TransitionArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TransitionArray {
        GCSafeCast_TransitionArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedByteArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TrustedByteArray {
        GCSafeCast_TrustedByteArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedFixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TrustedFixedArray {
        GCSafeCast_TrustedFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedForeign(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TrustedForeign {
        GCSafeCast_TrustedForeign(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedWeakFixedArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TrustedWeakFixedArray {
        GCSafeCast_TrustedWeakFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanBitsetType(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TurbofanBitsetType {
        GCSafeCast_TurbofanBitsetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanHeapConstantType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurbofanHeapConstantType {
        GCSafeCast_TurbofanHeapConstantType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanOtherNumberConstantType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurbofanOtherNumberConstantType {
        GCSafeCast_TurbofanOtherNumberConstantType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanRangeType(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TurbofanRangeType {
        GCSafeCast_TurbofanRangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanUnionType(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TurbofanUnionType {
        GCSafeCast_TurbofanUnionType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftFloat64RangeType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftFloat64RangeType {
        GCSafeCast_TurboshaftFloat64RangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftFloat64SetType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftFloat64SetType {
        GCSafeCast_TurboshaftFloat64SetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord32RangeType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord32RangeType {
        GCSafeCast_TurboshaftWord32RangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord32SetType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord32SetType {
        GCSafeCast_TurboshaftWord32SetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord64RangeType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord64RangeType {
        GCSafeCast_TurboshaftWord64RangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord64SetType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord64SetType {
        GCSafeCast_TurboshaftWord64SetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_UncompiledDataWithPreparseData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_UncompiledDataWithPreparseData {
        GCSafeCast_UncompiledDataWithPreparseData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_7666(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_466b {
        GCSafeCast_8931(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_77d5(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_b477 {
        GCSafeCast_62f9(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_7db1(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_c912 {
        GCSafeCast_185c(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_UninitializedHeapNumber(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_UninitializedHeapNumber {
        GCSafeCast_UninitializedHeapNumber(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmArray {
        GCSafeCast_WasmArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmCapiFunctionData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmCapiFunctionData {
        GCSafeCast_WasmCapiFunctionData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmContinuationObject(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmContinuationObject {
        GCSafeCast_WasmContinuationObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmCustomMap(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmCustomMap {
        GCSafeCast_WasmCustomMap(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmDispatchTable(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmDispatchTable {
        GCSafeCast_WasmDispatchTable(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmDispatchTableForImports(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmDispatchTableForImports {
        GCSafeCast_WasmDispatchTableForImports(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmExportedFunctionData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmExportedFunctionData {
        GCSafeCast_WasmExportedFunctionData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmFastApiCallData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmFastApiCallData {
        GCSafeCast_WasmFastApiCallData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmFuncRef(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmFuncRef {
        GCSafeCast_WasmFuncRef(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmGlobalObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmGlobalObject {
        GCSafeCast_WasmGlobalObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmImportData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmImportData {
        GCSafeCast_WasmImportData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmInstanceObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmInstanceObject {
        GCSafeCast_WasmInstanceObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmInternalFunction(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmInternalFunction {
        GCSafeCast_WasmInternalFunction(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmMemoryObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmMemoryObject {
        GCSafeCast_WasmMemoryObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmNull(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmNull {
        GCSafeCast_WasmNull(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmResumeData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmResumeData {
        GCSafeCast_WasmResumeData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmStackObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmStackObject {
        GCSafeCast_WasmStackObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmStringViewIter(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmStringViewIter {
        GCSafeCast_WasmStringViewIter(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmStruct(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmStruct {
        GCSafeCast_WasmStruct(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmSuspenderObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmSuspenderObject {
        GCSafeCast_WasmSuspenderObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmSuspendingObject(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmSuspendingObject {
        GCSafeCast_WasmSuspendingObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTableObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmTableObject {
        GCSafeCast_WasmTableObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTagObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmTagObject {
        GCSafeCast_WasmTagObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTrustedInstanceData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmTrustedInstanceData {
        GCSafeCast_WasmTrustedInstanceData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTypeInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmTypeInfo {
        GCSafeCast_WasmTypeInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakArrayList(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WeakArrayList {
        GCSafeCast_WeakArrayList(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WeakCell {
        GCSafeCast_WeakCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakFixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WeakFixedArray {
        GCSafeCast_WeakFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakHomomorphicFixedArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WeakHomomorphicFixedArray {
        GCSafeCast_WeakHomomorphicFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn Cast_AccessorInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_AccessorInfo {
        GCSafeCast_AccessorInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_AllocationSite(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_AllocationSite {
        GCSafeCast_AllocationSite(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ArrayList(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ArrayList {
        GCSafeCast_ArrayList(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_AtomRegExpData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_AtomRegExpData {
        GCSafeCast_AtomRegExpData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_BigInt(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_BigInt {
        GCSafeCast_BigInt(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ByteArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ByteArray {
        GCSafeCast_ByteArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_BytecodeArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_BytecodeArray {
        GCSafeCast_BytecodeArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_BytecodeWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_BytecodeWrapper {
        GCSafeCast_BytecodeWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CallSiteInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CallSiteInfo {
        GCSafeCast_CallSiteInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Cell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Cell {
        GCSafeCast_Cell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ClosureFeedbackCellArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_ClosureFeedbackCellArray {
        GCSafeCast_ClosureFeedbackCellArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Code(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Code {
        GCSafeCast_Code(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CodeWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CodeWrapper {
        GCSafeCast_CodeWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ConsString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ConsString {
        GCSafeCast_ConsString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Context(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Context {
        GCSafeCast_Context(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ContextCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ContextCell {
        GCSafeCast_ContextCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CoverageInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CoverageInfo {
        GCSafeCast_CoverageInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CppGCManagedBase(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_CppGCManagedBase {
        GCSafeCast_CppGCManagedBase(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_CppHeapExternalObject(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_CppHeapExternalObject {
        GCSafeCast_CppHeapExternalObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DataHandler(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DataHandler {
        GCSafeCast_DataHandler(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DebugInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DebugInfo {
        GCSafeCast_DebugInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DescriptorArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DescriptorArray {
        GCSafeCast_DescriptorArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_DoubleStringCache(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_DoubleStringCache {
        GCSafeCast_DoubleStringCache(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_EmbedderDataArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_EmbedderDataArray {
        GCSafeCast_EmbedderDataArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_EphemeronHashTable(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_EphemeronHashTable {
        GCSafeCast_EphemeronHashTable(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ExternalString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ExternalString {
        GCSafeCast_ExternalString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FeedbackCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FeedbackCell {
        GCSafeCast_FeedbackCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FeedbackMetadata(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FeedbackMetadata {
        GCSafeCast_FeedbackMetadata(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FeedbackVector(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FeedbackVector {
        GCSafeCast_FeedbackVector(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FixedArray {
        GCSafeCast_FixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FixedDoubleArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_FixedDoubleArray {
        GCSafeCast_FixedDoubleArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Foreign(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Foreign {
        GCSafeCast_Foreign(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_FunctionTemplateInfo(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_FunctionTemplateInfo {
        GCSafeCast_FunctionTemplateInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_HashSeedWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_HashSeedWrapper {
        GCSafeCast_HashSeedWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_HeapNumber(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_HeapNumber {
        GCSafeCast_HeapNumber(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Hole(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Hole {
        GCSafeCast_Hole(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_InstructionStream(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_InstructionStream {
        GCSafeCast_InstructionStream(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_InterceptorInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_InterceptorInfo {
        GCSafeCast_InterceptorInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_InterpreterData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_InterpreterData {
        GCSafeCast_InterpreterData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_IrRegExpData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_IrRegExpData {
        GCSafeCast_IrRegExpData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSArrayBuffer(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSArrayBuffer {
        GCSafeCast_JSArrayBuffer(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSDataViewOrRabGsabDataView(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_JSDataViewOrRabGsabDataView {
        GCSafeCast_JSDataViewOrRabGsabDataView(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSDate(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSDate {
        GCSafeCast_JSDate(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSExternalObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSExternalObject {
        GCSafeCast_JSExternalObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSFinalizationRegistry(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_JSFinalizationRegistry {
        GCSafeCast_JSFinalizationRegistry(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSFunction(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSFunction {
        GCSafeCast_JSFunction(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSGlobalProxy(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSGlobalProxy {
        GCSafeCast_JSGlobalProxy(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSObject {
        GCSafeCast_JSObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSProxy(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSProxy {
        GCSafeCast_JSProxy(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSRegExp(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSRegExp {
        GCSafeCast_JSRegExp(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSTypedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSTypedArray {
        GCSafeCast_JSTypedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSWeakCollection(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSWeakCollection {
        GCSafeCast_JSWeakCollection(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_JSWeakRef(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_JSWeakRef {
        GCSafeCast_JSWeakRef(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Map(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Map {
        GCSafeCast_Map(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_MegaDomHandler(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_MegaDomHandler {
        GCSafeCast_MegaDomHandler(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_NativeContext(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_NativeContext {
        GCSafeCast_NativeContext(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ObjectBoilerplateDescription(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_ObjectBoilerplateDescription {
        GCSafeCast_ObjectBoilerplateDescription(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Oddball(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Oddball {
        GCSafeCast_Oddball(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_OnHeapBasicBlockProfilerData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_OnHeapBasicBlockProfilerData {
        GCSafeCast_OnHeapBasicBlockProfilerData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PreparseData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PreparseData {
        GCSafeCast_PreparseData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PropertyArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PropertyArray {
        GCSafeCast_PropertyArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PropertyCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PropertyCell {
        GCSafeCast_PropertyCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ProtectedFixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ProtectedFixedArray {
        GCSafeCast_ProtectedFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ProtectedWeakFixedArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_ProtectedWeakFixedArray {
        GCSafeCast_ProtectedWeakFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PrototypeInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_PrototypeInfo {
        GCSafeCast_PrototypeInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_PrototypeSharedClosureInfo(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_PrototypeSharedClosureInfo {
        GCSafeCast_PrototypeSharedClosureInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpBoilerplateDescription(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_RegExpBoilerplateDescription {
        GCSafeCast_RegExpBoilerplateDescription(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_RegExpData {
        GCSafeCast_RegExpData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpDataWrapper(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_RegExpDataWrapper {
        GCSafeCast_RegExpDataWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_RegExpMatchInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_RegExpMatchInfo {
        GCSafeCast_RegExpMatchInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ScopeInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ScopeInfo {
        GCSafeCast_ScopeInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ScriptContextTable(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ScriptContextTable {
        GCSafeCast_ScriptContextTable(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SeqOneByteString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SeqOneByteString {
        GCSafeCast_SeqOneByteString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SeqTwoByteString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SeqTwoByteString {
        GCSafeCast_SeqTwoByteString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SharedFunctionInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SharedFunctionInfo {
        GCSafeCast_SharedFunctionInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SharedFunctionInfoWrapper(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_SharedFunctionInfoWrapper {
        GCSafeCast_SharedFunctionInfoWrapper(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SlicedString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SlicedString {
        GCSafeCast_SlicedString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SloppyArgumentsElements(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_SloppyArgumentsElements {
        GCSafeCast_SloppyArgumentsElements(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SmallOrderedHashMap(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SmallOrderedHashMap {
        GCSafeCast_SmallOrderedHashMap(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SmallOrderedHashSet(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SmallOrderedHashSet {
        GCSafeCast_SmallOrderedHashSet(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SmallOrderedNameDictionary(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_SmallOrderedNameDictionary {
        GCSafeCast_SmallOrderedNameDictionary(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SortState(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SortState {
        GCSafeCast_SortState(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SourceTextModule(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SourceTextModule {
        GCSafeCast_SourceTextModule(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SwissNameDictionary(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SwissNameDictionary {
        GCSafeCast_SwissNameDictionary(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_Symbol(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_Symbol {
        GCSafeCast_Symbol(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_SyntheticModule(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_SyntheticModule {
        GCSafeCast_SyntheticModule(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_ThinString(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_ThinString {
        GCSafeCast_ThinString(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TransitionArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TransitionArray {
        GCSafeCast_TransitionArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedByteArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TrustedByteArray {
        GCSafeCast_TrustedByteArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedFixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TrustedFixedArray {
        GCSafeCast_TrustedFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedForeign(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TrustedForeign {
        GCSafeCast_TrustedForeign(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TrustedWeakFixedArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TrustedWeakFixedArray {
        GCSafeCast_TrustedWeakFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanBitsetType(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TurbofanBitsetType {
        GCSafeCast_TurbofanBitsetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanHeapConstantType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurbofanHeapConstantType {
        GCSafeCast_TurbofanHeapConstantType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanOtherNumberConstantType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurbofanOtherNumberConstantType {
        GCSafeCast_TurbofanOtherNumberConstantType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanRangeType(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TurbofanRangeType {
        GCSafeCast_TurbofanRangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurbofanUnionType(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_TurbofanUnionType {
        GCSafeCast_TurbofanUnionType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftFloat64RangeType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftFloat64RangeType {
        GCSafeCast_TurboshaftFloat64RangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftFloat64SetType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftFloat64SetType {
        GCSafeCast_TurboshaftFloat64SetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord32RangeType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord32RangeType {
        GCSafeCast_TurboshaftWord32RangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord32SetType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord32SetType {
        GCSafeCast_TurboshaftWord32SetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord64RangeType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord64RangeType {
        GCSafeCast_TurboshaftWord64RangeType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_TurboshaftWord64SetType(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_TurboshaftWord64SetType {
        GCSafeCast_TurboshaftWord64SetType(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_UncompiledDataWithPreparseData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_UncompiledDataWithPreparseData {
        GCSafeCast_UncompiledDataWithPreparseData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_389b(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_466b {
        GCSafeCast_8931(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_cff4(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_b477 {
        GCSafeCast_62f9(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_6e12(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_c912 {
        GCSafeCast_185c(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_UninitializedHeapNumber(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_UninitializedHeapNumber {
        GCSafeCast_UninitializedHeapNumber(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmArray {
        GCSafeCast_WasmArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmCapiFunctionData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmCapiFunctionData {
        GCSafeCast_WasmCapiFunctionData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmContinuationObject(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmContinuationObject {
        GCSafeCast_WasmContinuationObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmCustomMap(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmCustomMap {
        GCSafeCast_WasmCustomMap(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmDispatchTable(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmDispatchTable {
        GCSafeCast_WasmDispatchTable(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmDispatchTableForImports(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmDispatchTableForImports {
        GCSafeCast_WasmDispatchTableForImports(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmExportedFunctionData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmExportedFunctionData {
        GCSafeCast_WasmExportedFunctionData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmFastApiCallData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmFastApiCallData {
        GCSafeCast_WasmFastApiCallData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmFuncRef(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmFuncRef {
        GCSafeCast_WasmFuncRef(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmGlobalObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmGlobalObject {
        GCSafeCast_WasmGlobalObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmImportData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmImportData {
        GCSafeCast_WasmImportData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmInstanceObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmInstanceObject {
        GCSafeCast_WasmInstanceObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmInternalFunction(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmInternalFunction {
        GCSafeCast_WasmInternalFunction(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmMemoryObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmMemoryObject {
        GCSafeCast_WasmMemoryObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmNull(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmNull {
        GCSafeCast_WasmNull(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmResumeData(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmResumeData {
        GCSafeCast_WasmResumeData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmStackObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmStackObject {
        GCSafeCast_WasmStackObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmStringViewIter(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmStringViewIter {
        GCSafeCast_WasmStringViewIter(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmStruct(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmStruct {
        GCSafeCast_WasmStruct(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmSuspenderObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmSuspenderObject {
        GCSafeCast_WasmSuspenderObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmSuspendingObject(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmSuspendingObject {
        GCSafeCast_WasmSuspendingObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTableObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmTableObject {
        GCSafeCast_WasmTableObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTagObject(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmTagObject {
        GCSafeCast_WasmTagObject(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTrustedInstanceData(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WasmTrustedInstanceData {
        GCSafeCast_WasmTrustedInstanceData(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WasmTypeInfo(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WasmTypeInfo {
        GCSafeCast_WasmTypeInfo(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakArrayList(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WeakArrayList {
        GCSafeCast_WeakArrayList(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakCell(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WeakCell {
        GCSafeCast_WeakCell(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakFixedArray(object: Tagged_HeapObject, heap: *const Heap) -> Tagged_WeakFixedArray {
        GCSafeCast_WeakFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }

    #[inline(always)]
    pub unsafe fn Cast_WeakHomomorphicFixedArray(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> Tagged_WeakHomomorphicFixedArray {
        GCSafeCast_WeakHomomorphicFixedArray(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }
}

impl ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1 {
    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object = HeapVisitor_ScavengerCopiedObjectVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(&raw const (*this).base.base.base, slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object =
                    Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
                    ScavengerCopiedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerCopiedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object =
                    HeapVisitor_ScavengerCopiedObjectVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        &raw const (*this).base.base.base,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
                    ScavengerCopiedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerCopiedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }
}

impl ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0 {
    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object = HeapVisitor_ScavengerPromotedObjectVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(&raw const (*this).base.base.base, slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object =
                    Tagged_MaybeObject::new_Object(*optional_Tagged_Object::op_deref_const(&raw const optional_object));
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
                    ScavengerPromotedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerPromotedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object =
                    HeapVisitor_ScavengerPromotedObjectVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        &raw const (*this).base.base.base,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
                    ScavengerPromotedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerPromotedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitor {
    pub base: ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut ScavengerCopiedObjectVisitor),
    pub delete: unsafe fn(*mut ScavengerCopiedObjectVisitor),
    pub VisitPointers: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize),
}

pub static ScavengerCopiedObjectVisitor_VTABLE: rt::Const<(rt::VTable<ScavengerCopiedObjectVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScavengerCopiedObjectVisitor_vtable {
            destroy: ScavengerCopiedObjectVisitor::dtor,
            delete: |p0| unsafe {
                ScavengerCopiedObjectVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitPointers(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitPointers_CompressedMaybeObjectSlot(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitCustomWeakPointers(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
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
                NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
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
                ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::VisitExternalPointer(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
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
                NewSpaceVisitor_ScavengerCopiedObjectVisitor::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor_ScavengerCopiedObjectVisitor,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl ScavengerCopiedObjectVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::dtor(
            this as *mut ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self { base: ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1::new(scavenger) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerCopiedObjectVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: Tagged_Map,
        table: Tagged_EphemeronHashTable,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with the scavenger, so it can take care of the weak keys
        // later. This allows to only iterate the tables' values, which are treated
        // as strong independently of whether the key is live.
        Scavenger::AddEphemeronHashTable((*this).base.scavenger_, table);
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let value_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                &raw const (*table.op_arrow()).base.base.base.base.base,
                ObjectHashTableBase_9f5f::EntryToValueIndex(i) as u32,
            );
            ObjectVisitor::VisitPointer(&raw mut (*this).base.base.base.base.base.base, table.base, value_slot);
            InternalIndex::op_inc(&raw mut begin_1);
        }
        *SafeHeapObjectSize::base_value_a903e(&mut HeapObject::SafeSizeFromMap(
            &raw const (*table.op_arrow()).base.base.base.base.base.base.base,
            map,
        )) as usize
    }

    #[inline(always)]
    pub unsafe fn HandleSlot_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            Scavenger::ScavengeObject_CompressedHeapObjectSlot_0((*this).base.scavenger_, slot, heap_object);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitor {
    pub base: ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut ScavengerPromotedObjectVisitor),
    pub delete: unsafe fn(*mut ScavengerPromotedObjectVisitor),
    pub VisitPointers: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize),
}

pub static ScavengerPromotedObjectVisitor_VTABLE: rt::Const<(rt::VTable<ScavengerPromotedObjectVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScavengerPromotedObjectVisitor_vtable {
            destroy: ScavengerPromotedObjectVisitor::dtor,
            delete: |p0| unsafe {
                ScavengerPromotedObjectVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitPointers(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitPointers_CompressedMaybeObjectSlot(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitCustomWeakPointers(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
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
                ScavengerPromotedObjectVisitor::VisitEphemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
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
                ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::VisitExternalPointer(
                    p0 as *mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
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
                NewSpaceVisitor_ScavengerPromotedObjectVisitor::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor_ScavengerPromotedObjectVisitor,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl ScavengerPromotedObjectVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::dtor(
            this as *mut ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0,
        );
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this = Self { base: ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0::new(scavenger) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerPromotedObjectVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        obj: Tagged_HeapObject,
        entry: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ObjectVisitor::VisitPointer(&raw mut (*this).base.base.base.base.base.base, obj, value);
        if HeapLayout::InYoungGeneration(key.op_deref()) {
            // We cannot check the map here, as it might be a large object.
            Scavenger::RememberPromotedEphemeron(
                (*this).base.scavenger_,
                UncheckedCast_EphemeronHashTable_HeapObject(obj),
                entry,
            );
        } else {
            ObjectVisitor::VisitPointer(&raw mut (*this).base.base.base.base.base.base, obj, key);
        }
    }

    #[inline(always)]
    pub unsafe fn HandleSlot_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        mut target: Tagged_HeapObject,
    ) {
        if Heap::InFromPage_Tagged_HeapObject(target) {
            let result = Scavenger::ScavengeObject_CompressedHeapObjectSlot_0((*this).base.scavenger_, slot, target);
            let success: bool = slot.op_deref().base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut target);
            if result as i32 == KEEP_SLOT as i32 {
                // Sweeper is stopped during scavenge, so we can directly
                // insert into its remembered set here.
                AddToRememberedSet_0((*this).base.base.base.base.heap_, host, slot.base.address());
                return;
            }
        }
        if HeapLayout::InWritableSharedSpace(target) {
            AddToRememberedSet_3((*this).base.base.base.base.heap_, host, slot.base.address());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask {
    pub base: JobTask,
    pub heap_: *mut Heap,
    pub scavengers_: *mut vector_unique_ptr_Scavenger,
    pub old_to_new_chunks_: vector_b750,
    pub remaining_memory_chunks_: atomic_usize,
    pub generator_: IndexGenerator,
    pub copied_list_: *const Worklist_ScavengedObjectListEntry_256,
    pub promoted_list_: *const Worklist_ScavengedObjectListEntry_256,
    pub trace_id_: usize,
    pub estimate_concurrency_: *mut atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask_vtable {
    pub destroy: unsafe fn(*mut ScavengerJobTask),
    pub delete: unsafe fn(*mut ScavengerJobTask),
    pub Run: unsafe fn(*mut ScavengerJobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ScavengerJobTask, usize) -> usize,
}

pub static ScavengerJobTask_VTABLE: rt::Const<(rt::VTable<ScavengerJobTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerJobTask_vtable {
        destroy: ScavengerJobTask::dtor,
        delete: |p0| unsafe {
            ScavengerJobTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ScavengerJobTask::Run,
        GetMaxConcurrency: ScavengerJobTask::GetMaxConcurrency,
    },
},));

impl ScavengerJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ScavengerJobTask_VTABLE.0.0.slots as *const rt::Table;
        IndexGenerator::dtor(&raw mut (*this).generator_);
        vector_b750::dtor(&raw mut (*this).old_to_new_chunks_);
        JobTask::dtor(this as *mut JobTask);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        scavengers: *mut vector_unique_ptr_Scavenger,
        old_to_new_chunks: *mut vector_b750,
        copied_list: *const Worklist_ScavengedObjectListEntry_256,
        promoted_list: *const Worklist_ScavengedObjectListEntry_256,
        estimate_concurrency: *mut atomic_usize,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const ScavengerJobTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).scavengers_ = scavengers;
        (*this).old_to_new_chunks_ = vector_b750::new_vector_b750_ref(old_to_new_chunks);
        (*this).remaining_memory_chunks_ =
            atomic_usize::new_usize(vector_b750::size(&raw const (*this).old_to_new_chunks_));
        IndexGenerator::ctor(&raw mut (*this).generator_, vector_b750::size(&raw const (*this).old_to_new_chunks_));
        (*this).copied_list_ = copied_list;
        (*this).promoted_list_ = promoted_list;
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize;
        (*this).estimate_concurrency_ = estimate_concurrency;
    }

    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap_)));
        __atomic_base_usize_1::fetch_add(
            (*this).estimate_concurrency_ as *mut __atomic_base_usize_1,
            1,
            memory_order_relaxed,
        );
        let scavenger: *mut Scavenger = (*vector_unique_ptr_Scavenger::op_index(
            (*this).scavengers_,
            ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as usize,
        ))
        .get();
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_PARALLEL,
                thread_kind::kMain,
            ));
            Self::ProcessItems(this, delegate, scavenger);
        } else {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
                thread_kind::kBackground,
            ));
            Self::ProcessItems(this, delegate, scavenger);
        }
    }

    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        // We need to account for local segments held by worker_count in addition to
        // GlobalPoolSize() of copied_list_, pinned_list_ and promoted_list_.
        let wanted_num_workers: usize =
            __atomic_base_usize_0::load(&raw const (*this).remaining_memory_chunks_.base.base, memory_order_relaxed)
                .max(
                    worker_count
                        .wrapping_add(Worklist_ScavengedObjectListEntry_256::Size((*this).copied_list_))
                        .wrapping_add(Worklist_ScavengedObjectListEntry_256::Size((*this).promoted_list_)),
                );
        if !Heap::ShouldUseBackgroundThreads((*this).heap_) || Heap::ShouldOptimizeForBattery((*this).heap_) {
            return wanted_num_workers.min(1);
        }
        vector_unique_ptr_Scavenger::size((*this).scavengers_).min(wanted_num_workers)
    }

    pub unsafe fn ProcessItems(this: *mut Self, delegate: *mut JobDelegate, scavenger: *mut Scavenger) {
        let mut scavenging_time: f64 = 0.0;
        {
            let _scope = rt::scoped(TimedScope::new(&raw mut scavenging_time));
            Self::ConcurrentScavengePages(this, scavenger);
            Scavenger::Process(scavenger, delegate);
        }
        if (*v8_flags.p()).trace_parallel_scavenge.to_bool() {
            PrintIsolate(
                Heap::isolate((*this).heap_) as *mut rt::c_void,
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

    pub unsafe fn ConcurrentScavengePages(this: *mut Self, scavenger: *mut Scavenger) {
        while __atomic_base_usize_0::load(&raw const (*this).remaining_memory_chunks_.base.base, memory_order_relaxed)
            > 0
        {
            let mut index = IndexGenerator::GetNext(&raw mut (*this).generator_);
            if !index.__Cr_to_bool_const_8ddb6() {
                return;
            }
            let mut i = *optional_usize::__Cr_op_deref_ab5e7(&raw mut index);
            while i < vector_b750::size(&raw const (*this).old_to_new_chunks_) {
                let work_item: *mut pair_ParallelWorkItem_MutablePage_ptr =
                    vector_b750::op_index(&raw mut (*this).old_to_new_chunks_, i);
                if !ParallelWorkItem::TryAcquire(&raw mut (*work_item).first) {
                    break;
                }
                Scavenger::ScavengePage(scavenger, (*work_item).second);
                if __atomic_base_usize_1::fetch_sub(
                    &raw mut (*this).remaining_memory_chunks_.base,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PinnedObjectEntry {
    pub address: usize,
    pub map_word: MapWord,
    pub size: SafeHeapObjectSize,
    pub metadata: *mut MutablePage,
}

// Quarantined pages must be swept before the next GC. If the next GC uses
// conservative scanning and encounters a stale object left over from a
// previous GC, this can result in memory corruptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_QuarantinedPageSweeper {
    pub heap_: *mut Heap,
    pub job_handle_: unique_ptr_JobHandle,
}

impl ScavengerCollector_QuarantinedPageSweeper {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self { heap_: heap, job_handle_: unique_ptr_JobHandle::new_default_delete_JobHandle_0() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::IsSweeping(this) {
            Self::FinishSweeping(this);
        }
        unique_ptr_JobHandle::dtor(&raw mut (*this).job_handle_);
    }

    #[inline]
    pub unsafe fn IsSweeping(this: *const Self) -> bool { !(*this).job_handle_.get().is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_QuarantinedPageSweeper_JobTask {
    pub base: JobTask,
    pub heap_: *mut Heap,
    pub trace_id_: usize,
    pub should_zap_: bool,
    pub pinned_objects_: PinnedObjects,
    pub is_done_: atomic_bool,
    pub pinned_object_per_page_: unordered_map_MemoryChunk_ptr_0661,
    pub next_page_iterator_: __hash_map_iterator_e778,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable {
    pub destroy: unsafe fn(*mut ScavengerCollector_QuarantinedPageSweeper_JobTask),
    pub delete: unsafe fn(*mut ScavengerCollector_QuarantinedPageSweeper_JobTask),
    pub Run: unsafe fn(*mut ScavengerCollector_QuarantinedPageSweeper_JobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ScavengerCollector_QuarantinedPageSweeper_JobTask, usize) -> usize,
}

pub static ScavengerCollector_QuarantinedPageSweeper_JobTask_VTABLE: rt::Const<(
    rt::VTable<ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable {
        destroy: ScavengerCollector_QuarantinedPageSweeper_JobTask::dtor,
        delete: |p0| unsafe {
            ScavengerCollector_QuarantinedPageSweeper_JobTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ScavengerCollector_QuarantinedPageSweeper_JobTask::Run,
        GetMaxConcurrency: ScavengerCollector_QuarantinedPageSweeper_JobTask::GetMaxConcurrency,
    },
},));

impl ScavengerCollector_QuarantinedPageSweeper_JobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const ScavengerCollector_QuarantinedPageSweeper_JobTask_VTABLE.0.0.slots as *const rt::Table;
        unordered_map_MemoryChunk_ptr_0661::dtor(&raw mut (*this).pinned_object_per_page_);
        PinnedObjects::dtor(&raw mut (*this).pinned_objects_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        (if __atomic_base_bool_0::load(&raw const (*this).is_done_.base, memory_order_relaxed) { 0i32 } else { 1i32 })
            as usize
    }
}

impl ScavengerCollector {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).quarantined_page_sweeper_ = make_unique_5edb(heap);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_QuarantinedPageSweeper::dtor(&raw mut (*this).quarantined_page_sweeper_);
    }
}

// Helper class for updating weak global handles. There's no additional scavenge
// processing required here as this phase runs after actual scavenge.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitor {
    pub base: RootVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitor_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor),
    pub delete: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor),
    pub VisitRootPointers: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const GlobalHandlesWeakRootsUpdatingVisitor) -> GarbageCollector,
}

pub static GlobalHandlesWeakRootsUpdatingVisitor_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesWeakRootsUpdatingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesWeakRootsUpdatingVisitor_vtable {
        destroy: GlobalHandlesWeakRootsUpdatingVisitor::dtor,
        delete: |p0| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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

impl GlobalHandlesWeakRootsUpdatingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new() };
        this.base.vptr = &raw const GlobalHandlesWeakRootsUpdatingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::UpdatePointer(this, p);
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
            Self::UpdatePointer(this, p);
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn UpdatePointer(this: *mut Self, p: FullObjectSlot) {
        let object: Tagged_Object = p.op_deref();
        // The object may be in the old generation as global handles over
        // approximates the list of young nodes. This checks also bails out for
        // Smis.
        if !HeapLayout::InYoungGeneration(object) {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        rt::check!(Heap::InFromPage_Tagged_HeapObject(heap_object), V8_Fatal, c"Heap::InFromPage(heap_object)");
        let first_word = HeapObject::map_word_RelaxedLoadTag(heap_object.op_arrow(), kRelaxedLoad);
        rt::check!(first_word.IsForwardingAddress(), V8_Fatal, c"first_word.IsForwardingAddress()");
        let dest: Tagged_HeapObject = first_word.ToForwardingAddress(heap_object);
        if heap_object.base.op_eq_1_usize(dest.base) {
            return;
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(FullHeapObjectSlot::new_FullObjectSlot(p.base), dest);
    }
}

// Remove this crashkey after chromium:1010312 is fixed.
pub static g_dump_type_crash_key_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static g_active_heap_dumps: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn GetDumpTypeCrashKey() -> *mut rt::c_void {
    if GetDumpTypeCrashKey_key_guard.begin() {
        *GetDumpTypeCrashKey_key.p() = V8::AllocateCrashKey(c"dump-type".as_ptr(), crash_key_size::Size32);
        GetDumpTypeCrashKey_key_guard.end();
    }
    *GetDumpTypeCrashKey_key.p()
}

pub static GetDumpTypeCrashKey_key: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static GetDumpTypeCrashKey_key_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ScopedFullHeapCrashKey {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).active_ = V8::HasCrashKeyCallbacks();
        if !(*this).active_ {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(g_dump_type_crash_key_mutex.p())));
        let v_2 = *g_active_heap_dumps.p();
        *g_active_heap_dumps.p() = v_2.wrapping_add(1);
        if v_2 == 0 {
            V8::SetCrashKey(GetDumpTypeCrashKey(), string_view { __data_: c"heap".as_ptr(), __size_: 4 });
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            if !(*this).active_ {
                return;
            }
            let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(g_dump_type_crash_key_mutex.p())));
            *g_active_heap_dumps.p() = (*g_active_heap_dumps.p()).wrapping_sub(1);
            if *g_active_heap_dumps.p() == 0 {
                V8::SetCrashKey(GetDumpTypeCrashKey(), string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 });
            }
        }
    }
}

// A conservative stack scanning visitor implementation that:
// 1) Filters out non-young objects, and
// 2) Use the marking bitmap as a temporary object start bitmap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase_50d8,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationConservativeStackVisitor_vtable {
    pub destroy: unsafe fn(*mut YoungGenerationConservativeStackVisitor),
    pub delete: unsafe fn(*mut YoungGenerationConservativeStackVisitor),
    pub VisitPointer: unsafe fn(*mut YoungGenerationConservativeStackVisitor, *const rt::c_void),
}

impl rt::Destroy for YoungGenerationConservativeStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationConservativeStackVisitor) {
        YoungGenerationConservativeStackVisitor::dtor(this)
    }
}

pub static YoungGenerationConservativeStackVisitor_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationConservativeStackVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationConservativeStackVisitor_vtable {
        destroy: YoungGenerationConservativeStackVisitor::dtor,
        delete: |p0| unsafe {
            YoungGenerationConservativeStackVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: |p0, p1| unsafe {
            ConservativeStackVisitorBase_50d8::VisitPointer(p0 as *mut ConservativeStackVisitorBase_50d8, p1)
        },
    },
},));

impl YoungGenerationConservativeStackVisitor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, root_visitor: *mut RootVisitor) {
        *(this as *mut ConservativeStackVisitorBase_50d8) =
            ConservativeStackVisitorBase_50d8::new(isolate, root_visitor);
        (*this).base.base.vptr =
            &raw const YoungGenerationConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const YoungGenerationConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        let range_1: *mut SemiSpace =
            SemiSpaceNewSpace::from_space(Heap::semi_space_new_space(Isolate::heap((*this).isolate_)));
        let mut begin_1 = SemiSpace::begin(range_1);
        let end_1 = SemiSpace::end(range_1);
        while begin_1.op_ne(end_1) {
            let page = PageIterator::op_deref(&raw mut begin_1);
            MarkingBitmap::Clear_1(MutablePage::marking_bitmap(page as *mut MutablePage));
            PageIterator::op_inc(&raw mut begin_1);
        }
        ConservativeStackVisitorBase_50d8::dtor(this as *mut ConservativeStackVisitorBase_50d8);
    }

    #[inline]
    pub unsafe fn FilterPage(chunk: *const MemoryChunk) -> bool { MemoryChunk::IsFromPage(chunk) }

    #[inline]
    pub unsafe fn FilterLargeObject(object: Tagged_HeapObject, map_word: MapWord) -> bool {
        !HeapLayout::IsSelfForwarded_MapWord(object, map_word)
    }

    #[inline]
    pub unsafe fn FilterNormalObject(object: Tagged_HeapObject, map_word: MapWord, bitmap: *mut MarkingBitmap) -> bool {
        if map_word.IsForwardingAddress() {
            return false;
        }
        MarkBit::Set_1(&mut MarkingBitmap::MarkBitFromAddress_MarkingBitmap_ptr_usize(
            bitmap,
            HeapObject::address(object.op_arrow()),
        ));
        true
    }

    #[inline]
    pub unsafe fn HandleObjectFound(object: Tagged_HeapObject, object_size: usize, bitmap: *mut MarkingBitmap) {
        let object_address = HeapObject::address(object.op_arrow());
        if object_address.wrapping_add(object_size)
            < BasePage::area_end(NormalPage::FromHeapObject(object) as *const BasePage)
        {
            MarkBit::Set_1(&mut MarkingBitmap::MarkBitFromAddress_MarkingBitmap_ptr_usize(
                bitmap,
                object_address.wrapping_add(object_size),
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase_ConservativeObjectPinningVisitor {
    pub base: RootVisitor,
    pub heap_: *const Heap,
    pub scavenger_: *mut Scavenger,
    pub pinned_objects_: *mut PinnedObjects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_vtable {
    pub destroy: unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor),
    pub delete: unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor),
    pub VisitRootPointers:
        unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer:
        unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor, usize, usize),
    pub Synchronize:
        unsafe fn(*mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ObjectPinningVisitorBase_ConservativeObjectPinningVisitor) -> GarbageCollector,
}

pub static ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_vtable {
        destroy: ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::dtor,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::VisitRootPointers(
                p0,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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

impl ObjectPinningVisitorBase_ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase_PreciseObjectPinningVisitor {
    pub base: RootVisitor,
    pub heap_: *const Heap,
    pub scavenger_: *mut Scavenger,
    pub pinned_objects_: *mut PinnedObjects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase_PreciseObjectPinningVisitor_vtable {
    pub destroy: unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor),
    pub delete: unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor),
    pub VisitRootPointers:
        unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor, usize, usize),
    pub Synchronize:
        unsafe fn(*mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ObjectPinningVisitorBase_PreciseObjectPinningVisitor) -> GarbageCollector,
}

pub static ObjectPinningVisitorBase_PreciseObjectPinningVisitor_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBase_PreciseObjectPinningVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPinningVisitorBase_PreciseObjectPinningVisitor_vtable {
        destroy: ObjectPinningVisitorBase_PreciseObjectPinningVisitor::dtor,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase_PreciseObjectPinningVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase_PreciseObjectPinningVisitor::VisitRootPointers(
                p0,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase_PreciseObjectPinningVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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

impl ObjectPinningVisitorBase_PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }
}

impl ObjectPinningVisitorBase_ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), heap_: heap, scavenger_: scavenger, pinned_objects_: pinned_objects };
        this.base.vptr =
            &raw const ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ObjectPinningVisitorBase_PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this =
            Self { base: RootVisitor::new(), heap_: heap, scavenger_: scavenger, pinned_objects_: pinned_objects };
        this.base.vptr =
            &raw const ObjectPinningVisitorBase_PreciseObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ObjectPinningVisitorBase_ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        ConservativeObjectPinningVisitor::HandlePointer(this as *mut ConservativeObjectPinningVisitor, p);
    }
}

impl ObjectPinningVisitorBase_PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        PreciseObjectPinningVisitor::HandlePointer(this as *mut PreciseObjectPinningVisitor, p);
    }
}

impl ObjectPinningVisitorBase_ConservativeObjectPinningVisitor {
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
            ConservativeObjectPinningVisitor::HandlePointer(this as *mut ConservativeObjectPinningVisitor, p);
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }
}

impl ObjectPinningVisitorBase_PreciseObjectPinningVisitor {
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
            PreciseObjectPinningVisitor::HandlePointer(this as *mut PreciseObjectPinningVisitor, p);
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }
}

impl ObjectPinningVisitorBase_ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn HandleHeapObject(this: *mut Self, object: Tagged_HeapObject) {
        if Scavenger::PromoteIfLargeObject((*this).scavenger_, object) {
            // Large objects are not moved and thus don't require pinning. Instead,
            // we scavenge large pages eagerly to keep them from being reclaimed (if
            // the page is only reachable from stack).
            return;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let metadata = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate((*this).heap_)),
            SourceLocation::CurrentIfDebug(),
        );
        let object_address: usize = object.address();
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        let object_size = HeapObject::SafeSizeFromMap(object.op_arrow(), map_word.ToMap());
        PinnedObjects::push_back(
            (*this).pinned_objects_,
            &mut PinnedObjectEntry { address: object_address, map_word, size: object_size, metadata },
        );
        if !BasePage::is_quarantined(metadata as *const BasePage) {
            BasePage::set_is_quarantined(metadata as *mut BasePage, true);
            if (*v8_flags.p()).scavenger_promote_quarantined_pages.to_bool()
                && (Scavenger::promote_all_young_objects((*this).scavenger_)
                    || SemiSpaceNewSpace::ShouldPageBePromoted(Heap::semi_space_new_space((*this).heap_), chunk))
            {
                BasePage::set_will_be_promoted(metadata as *mut BasePage, true);
            }
        }
        Scavenger::PinAndPushObject((*this).scavenger_, metadata, object, map_word);
    }
}

impl ObjectPinningVisitorBase_PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn HandleHeapObject(this: *mut Self, object: Tagged_HeapObject) {
        if Scavenger::PromoteIfLargeObject((*this).scavenger_, object) {
            // Large objects are not moved and thus don't require pinning. Instead,
            // we scavenge large pages eagerly to keep them from being reclaimed (if
            // the page is only reachable from stack).
            return;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let metadata = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate((*this).heap_)),
            SourceLocation::CurrentIfDebug(),
        );
        let object_address: usize = object.address();
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        let object_size = HeapObject::SafeSizeFromMap(object.op_arrow(), map_word.ToMap());
        PinnedObjects::push_back(
            (*this).pinned_objects_,
            &mut PinnedObjectEntry { address: object_address, map_word, size: object_size, metadata },
        );
        if !BasePage::is_quarantined(metadata as *const BasePage) {
            BasePage::set_is_quarantined(metadata as *mut BasePage, true);
            if (*v8_flags.p()).scavenger_promote_quarantined_pages.to_bool()
                && (Scavenger::promote_all_young_objects((*this).scavenger_)
                    || SemiSpaceNewSpace::ShouldPageBePromoted(Heap::semi_space_new_space((*this).heap_), chunk))
            {
                BasePage::set_will_be_promoted(metadata as *mut BasePage, true);
            }
        }
        Scavenger::PinAndPushObject((*this).scavenger_, metadata, object, map_word);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase_ConservativeObjectPinningVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeObjectPinningVisitor),
    pub delete: unsafe fn(*mut ConservativeObjectPinningVisitor),
    pub VisitRootPointers: unsafe fn(*mut ConservativeObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ConservativeObjectPinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ConservativeObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ConservativeObjectPinningVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut ConservativeObjectPinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ConservativeObjectPinningVisitor) -> GarbageCollector,
}

pub static ConservativeObjectPinningVisitor_VTABLE: rt::Const<(rt::VTable<ConservativeObjectPinningVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeObjectPinningVisitor_vtable {
            destroy: ConservativeObjectPinningVisitor::dtor,
            delete: |p0| unsafe {
                ConservativeObjectPinningVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::VisitRootPointers(
                    p0 as *mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::VisitRootPointer(
                    p0 as *mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                )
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

impl ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::dtor(
            this as *mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor,
        );
    }

    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self {
            base: ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::new(heap, scavenger, pinned_objects),
        };
        this.base.base.vptr = &raw const ConservativeObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        ObjectPinningVisitorBase_ConservativeObjectPinningVisitor::HandleHeapObject(
            this as *mut ObjectPinningVisitorBase_ConservativeObjectPinningVisitor,
            Cast_HeapObject_Object_Tagged(p.op_deref(), SourceLocation::CurrentIfDebug()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase_PreciseObjectPinningVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitor_vtable {
    pub destroy: unsafe fn(*mut PreciseObjectPinningVisitor),
    pub delete: unsafe fn(*mut PreciseObjectPinningVisitor),
    pub VisitRootPointers: unsafe fn(*mut PreciseObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut PreciseObjectPinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut PreciseObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut PreciseObjectPinningVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut PreciseObjectPinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const PreciseObjectPinningVisitor) -> GarbageCollector,
}

pub static PreciseObjectPinningVisitor_VTABLE: rt::Const<(rt::VTable<PreciseObjectPinningVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PreciseObjectPinningVisitor_vtable {
            destroy: PreciseObjectPinningVisitor::dtor,
            delete: |p0| unsafe {
                PreciseObjectPinningVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ObjectPinningVisitorBase_PreciseObjectPinningVisitor::VisitRootPointers(
                    p0 as *mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                ObjectPinningVisitorBase_PreciseObjectPinningVisitor::VisitRootPointer(
                    p0 as *mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                )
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

impl PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ObjectPinningVisitorBase_PreciseObjectPinningVisitor::dtor(
            this as *mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor,
        );
    }

    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this =
            Self { base: ObjectPinningVisitorBase_PreciseObjectPinningVisitor::new(heap, scavenger, pinned_objects) };
        this.base.base.vptr = &raw const PreciseObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        let object: Tagged_Object = p.op_deref();
        if !object.base.IsHeapObject() {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        if !MemoryChunk::IsFromPage(MemoryChunk::FromHeapObject_HeapObject(heap_object)) {
            return;
        }
        if HeapLayout::IsSelfForwarded(heap_object) {
            return;
        }
        ObjectPinningVisitorBase_PreciseObjectPinningVisitor::HandleHeapObject(
            this as *mut ObjectPinningVisitorBase_PreciseObjectPinningVisitor,
            heap_object,
        );
    }
}

// A visitor for treating precise references conservatively (by passing them to
// the conservative stack visitor). This visitor is used for streesing object
// pinning in Scavenger.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitor {
    pub base: RootVisitor,
    pub stack_visitor_: *mut YoungGenerationConservativeStackVisitor,
    pub rng_: *mut RandomNumberGenerator,
    pub stressing_threshold_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitor_vtable {
    pub destroy: unsafe fn(*mut TreatConservativelyVisitor),
    pub delete: unsafe fn(*mut TreatConservativelyVisitor),
    pub VisitRootPointers: unsafe fn(*mut TreatConservativelyVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut TreatConservativelyVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut TreatConservativelyVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut TreatConservativelyVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut TreatConservativelyVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const TreatConservativelyVisitor) -> GarbageCollector,
}

pub static TreatConservativelyVisitor_VTABLE: rt::Const<(rt::VTable<TreatConservativelyVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TreatConservativelyVisitor_vtable {
            destroy: TreatConservativelyVisitor::dtor,
            delete: |p0| unsafe {
                TreatConservativelyVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                TreatConservativelyVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                TreatConservativelyVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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

impl TreatConservativelyVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(v: *mut YoungGenerationConservativeStackVisitor, heap: *mut Heap) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            stack_visitor_: v,
            rng_: Isolate::fuzzer_rng(Heap::isolate(heap)),
            stressing_threshold_: 0.0,
        };
        this.base.vptr = &raw const TreatConservativelyVisitor_VTABLE.0.0.slots as *const rt::Table;
        this.stressing_threshold_ = if (*v8_flags.p()).stress_scavenger_conservative_object_pinning_random.to_bool() {
            RandomNumberGenerator::NextDouble(this.rng_)
        } else {
            0.0
        };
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
        if RandomNumberGenerator::NextDouble((*this).rng_) < (*this).stressing_threshold_ {
            return;
        }
        let object: Tagged_Object = p.op_deref();
        ConservativeStackVisitorBase_50d8::VisitPointer(
            (*this).stack_visitor_ as *mut ConservativeStackVisitorBase_50d8,
            object.base.ptr() as *mut rt::c_void,
        );
    }
}

pub unsafe fn PinObjectsConservative(
    heap: *mut Heap,
    scavenger: *mut Scavenger,
    pinned_objects: *mut PinnedObjects,
    stack_scan_mode: Heap_StackScanMode,
) {
    let isolate = Heap::isolate(heap);
    let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
        Heap::tracer(heap),
        GCTracer_Scope::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE,
        thread_kind::kMain,
    ));
    let mut conservative_pinning_visitor = ConservativeObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    // Scavenger reuses the page's marking bitmap as a temporary object
    // start bitmap. Stack scanning will incrementally build the map as it
    // searches through pages.
    let mut stack_visitor = rt::room!(YoungGenerationConservativeStackVisitor);
    YoungGenerationConservativeStackVisitor::ctor(
        &raw mut stack_visitor,
        isolate,
        &raw mut conservative_pinning_visitor.base.base,
    );
    let _stack_visitor = rt::guard(&raw mut stack_visitor);
    // Marker was already set by Heap::CollectGarbage.
    Heap::IterateConservativeStackRoots(heap, &raw mut stack_visitor as *mut StackVisitor, stack_scan_mode);
    if (*v8_flags.p()).stress_scavenger_conservative_object_pinning.to_bool() {
        let mut handles_visitor = TreatConservativelyVisitor::new(&raw mut stack_visitor, heap);
        Heap::IterateRootsForPrecisePinning(heap, &raw mut handles_visitor as *mut RootVisitor);
    }
}

pub unsafe fn PinObjectsPrecise(heap: *mut Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) {
    let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
        Heap::tracer(heap),
        GCTracer_Scope::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE,
        thread_kind::kMain,
    ));
    let mut precise_pinning_visitor = PreciseObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    let mut left_trim_visitor = rt::room!(ClearStaleLeftTrimmedPointerVisitor);
    ClearStaleLeftTrimmedPointerVisitor::ctor(
        &raw mut left_trim_visitor,
        heap,
        &raw mut precise_pinning_visitor.base.base,
    );
    Heap::IterateRootsForPrecisePinning(heap, &raw mut left_trim_visitor as *mut RootVisitor);
}

pub unsafe fn RestorePinnedObjects(new_space: *mut SemiSpaceNewSpace, pinned_objects: *const PinnedObjects) {
    let mut quarantined_objects_size: usize = 0;
    let mut begin_1 = PinnedObjects::begin_const(pinned_objects);
    let end_1 = PinnedObjects::end_const(pinned_objects);
    while !op_eq___wrap_iter_const_PinnedObjectEntry_ptr_ref(begin_1, end_1) {
        let parts: *const PinnedObjectEntry = begin_1.op_deref();
        let object = HeapObject::FromAddress((*parts).address);
        HeapObject::set_map_word(object.op_arrow(), (*parts).map_word.ToMap(), kRelaxedStore);
        if !BasePage::will_be_promoted((*parts).metadata as *const BasePage) {
            quarantined_objects_size = quarantined_objects_size
                .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*parts).size) as usize);
        }
        __wrap_iter_const_PinnedObjectEntry_ptr::op_inc(&raw mut begin_1);
    }
    SemiSpaceNewSpace::SetQuarantinedSize(new_space, quarantined_objects_size);
}

pub unsafe fn QuarantinePinnedPages(new_space: *mut SemiSpaceNewSpace) {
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
            NewSpace::PromotePageToOldSpace(new_space as *mut NewSpace, current_page, kDoNotLinkCategory);
        } else {
            SemiSpaceNewSpace::MoveQuarantinedPage(new_space, current_page);
        }
    }
}

impl ScavengerCollector_QuarantinedPageSweeper_JobTask {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, pinned_objects: *const PinnedObjects) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const ScavengerCollector_QuarantinedPageSweeper_JobTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize;
        (*this).should_zap_ = ShouldZapGarbage();
        PinnedObjects::ctor(&raw mut (*this).pinned_objects_, pinned_objects);
        (*this).is_done_ = atomic_bool::new_bool(false);
        (*this).pinned_object_per_page_ = unordered_map_MemoryChunk_ptr_0661::new();
        (*this).next_page_iterator_ = __hash_map_iterator_e778::new();
    }

    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap_)));
        let is_main_thread: bool = ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate)
            && Heap::IsMainThread((*this).heap_);
        let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground },
        ));
        if unordered_map_MemoryChunk_ptr_0661::empty(&raw const (*this).pinned_object_per_page_) {
            // Populate the per page map.
            for entry in rt::each(
                PinnedObjects::begin(&raw mut (*this).pinned_objects_).__i_,
                PinnedObjects::end(&raw mut (*this).pinned_objects_).__i_,
            ) {
                let chunk = MemoryChunk::FromAddress((*entry).address);
                let objects_for_page: *mut vector_pair_usize_usize = unordered_map_MemoryChunk_ptr_0661::op_index(
                    &raw mut (*this).pinned_object_per_page_,
                    &raw const chunk,
                );
                vector_pair_usize_usize::emplace_back_usize_ref_u32_ref(
                    objects_for_page,
                    &raw const (*entry).address,
                    SafeHeapObjectSize::value_const(&raw const (*entry).size),
                );
            }
            // Initialize the iterator.
            (*this).next_page_iterator_ =
                unordered_map_MemoryChunk_ptr_0661::begin(&raw mut (*this).pinned_object_per_page_);
        }
        // Sweep all quarantined pages.
        while !op_eq___hash_map_iterator_e778_ref(
            (*this).next_page_iterator_,
            unordered_map_MemoryChunk_ptr_0661::end(&raw mut (*this).pinned_object_per_page_),
        ) {
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return;
            }
            let chunk = (*(*this).next_page_iterator_.op_arrow()).first;
            let page = MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate((*this).heap_)) as *mut NormalPage;
            if BasePage::owner_identity(page as *const BasePage) as i32 == NEW_SPACE as i32 {
                {
                    rt::large_temp!(t_1, __Cr_function_fn_e5c12);
                    __Cr_function_fn_e5c12::ctor_fn_void(t_1.p(), Some(Self::CreateFillerFreeSpaceHandler));
                    Self::SweepPage(
                        this,
                        t_1.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator_.op_arrow()).second,
                    )
                };
            } else {
                let _guard = rt::scoped(MutexGuard::new_Mutex_ref(MutablePage::mutex(page as *mut MutablePage)));
                let filler_size_on_page: usize = {
                    rt::large_temp!(t_2, __Cr_function_fn_e5c12);
                    __Cr_function_fn_e5c12::ctor_fn_void(t_2.p(), Some(Self::AddToFreeListFreeSpaceHandler));
                    Self::SweepPage(
                        this,
                        t_2.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator_.op_arrow()).second,
                    )
                };
                let old_space = MutablePage::owner(page as *const MutablePage) as *mut OldSpace;
                OldSpace::RelinkQuarantinedPageFreeList(old_space, page, filler_size_on_page);
            }
            __hash_map_iterator_e778::op_post_inc(&raw mut (*this).next_page_iterator_, 0);
        }
        __atomic_base_bool_0::store(&raw mut (*this).is_done_.base, true, memory_order_relaxed);
        unordered_map_MemoryChunk_ptr_0661::clear(&raw mut (*this).pinned_object_per_page_);
        PinnedObjects::clear(&raw mut (*this).pinned_objects_);
    }

    // static
    pub unsafe fn CreateFillerFreeSpaceHandler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            ZapBlock(address, size, ZapValue());
        }
        Heap::CreateFillerObjectAt(
            heap,
            address,
            size as i32,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new(),
        );
    }

    // static
    pub unsafe fn AddToFreeListFreeSpaceHandler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            ZapBlock(address, size, ZapValue());
        }
        let old_space = Heap::old_space(heap);
        PagedSpaceBase::FreeDuringSweep(old_space as *mut PagedSpaceBase, address, size);
    }

    pub unsafe fn SweepPage(
        this: *mut Self,
        free_space_handler: *mut __Cr_function_fn_e5c12,
        chunk: *mut MemoryChunk,
        page: *mut NormalPage,
        pinned_objects_on_page: *mut vector_pair_usize_usize,
    ) -> usize {
        let mut start = BasePage::area_start(page as *const BasePage);
        sort___wrap_iter_pair_usize_usize_ptr(
            vector_pair_usize_usize::begin(pinned_objects_on_page),
            vector_pair_usize_usize::end(pinned_objects_on_page),
        );
        let mut filler_size_on_page: usize = 0;
        let mut begin_1 = vector_pair_usize_usize::begin(pinned_objects_on_page);
        let end_1 = vector_pair_usize_usize::end(pinned_objects_on_page);
        while !op_eq___wrap_iter_pair_usize_usize_ptr_ref(begin_1, end_1) {
            let parts: *const pair_usize_usize = begin_1.op_deref();
            let object_adress: *const usize = get_0_usize_usize(parts);
            let object_size: *const usize = get_1_usize_usize(parts);
            if start != *object_adress {
                let filler_size: usize = (*object_adress).wrapping_sub(start);
                __Cr_function_fn_e5c12::call(
                    free_space_handler,
                    (*this).heap_,
                    start,
                    filler_size,
                    (*this).should_zap_,
                );
                filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
            }
            start = (*object_adress).wrapping_add(*object_size);
            __wrap_iter_pair_usize_usize_ptr::op_inc(&raw mut begin_1);
        }
        let end = BasePage::area_end(page as *const BasePage);
        if start != end {
            let filler_size: usize = end.wrapping_sub(start);
            __Cr_function_fn_e5c12::call(free_space_handler, (*this).heap_, start, filler_size, (*this).should_zap_);
            filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
        }
        filler_size_on_page
    }
}

impl ScavengerCollector_QuarantinedPageSweeper {
    pub unsafe fn StartSweeping(this: *mut Self, pinned_objects: *const PinnedObjects) {
        let mut job = make_unique_JobTask_c7b8((*this).heap_, pinned_objects);
        let _job = rt::guard(&raw mut job);
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).job_handle_,
            &mut rt::scoped(Platform::PostJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_JobTask_1a2db::new_JobTask_b74c(&raw mut job),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca912.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn FinishSweeping(this: *mut Self) {
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        unique_ptr_JobHandle::reset(&raw mut (*this).job_handle_, std::ptr::null_mut::<JobHandle>());
    }
}

// Helper class for turning the scavenger into an object visitor that is also
// filtering out non-HeapObjects and objects which do not reside in new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitor {
    pub base: RootVisitor,
    pub scavenger_: *mut Scavenger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitor_vtable {
    pub destroy: unsafe fn(*mut RootScavengeVisitor),
    pub delete: unsafe fn(*mut RootScavengeVisitor),
    pub VisitRootPointers: unsafe fn(*mut RootScavengeVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RootScavengeVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RootScavengeVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RootScavengeVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut RootScavengeVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RootScavengeVisitor) -> GarbageCollector,
}

impl rt::Destroy for RootScavengeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RootScavengeVisitor) { RootScavengeVisitor::dtor(this) }
}

pub static RootScavengeVisitor_VTABLE: rt::Const<(rt::VTable<RootScavengeVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootScavengeVisitor_vtable {
            destroy: RootScavengeVisitor::dtor,
            delete: |p0| unsafe {
                RootScavengeVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootScavengeVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootScavengeVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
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
            collector: RootScavengeVisitor::collector,
        },
    },));

impl RootScavengeVisitor {
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { garbage_collector::SCAVENGER }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerEphemeronProcessor {
    pub _empty: u8,
}

impl ScavengerEphemeronProcessor {
    #[inline]
    pub unsafe fn Process(heap: *mut Heap, ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128) {
        Self::ClearYoungEphemerons(ephemeron_table_list);
        Self::ClearOldEphemerons(heap);
    }

    // Clear ephemeron entries from EphemeronHashTables in new-space whenever the
    // entry has a dead new-space key.
    #[inline]
    pub unsafe fn ClearYoungEphemerons(ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128) {
        Worklist_Tagged_EphemeronHashTable_128::Iterate_Lambda(
            ephemeron_table_list,
            ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda { _empty: 0 },
        );
        Worklist_Tagged_EphemeronHashTable_128::Clear(ephemeron_table_list);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda {
    pub _empty: u8,
}

impl ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, table: Tagged_EphemeronHashTable) {
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::new_CompressedObjectSlot(
                    TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                        &raw const (*table.op_arrow()).base.base.base.base.base,
                        HashTable_0777::EntryToIndex(i) as u32,
                    )
                    .base,
                );
                let key: Tagged_HeapObject = key_slot.ToHeapObject();
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::InFromPage_Tagged_HeapObject(key) {
                    break 'next;
                }
                let map_word = HeapObject::map_word_RelaxedLoadTag(key.op_arrow(), kRelaxedLoad);
                if !map_word.IsForwardingAddress() {
                    ObjectHashTableBase_9f5f::RemoveEntry(table.op_arrow() as *mut ObjectHashTableBase_9f5f, i);
                } else {
                    key_slot.StoreHeapObject(map_word.ToForwardingAddress(key));
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }
}

impl ScavengerEphemeronProcessor {
    // Clear ephemeron entries from EphemeronHashTables in old-space whenever the
    // entry has a dead new-space key.
    #[inline]
    pub unsafe fn ClearOldEphemerons(heap: *mut Heap) {
        let table_map = EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set(heap));
        let mut it = unordered_map_5a3f::begin(table_map);
        while !op_eq___hash_map_iterator_3c02_ref(it, unordered_map_5a3f::end(table_map)) {
            let table = (*it.op_arrow()).first;
            let indices: *mut flat_hash_set_i32_Hash_i32_e113 = &raw mut (*it.op_arrow()).second;
            let mut iti = raw_hash_set_FlatHashSetPolicy_i32::begin(indices as *mut raw_hash_set_FlatHashSetPolicy_i32);
            while container_internal_op_ne_iterator_ref_iterator_ref_1c542(
                &raw const iti,
                &raw_hash_set_FlatHashSetPolicy_i32::end(indices as *mut raw_hash_set_FlatHashSetPolicy_i32),
            ) {
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::new_CompressedObjectSlot(
                    TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                        &raw const (*table.op_arrow()).base.base.base.base.base,
                        HashTable_0777::EntryToIndex(InternalIndex::new(
                            *raw_hash_set_FlatHashSetPolicy_i32_iterator::op_deref(&raw const iti) as usize,
                        )) as u32,
                    )
                    .base,
                );
                let key: Tagged_HeapObject = key_slot.ToHeapObject();
                // If the key is not young, we don't need it in the remembered set.
                if !HeapLayout::InYoungGeneration_Tagged_HeapObject(key) {
                    raw_hash_set_FlatHashSetPolicy_i32::erase(
                        indices as *mut raw_hash_set_FlatHashSetPolicy_i32,
                        raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0),
                    );
                }
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::InFromPage_Tagged_HeapObject(key) {
                    continue;
                }
                let map_word = HeapObject::map_word_RelaxedLoadTag(key.op_arrow(), kRelaxedLoad);
                if !map_word.IsForwardingAddress() {
                    ObjectHashTableBase_9f5f::RemoveEntry(
                        table.op_arrow() as *mut ObjectHashTableBase_9f5f,
                        InternalIndex::new(
                            *raw_hash_set_FlatHashSetPolicy_i32_iterator::op_deref(&raw const iti) as usize
                        ),
                    );
                    raw_hash_set_FlatHashSetPolicy_i32::erase(
                        indices as *mut raw_hash_set_FlatHashSetPolicy_i32,
                        raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0),
                    );
                } else {
                    let forwarded: Tagged_HeapObject = map_word.ToForwardingAddress(key);
                    key_slot.StoreHeapObject(forwarded);
                    if !HeapLayout::InYoungGeneration_Tagged_HeapObject(forwarded) {
                        // If the key was promoted out of new space, we don't need to keep
                        // it in the remembered set.
                        raw_hash_set_FlatHashSetPolicy_i32::erase(
                            indices as *mut raw_hash_set_FlatHashSetPolicy_i32,
                            raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0),
                        );
                    } else {
                        raw_hash_set_FlatHashSetPolicy_i32_iterator::op_inc(&raw mut iti);
                    }
                }
            }
            if raw_hash_set_FlatHashSetPolicy_i32::empty(indices as *const raw_hash_set_FlatHashSetPolicy_i32) {
                it = unordered_map_5a3f::erase(table_map, it);
            } else {
                __hash_map_iterator_3c02::op_inc(&raw mut it);
            }
        }
    }
}

pub unsafe fn SweepArrayBufferExtensions(heap: *mut Heap) {
    ArrayBufferSweeper::RequestSweep(
        Heap::array_buffer_sweeper(heap),
        array_buffer_sweeper_sweeping_type::kYoung,
        if {
            let this_1 = Heap::new_space(heap) as *const Space;
            ((**(this_1 as *const *const Space_vtable)).SizeOfObjects)(this_1)
        } == 0
        {
            array_buffer_sweeper_treat_all_young_as_promoted::kYes
        } else {
            array_buffer_sweeper_treat_all_young_as_promoted::kNo
        },
    );
}

// Returns true if all surviving young objects should be promoted in this
// scavenge. If most of the young generation survived the previous scavenge,
// objects surviving this scavenge are likely to survive the next one too.
// Promoting them right away avoids copying them first within the young
// generation and later again into the old generation.
pub unsafe fn ShouldPromoteAllYoungObjects(heap: *mut Heap) -> bool {
    if !(*v8_flags.p()).scavenger_high_survival_promotion.to_bool() {
        return false;
    }
    if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
        return false;
    }
    if !Heap::HasHighYoungGenerationSurvivalRate(heap) {
        return false;
    }
    if Heap::ShouldReduceMemory(heap) || Heap::ShouldOptimizeForMemoryUsage(heap) {
        return false;
    }
    Heap::CanPromoteYoungAndExpandOldGeneration(heap, 0)
}

pub unsafe fn NumberOfScavengeTasks(heap: *mut Heap) -> i32 {
    // The maximum number of scavenger tasks including the main thread. The actual
    // number of tasks is determined at runtime.
    if !(*v8_flags.p()).parallel_scavenge.to_bool() {
        return 1;
    }
    let num_scavenge_tasks: i32 =
        (SemiSpaceNewSpace::TotalCapacity(SemiSpaceNewSpace::From(Heap::new_space(heap))) as i32 / MB).wrapping_add(1);
    if NumberOfScavengeTasks_num_cores_guard.begin() {
        let this_1 = V8::GetCurrentPlatform();
        *NumberOfScavengeTasks_num_cores.p() =
            ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1).wrapping_add(1);
        NumberOfScavengeTasks_num_cores_guard.end();
    }
    let mut tasks: i32 = num_scavenge_tasks
        .min(NumberOfScavengeTasks_kMaxScavengerTasks)
        .min(*NumberOfScavengeTasks_num_cores.p())
        .max(1);
    if !Heap::CanPromoteYoungAndExpandOldGeneration(heap, tasks.wrapping_mul(NormalPage::kPageSize) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

// The maximum number of scavenger tasks including the main thread. The actual
// number of tasks is determined at runtime.
pub const NumberOfScavengeTasks_kMaxScavengerTasks: i32 = 8;

pub static NumberOfScavengeTasks_num_cores: rt::Global<i32> = rt::Global::zeroed();

pub static NumberOfScavengeTasks_num_cores_guard: rt::StaticGuard = rt::StaticGuard::new();

// Returns the size of all surviving new large objects.
pub unsafe fn HandleSurvivingNewLargeObjects(
    heap: *mut Heap,
    surviving_new_large_objects: *const vector_6a07,
) -> usize {
    let mut surviving_size: usize = 0;
    for surviving_object_map in rt::each(
        vector_6a07::begin(surviving_new_large_objects).__i_,
        vector_6a07::end_const(surviving_new_large_objects).__i_,
    ) {
        let mut begin_2 = unordered_map_9342::begin(surviving_object_map);
        let end_2 = unordered_map_9342::end(surviving_object_map);
        while !op_eq___hash_map_const_iterator_bbf4_ref(begin_2, end_2) {
            let update_info: *const pair_b12d = begin_2.op_deref();
            let object = (*update_info).first;
            let map = (*update_info).second;
            // Order is important here. We have to re-install the map to have access
            // to meta-data like size during page promotion.
            HeapObject::set_map_word(object.op_arrow(), map, kRelaxedStore);
            surviving_size = surviving_size.wrapping_add(*SafeHeapObjectSize::base_value_a903e(
                &mut HeapObject::SafeSizeFromMap(object.op_arrow(), map),
            ) as usize);
            let page = LargePage::FromHeapObject(Heap::isolate(heap), object);
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(BasePage::is_large(page as *const BasePage), V8_Fatal, c"page->is_large()");
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_AllocationSpace_AllocationSpace(
                BasePage::owner_identity(page as *const BasePage),
                NEW_LO_SPACE,
            );
            rt::check!(_cmp, V8_Fatal, c"page->owner_identity() == NEW_LO_SPACE");
            OldLargeObjectSpace::PromoteNewLargeObject(Heap::lo_space(heap), page);
            __hash_map_const_iterator_bbf4::op_inc(&raw mut begin_2);
        }
    }
    LargeObjectSpace::set_objects_size(Heap::new_lo_space(heap) as *mut LargeObjectSpace, 0);
    surviving_size
}

impl ScavengerCollector {
    pub unsafe fn CollectGarbage(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        let mut collect_full_heap_dump_if_crash = rt::room!(ScopedFullHeapCrashKey);
        ScopedFullHeapCrashKey::ctor(&raw mut collect_full_heap_dump_if_crash);
        let _collect_full_heap_dump_if_crash = rt::guard(&raw mut collect_full_heap_dump_if_crash);
        let new_space = SemiSpaceNewSpace::From(Heap::new_space((*this).heap_));
        SemiSpaceNewSpace::GarbageCollectionPrologue(new_space);
        SemiSpaceNewSpace::SwapSemiSpaces(new_space);
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        NewLargeObjectSpace::Flip(Heap::new_lo_space((*this).heap_));
        let mut empty_chunks = rt::room!(Worklist_MutablePage_ptr_64);
        Worklist_MutablePage_ptr_64::ctor(&raw mut empty_chunks);
        let _empty_chunks = rt::guard(&raw mut empty_chunks);
        let mut copied_list = rt::room!(Worklist_ScavengedObjectListEntry_256);
        Worklist_ScavengedObjectListEntry_256::ctor(&raw mut copied_list);
        let _copied_list = rt::guard(&raw mut copied_list);
        let mut promoted_list = rt::room!(Worklist_ScavengedObjectListEntry_256);
        Worklist_ScavengedObjectListEntry_256::ctor(&raw mut promoted_list);
        let _promoted_list = rt::guard(&raw mut promoted_list);
        let mut ephemeron_table_list = rt::room!(Worklist_Tagged_EphemeronHashTable_128);
        Worklist_Tagged_EphemeronHashTable_128::ctor(&raw mut ephemeron_table_list);
        let _ephemeron_table_list = rt::guard(&raw mut ephemeron_table_list);
        let mut js_weak_refs_list = rt::room!(Worklist_Tagged_JSWeakRef_64);
        Worklist_Tagged_JSWeakRef_64::ctor(&raw mut js_weak_refs_list);
        let _js_weak_refs_list = rt::guard(&raw mut js_weak_refs_list);
        let mut weak_cells_list = rt::room!(Worklist_Tagged_WeakCell_64);
        Worklist_Tagged_WeakCell_64::ctor(&raw mut weak_cells_list);
        let _weak_cells_list = rt::guard(&raw mut weak_cells_list);
        let mut pinned_objects = PinnedObjects::new();
        let _pinned_objects = rt::guard(&raw mut pinned_objects);
        let stack_scan_mode = Heap::ConservativeStackScanningModeForMinorGC((*this).heap_);
        let is_using_conservative_stack_scanning: bool =
            stack_scan_mode != heap_stack_scan_mode::kNone && Heap::IsGCWithStack((*this).heap_);
        let is_using_precise_pinning = Heap::ShouldUsePrecisePinningForMinorGC((*this).heap_);
        let should_handle_weak_objects_weakly: bool = (*v8_flags.p()).handle_weak_ref_weakly_in_minor_gc.to_bool()
            && !is_using_conservative_stack_scanning
            && !is_using_precise_pinning;
        let num_scavenge_tasks = NumberOfScavengeTasks((*this).heap_);
        let is_logging = Isolate::log_object_relocation(isolate);
        let promote_all_young_objects = ShouldPromoteAllYoungObjects((*this).heap_);
        // Create a separate scavenger for the main thread to use during root
        // iteration. This runs in parallel with background threads, so it needs
        // its own scavenger to avoid conflicts.
        rt::large!(main_thread_scavenger, Scavenger);
        Scavenger::ctor(
            main_thread_scavenger,
            (*this).heap_,
            is_logging,
            &raw mut empty_chunks,
            &raw mut copied_list,
            &raw mut promoted_list,
            &raw mut ephemeron_table_list,
            &raw mut js_weak_refs_list,
            &raw mut weak_cells_list,
            should_handle_weak_objects_weakly,
            promote_all_young_objects,
        );
        let _main_thread_scavenger = rt::guard(main_thread_scavenger);
        // Create scavengers for the parallel job (background threads + joining
        // thread).
        let mut scavengers = vector_unique_ptr_Scavenger::new();
        let _scavengers = rt::guard(&raw mut scavengers);
        vector_unique_ptr_Scavenger::reserve(&raw mut scavengers, num_scavenge_tasks as usize);
        for _ in 0..num_scavenge_tasks {
            vector_unique_ptr_Scavenger::emplace_back_unique_ptr_Scavenger(
                &raw mut scavengers,
                &mut rt::scoped(make_unique_Scavenger_d554(
                    (*this).heap_,
                    is_logging,
                    &raw mut empty_chunks,
                    &raw mut copied_list,
                    &raw mut promoted_list,
                    &raw mut ephemeron_table_list,
                    &raw mut js_weak_refs_list,
                    &raw mut weak_cells_list,
                    should_handle_weak_objects_weakly,
                    promote_all_young_objects,
                ))
                .0,
            );
        }
        {
            let _gc_tracer_scope5 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
                thread_kind::kMain,
            ));
            TracedHandles::ComputeWeaknessForYoungObjects(Isolate::traced_handles(isolate));
        }
        let mut old_to_new_chunks = vector_b750::new();
        let _old_to_new_chunks = rt::guard(&raw mut old_to_new_chunks);
        {
            let _gc_tracer_scope6 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                thread_kind::kMain,
            ));
            OldGenerationMemoryChunkIterator::internal_ForAll_Lambda_Heap_ptr_Lambda_561_0ea50(
                (*this).heap_,
                ScavengerCollector_CollectGarbage_Lambda_1732 { old_to_new_chunks: &raw mut old_to_new_chunks },
            );
        }
        if is_using_conservative_stack_scanning {
            PinObjectsConservative((*this).heap_, main_thread_scavenger, &raw mut pinned_objects, stack_scan_mode);
        }
        if is_using_precise_pinning {
            PinObjectsPrecise((*this).heap_, main_thread_scavenger, &raw mut pinned_objects);
        }
        {
            let _gc_tracer_scope7 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                thread_kind::kMain,
            ));
            let mut estimate_concurrency = atomic_usize::new_usize(0);
            let mut job = make_unique_ScavengerJobTask_8024(
                (*this).heap_,
                &raw mut scavengers,
                &raw mut old_to_new_chunks,
                &raw mut copied_list,
                &raw mut promoted_list,
                &raw mut estimate_concurrency,
            );
            let _job = rt::guard(&raw mut job);
            let mut job_handle = Platform::PostJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserBlocking,
                __Cr_unique_ptr_JobTask_1a2db::new_ScavengerJobTask_4e0b(&raw mut job),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d88da.p() }),
            );
            let _job_handle = rt::guard(&raw mut job_handle);
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                let _gc_tracer_scope8 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::SCAVENGER_SCAVENGE_ROOTS,
                    thread_kind::kMain,
                ));
                let mut root_scavenge_visitor = rt::room!(RootScavengeVisitor);
                RootScavengeVisitor::ctor(&raw mut root_scavenge_visitor, main_thread_scavenger);
                let _root_scavenge_visitor = rt::guard(&raw mut root_scavenge_visitor);
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let mut options = EnumSet_SkipRoot { bits_: 783 };
                if is_using_precise_pinning {
                    EnumSet_SkipRoot::Add(&raw mut options, EnumSet_SkipRoot { bits_: 48 });
                }
                Heap::IterateRoots(
                    (*this).heap_,
                    &raw mut root_scavenge_visitor as *mut RootVisitor,
                    options,
                    heap_iterate_roots_mode::kMainIsolate,
                );
                GlobalHandles::IterateYoungStrongAndDependentRoots(
                    Isolate::global_handles(isolate),
                    &raw mut root_scavenge_visitor as *mut RootVisitor,
                );
                TracedHandles::IterateYoungRoots(
                    Isolate::traced_handles(isolate),
                    &raw mut root_scavenge_visitor as *mut RootVisitor,
                );
            }
            // Notify the job system that more work is available now that root scanning
            // is finished.
            let this_1 = job_handle.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            let this_2 = job_handle.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
            let estimated_concurrency =
                __atomic_base_usize_0::load(&raw const estimate_concurrency.base.base, memory_order_relaxed);
            GCTracer::SampleConcurrencyEsimate(
                Heap::tracer((*this).heap_),
                if estimated_concurrency == 0 { 1 } else { estimated_concurrency },
            );
        }
        {
            let _gc_tracer_scope9 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
                thread_kind::kMain,
            ));
            let mut visitor = GlobalHandlesWeakRootsUpdatingVisitor::new();
            GlobalHandles::ProcessWeakYoungObjects(
                Isolate::global_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(IsUnscavengedHeapObjectSlot_plain),
            );
            TracedHandles::ProcessWeakYoungObjects(
                Isolate::traced_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(IsUnscavengedHeapObjectSlot_plain),
            );
        }
        let mut surviving_new_large_objects_size: usize = 0;
        {
            let _gc_tracer_scope10 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_FINALIZE,
                thread_kind::kMain,
            ));
            let mut surviving_new_large_objects = vector_6a07::new();
            let _surviving_new_large_objects = rt::guard(&raw mut surviving_new_large_objects);
            Scavenger::Finalize(main_thread_scavenger, &raw mut surviving_new_large_objects);
            for scavenger in rt::each(
                vector_unique_ptr_Scavenger::begin(&raw mut scavengers).__i_,
                vector_unique_ptr_Scavenger::end(&raw mut scavengers).__i_,
            ) {
                Scavenger::Finalize((*scavenger).op_arrow(), &raw mut surviving_new_large_objects);
            }
            vector_unique_ptr_Scavenger::clear(&raw mut scavengers);
            ExternalPointerTable::Sweep(
                Isolate::external_pointer_table(isolate),
                Heap::young_external_pointer_space((*this).heap_),
                Isolate::counters(isolate),
            );
            surviving_new_large_objects_size =
                HandleSurvivingNewLargeObjects((*this).heap_, &raw const surviving_new_large_objects);
        }
        ScavengerEphemeronProcessor::Process((*this).heap_, &raw mut ephemeron_table_list);
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::Process((*this).heap_, &raw mut js_weak_refs_list, &raw mut weak_cells_list);
        }
        {
            let _gc_tracer_scope11 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
                thread_kind::kMain,
            ));
            RestorePinnedObjects(new_space, &raw const pinned_objects);
            QuarantinePinnedPages(new_space);
        }
        // Need to free new space LAB that was allocated during scavenge.
        MainAllocator::FreeLinearAllocationArea(HeapAllocator::new_space_allocator(Heap::allocator((*this).heap_)));
        // Since we promote all surviving large objects immediately, all remaining
        // large objects must be dead.
        {
            rt::large_temp!(t_3, __Cr_function_fn_19edd);
            NewLargeObjectSpace::FreeDeadObjects(Heap::new_lo_space((*this).heap_), {
                __Cr_function_fn_19edd::ctor_Lambda_void(
                    t_3.p(),
                    ScavengerCollector_CollectGarbage_Lambda_1873 { _empty: 0 },
                );
                t_3.live()
            });
        }
        SemiSpaceNewSpace::GarbageCollectionEpilogue(new_space);
        // Start sweeping quarantined pages.
        if !PinnedObjects::empty(&raw const pinned_objects) {
            ScavengerCollector_QuarantinedPageSweeper::StartSweeping(
                (*this).quarantined_page_sweeper_.op_arrow(),
                &raw const pinned_objects,
            );
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            GCTracer::NotifyYoungSweepingCompleted(Heap::tracer((*this).heap_));
        }
        {
            let _gc_tracer_scope12 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_FREE_REMEMBERED_SET,
                thread_kind::kMain,
            ));
            let mut empty_chunks_local = Worklist_MutablePage_ptr_64_Local::new(&raw mut empty_chunks);
            let _empty_chunks_local = rt::guard(&raw mut empty_chunks_local);
            let mut chunk = std::ptr::null_mut::<MutablePage>();
            while Worklist_MutablePage_ptr_64_Local::Pop(&raw mut empty_chunks_local, &raw mut chunk) {
                RememberedSet_0::CheckPossiblyEmptyBuckets(chunk);
                RememberedSet_1::CheckPossiblyEmptyBuckets(chunk);
            }
        }
        SweepArrayBufferExtensions((*this).heap_);
        GlobalHandles::UpdateListOfYoungNodes(Isolate::global_handles(isolate));
        TracedHandles::UpdateListOfYoungNodes(Isolate::traced_handles(isolate));
        // Update how much has survived scavenge.
        Heap::IncrementYoungSurvivorsCounter((*this).heap_, Heap::SurvivedYoungObjectSize((*this).heap_));
        Heap::UpdateHighYoungGenerationSurvivalRate(
            (*this).heap_,
            Heap::SurvivedYoungObjectSize((*this).heap_).wrapping_sub(surviving_new_large_objects_size),
        );
        {
            let _gc_tracer_scope13 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_RESIZE_NEW_SPACE,
                thread_kind::kMain,
            ));
            Heap::ResizeNewSpace((*this).heap_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_CollectGarbage_Lambda_1732 {
    pub old_to_new_chunks: *mut vector_b750,
}

impl ScavengerCollector_CollectGarbage_Lambda_1732 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut chunk: *mut MutablePage) {
        if !MutablePage::slot_set_0_0(chunk).is_null()
            || !MutablePage::typed_slot_set_0_0(chunk).is_null()
            || !MutablePage::slot_set_1_0(chunk).is_null()
        {
            vector_b750::emplace_back_ParallelWorkItem_25a0(
                (*this).old_to_new_chunks,
                &mut ParallelWorkItem::new(),
                &raw mut chunk,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_CollectGarbage_Lambda_1873 {
    pub _empty: u8,
}

impl ScavengerCollector_CollectGarbage_Lambda_1873 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Tagged_HeapObject) -> bool { true }
}

impl ScavengerCollector {
    pub unsafe fn CompleteSweepingQuarantinedPagesIfNeeded(this: *mut Self) {
        if !ScavengerCollector_QuarantinedPageSweeper::IsSweeping((*this).quarantined_page_sweeper_.op_arrow()) {
            return;
        }
        ScavengerCollector_QuarantinedPageSweeper::FinishSweeping((*this).quarantined_page_sweeper_.op_arrow());
        GCTracer::NotifyYoungSweepingCompletedAndStopCycleIfFinished(Heap::tracer((*this).heap_));
    }
}

impl Scavenger {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        is_logging: bool,
        empty_chunks: *mut Worklist_MutablePage_ptr_64,
        copied_list: *mut Worklist_ScavengedObjectListEntry_256,
        promoted_list: *mut Worklist_ScavengedObjectListEntry_256,
        ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128,
        js_weak_refs_list: *mut Worklist_Tagged_JSWeakRef_64,
        weak_cells_list: *mut Worklist_Tagged_WeakCell_64,
        should_handle_weak_objects_weakly: bool,
        promote_all_young_objects: bool,
    ) {
        (*this).heap_ = heap;
        (*this).local_empty_chunks_ = Worklist_MutablePage_ptr_64_Local::new(empty_chunks);
        (*this).local_copied_list_ = Worklist_ScavengedObjectListEntry_256_Local::new(copied_list);
        (*this).local_promoted_list_ = Worklist_ScavengedObjectListEntry_256_Local::new(promoted_list);
        (*this).local_ephemeron_table_list_ = Worklist_Tagged_EphemeronHashTable_128_Local::new(ephemeron_table_list);
        (*this).local_js_weak_refs_list_ = Worklist_Tagged_JSWeakRef_64_Local::new(js_weak_refs_list);
        (*this).local_weak_cells_list_ = Worklist_Tagged_WeakCell_64_Local::new(weak_cells_list);
        (*this).local_ephemeron_remembered_set_ = unordered_map_5a3f::new();
        (*this).local_surviving_new_large_objects_ = unordered_map_9342::new();
        (*this).copied_size_ = 0;
        (*this).promoted_size_ = 0;
        EvacuationAllocator::ctor(
            &raw mut (*this).allocator_,
            heap,
            compaction_space_kind::kCompactionSpaceForScavenge,
        );
        (*this).rng_ = optional_RandomNumberGenerator::new();
        (*this).is_logging_ = is_logging;
        (*this).shared_string_table_ =
            FlagValues::shared_string_table.to_bool() && Isolate::has_shared_space(Heap::isolate(heap));
        (*this).mark_shared_heap_ = Isolate::is_shared_space_isolate(Heap::isolate(heap));
        (*this).shortcut_strings_ = Heap::CanShortcutStringsDuringGC(heap, garbage_collector::SCAVENGER);
        (*this).should_handle_weak_objects_weakly_ = should_handle_weak_objects_weakly;
        (*this).promote_all_young_objects_ = promote_all_young_objects;
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            optional_RandomNumberGenerator::emplace_isize_0(
                &raw mut (*this).rng_,
                &mut RandomNumberGenerator::NextInt64(Isolate::fuzzer_rng(Heap::isolate((*this).heap_))),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn ShouldEagerlyProcessPromotedList(this: *const Self) -> bool {
        // Threshold when to prioritize processing of the promoted list. Right
        // now we only look into the regular object list.
        Worklist_ScavengedObjectListEntry_256_Local::PushSegmentSize(&raw const (*this).local_promoted_list_)
            >= Scavenger_ShouldEagerlyProcessPromotedList_kProcessPromotedListThreshold as usize
    }
}

// Threshold when to prioritize processing of the promoted list. Right
// now we only look into the regular object list.
pub const Scavenger_ShouldEagerlyProcessPromotedList_kProcessPromotedListThreshold: i32 =
    Worklist_ScavengedObjectListEntry_256::kMinSegmentSize / 2;

impl Scavenger {
    #[inline]
    pub unsafe fn SynchronizePageAccess(this: *const Self, object: Tagged_MaybeObject) {}

    #[inline(always)]
    pub unsafe fn internal_TryMigrateObject_CompressedHeapObjectSlot_Lambda_Tagged_Map_CompressedHeapObjectSlot_Tagged_Heap_6a07d(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: Scavenger_SemiSpaceCopyObject_CompressedHeapObjectSlot_Lambda,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            Self::SynchronizePageAccess(this, Tagged_MaybeObject::new_HeapObjectReference(slot.op_deref()));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (*SafeHeapObjectSize::base_value_34c69(&raw mut object_size)).wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, target);
        Scavenger_SemiSpaceCopyObject_CompressedHeapObjectSlot_Lambda::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn internal_TryMigrateObject_CompressedHeapObjectSlot_Lambda_Tagged_Map_CompressedHeapObjectSlot_Tagged_Heap_3e1b0(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: Scavenger_PromoteObject_CompressedHeapObjectSlot_0_Lambda,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            Self::SynchronizePageAccess(this, Tagged_MaybeObject::new_HeapObjectReference(slot.op_deref()));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (*SafeHeapObjectSize::base_value_34c69(&raw mut object_size)).wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, target);
        Scavenger_PromoteObject_CompressedHeapObjectSlot_0_Lambda::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn internal_TryMigrateObject_CompressedHeapObjectSlot_Lambda_Tagged_Map_CompressedHeapObjectSlot_Tagged_Heap_a88d0(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: Scavenger_PromoteObject_CompressedHeapObjectSlot_1_Lambda,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            Self::SynchronizePageAccess(this, Tagged_MaybeObject::new_HeapObjectReference(slot.op_deref()));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (*SafeHeapObjectSize::base_value_34c69(&raw mut object_size)).wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, target);
        Scavenger_PromoteObject_CompressedHeapObjectSlot_1_Lambda::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn internal_TryMigrateObject_FullHeapObjectSlot_Lambda_Tagged_Map_FullHeapObjectSlot_Tagged_HeapObject_8e246(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: Scavenger_SemiSpaceCopyObject_FullHeapObjectSlot_Lambda,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (*SafeHeapObjectSize::base_value_34c69(&raw mut object_size)).wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, target);
        Scavenger_SemiSpaceCopyObject_FullHeapObjectSlot_Lambda::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn internal_TryMigrateObject_FullHeapObjectSlot_Lambda_Tagged_Map_FullHeapObjectSlot_Tagged_HeapObject_bf2fe(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: Scavenger_PromoteObject_FullHeapObjectSlot_1_Lambda,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (*SafeHeapObjectSize::base_value_34c69(&raw mut object_size)).wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, target);
        Scavenger_PromoteObject_FullHeapObjectSlot_1_Lambda::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn internal_TryMigrateObject_FullHeapObjectSlot_Lambda_Tagged_Map_FullHeapObjectSlot_Tagged_HeapObject_38bf5(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        space: AllocationSpace,
        on_success: Scavenger_PromoteObject_FullHeapObjectSlot_0_Lambda,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (*SafeHeapObjectSize::base_value_34c69(&raw mut object_size)).wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, target);
        Scavenger_PromoteObject_FullHeapObjectSlot_0_Lambda::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn SemiSpaceCopyObject_CompressedHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        Self::internal_TryMigrateObject_CompressedHeapObjectSlot_Lambda_Tagged_Map_CompressedHeapObjectSlot_Tagged_Heap_6a07d(this, map, slot, object, object_size, NEW_SPACE, Scavenger_SemiSpaceCopyObject_CompressedHeapObjectSlot_Lambda { this_: this, map, object_fields, object_size })
    }

    #[inline(always)]
    pub unsafe fn SemiSpaceCopyObject_FullHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        Self::internal_TryMigrateObject_FullHeapObjectSlot_Lambda_Tagged_Map_FullHeapObjectSlot_Tagged_HeapObject_8e246(
            this,
            map,
            slot,
            object,
            object_size,
            NEW_SPACE,
            Scavenger_SemiSpaceCopyObject_FullHeapObjectSlot_Lambda { this_: this, map, object_fields, object_size },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_SemiSpaceCopyObject_FullHeapObjectSlot_Lambda {
    pub this_: *mut Scavenger,
    pub map: Tagged_Map,
    pub object_fields: ObjectFields,
    pub object_size: SafeHeapObjectSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_SemiSpaceCopyObject_CompressedHeapObjectSlot_Lambda {
    pub this_: *mut Scavenger,
    pub map: Tagged_Map,
    pub object_fields: ObjectFields,
    pub object_size: SafeHeapObjectSize,
}

impl Scavenger_SemiSpaceCopyObject_CompressedHeapObjectSlot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).copied_size_ = (*(*this).this_)
            .copied_size_
            .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_ScavengedObjectListEntry_256_Local::Push(
                &raw mut (*(*this).this_).local_copied_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger_SemiSpaceCopyObject_FullHeapObjectSlot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).copied_size_ = (*(*this).this_)
            .copied_size_
            .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_ScavengedObjectListEntry_256_Local::Push(
                &raw mut (*(*this).this_).local_copied_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn PromoteObject_CompressedHeapObjectSlot_0(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        let target_space: AllocationSpace =
            if 0 == Self::kPromoteIntoLocalHeap as i32 { OLD_SPACE } else { SHARED_SPACE };
        Self::internal_TryMigrateObject_CompressedHeapObjectSlot_Lambda_Tagged_Map_CompressedHeapObjectSlot_Tagged_Heap_3e1b0(this, map, slot, object, object_size, target_space, Scavenger_PromoteObject_CompressedHeapObjectSlot_0_Lambda { this_: this, map, object_fields, object_size })
    }

    #[inline(always)]
    pub unsafe fn PromoteObject_CompressedHeapObjectSlot_1(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        let target_space: AllocationSpace =
            if 1 == Self::kPromoteIntoLocalHeap as i32 { OLD_SPACE } else { SHARED_SPACE };
        Self::internal_TryMigrateObject_CompressedHeapObjectSlot_Lambda_Tagged_Map_CompressedHeapObjectSlot_Tagged_Heap_a88d0(this, map, slot, object, object_size, target_space, Scavenger_PromoteObject_CompressedHeapObjectSlot_1_Lambda { this_: this, map, object_fields, object_size })
    }

    #[inline(always)]
    pub unsafe fn PromoteObject_FullHeapObjectSlot_0(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        let target_space: AllocationSpace =
            if 0 == Self::kPromoteIntoLocalHeap as i32 { OLD_SPACE } else { SHARED_SPACE };
        Self::internal_TryMigrateObject_FullHeapObjectSlot_Lambda_Tagged_Map_FullHeapObjectSlot_Tagged_HeapObject_38bf5(
            this,
            map,
            slot,
            object,
            object_size,
            target_space,
            Scavenger_PromoteObject_FullHeapObjectSlot_0_Lambda { this_: this, map, object_fields, object_size },
        )
    }

    #[inline(always)]
    pub unsafe fn PromoteObject_FullHeapObjectSlot_1(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        let target_space: AllocationSpace =
            if 1 == Self::kPromoteIntoLocalHeap as i32 { OLD_SPACE } else { SHARED_SPACE };
        Self::internal_TryMigrateObject_FullHeapObjectSlot_Lambda_Tagged_Map_FullHeapObjectSlot_Tagged_HeapObject_bf2fe(
            this,
            map,
            slot,
            object,
            object_size,
            target_space,
            Scavenger_PromoteObject_FullHeapObjectSlot_1_Lambda { this_: this, map, object_fields, object_size },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_PromoteObject_CompressedHeapObjectSlot_0_Lambda {
    pub this_: *mut Scavenger,
    pub map: Tagged_Map,
    pub object_fields: ObjectFields,
    pub object_size: SafeHeapObjectSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_PromoteObject_CompressedHeapObjectSlot_1_Lambda {
    pub this_: *mut Scavenger,
    pub map: Tagged_Map,
    pub object_fields: ObjectFields,
    pub object_size: SafeHeapObjectSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_PromoteObject_FullHeapObjectSlot_1_Lambda {
    pub this_: *mut Scavenger,
    pub map: Tagged_Map,
    pub object_fields: ObjectFields,
    pub object_size: SafeHeapObjectSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_PromoteObject_FullHeapObjectSlot_0_Lambda {
    pub this_: *mut Scavenger,
    pub map: Tagged_Map,
    pub object_fields: ObjectFields,
    pub object_size: SafeHeapObjectSize,
}

impl Scavenger_PromoteObject_CompressedHeapObjectSlot_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).promoted_size_ = (*(*this).this_)
            .promoted_size_
            .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_ScavengedObjectListEntry_256_Local::Push(
                &raw mut (*(*this).this_).local_promoted_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger_PromoteObject_CompressedHeapObjectSlot_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).promoted_size_ = (*(*this).this_)
            .promoted_size_
            .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_ScavengedObjectListEntry_256_Local::Push(
                &raw mut (*(*this).this_).local_promoted_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger_PromoteObject_FullHeapObjectSlot_1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).promoted_size_ = (*(*this).this_)
            .promoted_size_
            .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_ScavengedObjectListEntry_256_Local::Push(
                &raw mut (*(*this).this_).local_promoted_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger_PromoteObject_FullHeapObjectSlot_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).promoted_size_ = (*(*this).this_)
            .promoted_size_
            .wrapping_add(*SafeHeapObjectSize::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_ScavengedObjectListEntry_256_Local::Push(
                &raw mut (*(*this).this_).local_promoted_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn HandleLargeObject(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_HeapObject,
        mut object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> bool {
        // Quick check first: A large object is the first (and only) object on a data
        // page (code pages have a different offset but are never young). This check
        // avoids the page flag access.
        if MemoryChunk::AddressToOffset(object.address()) as usize != MemoryChunkLayout::ObjectStartOffsetInDataPage() {
            return false;
        }
        // Most objects are already filtered out. Use page flags to filter out regular
        // objects at the beginning of a page.
        if !MemoryChunk::InNewLargeObjectSpace(MemoryChunk::FromHeapObject_HeapObject(object)) {
            return false;
        }
        if HeapObject::relaxed_compare_and_swap_map_word_forwarded(object.op_arrow(), MapWord::FromMap(map), object) {
            unordered_map_9342::insert(
                &raw mut (*this).local_surviving_new_large_objects_,
                &mut pair_b12d::new_b4e1(object, map),
            );
            (*this).promoted_size_ = (*this)
                .promoted_size_
                .wrapping_add(*SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as usize);
            if object_fields == object_fields::kMaybePointers {
                Worklist_ScavengedObjectListEntry_256_Local::Push(
                    &raw mut (*this).local_promoted_list_,
                    Scavenger_ScavengedObjectListEntry { heap_object: object, map, size: object_size },
                );
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn ShouldBePromoted(this: *mut Self, object_address: usize) -> bool {
        if (*this).promote_all_young_objects_ {
            return true;
        }
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            return (*v8_flags.p()).scavenger_chaos_mode_threshold.to_u32()
                > RandomNumberGenerator::NextInt_i32(
                    optional_RandomNumberGenerator::op_arrow(&raw mut (*this).rng_),
                    100,
                ) as u32;
        }
        SemiSpaceNewSpace::ShouldBePromoted(Heap::semi_space_new_space((*this).heap_), object_address)
    }
}

pub unsafe fn RememberedSetEntryNeeded_CompressedHeapObjectSlot(
    heap: *mut Heap,
    slot: CompressedHeapObjectSlot,
) -> SlotCallbackResult {
    let mut heap_object = Tagged_HeapObject::new();
    let is_heap_object: bool = slot.op_deref().base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object);
    let should_keep_slot: bool = Heap::InToPage(heap_object)
        || (Heap::InFromPage_Tagged_HeapObject(heap_object)
            && !BasePage::will_be_promoted(BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(heap), heap_object)));
    if should_keep_slot { KEEP_SLOT } else { REMOVE_SLOT }
}

pub unsafe fn RememberedSetEntryNeeded_FullHeapObjectSlot(
    heap: *mut Heap,
    slot: FullHeapObjectSlot,
) -> SlotCallbackResult {
    let mut heap_object = Tagged_HeapObject::new();
    let is_heap_object: bool = slot.op_deref().base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object);
    let should_keep_slot: bool = Heap::InToPage(heap_object)
        || (Heap::InFromPage_Tagged_HeapObject(heap_object)
            && !BasePage::will_be_promoted(BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(heap), heap_object)));
    if should_keep_slot { KEEP_SLOT } else { REMOVE_SLOT }
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn EvacuateObjectDefault_CompressedHeapObjectSlot_0(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if Self::HandleLargeObject(this, map, object, object_size, object_fields) {
            return REMOVE_SLOT;
        }
        if !Self::ShouldBePromoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::SemiSpaceCopyObject_CompressedHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
                return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::PromoteObject_CompressedHeapObjectSlot_0(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::SemiSpaceCopyObject_CompressedHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
        }
        Heap::FatalProcessOutOfMemory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline(always)]
    pub unsafe fn EvacuateObjectDefault_CompressedHeapObjectSlot_1(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if Self::HandleLargeObject(this, map, object, object_size, object_fields) {
            return REMOVE_SLOT;
        }
        if !Self::ShouldBePromoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::SemiSpaceCopyObject_CompressedHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
                return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::PromoteObject_CompressedHeapObjectSlot_1(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::SemiSpaceCopyObject_CompressedHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
        }
        Heap::FatalProcessOutOfMemory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline(always)]
    pub unsafe fn EvacuateObjectDefault_FullHeapObjectSlot_0(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if Self::HandleLargeObject(this, map, object, object_size, object_fields) {
            return REMOVE_SLOT;
        }
        if !Self::ShouldBePromoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::SemiSpaceCopyObject_FullHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
                return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::PromoteObject_FullHeapObjectSlot_0(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::SemiSpaceCopyObject_FullHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
        }
        Heap::FatalProcessOutOfMemory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline(always)]
    pub unsafe fn EvacuateObjectDefault_FullHeapObjectSlot_1(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if Self::HandleLargeObject(this, map, object, object_size, object_fields) {
            return REMOVE_SLOT;
        }
        if !Self::ShouldBePromoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::SemiSpaceCopyObject_FullHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
                return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::PromoteObject_FullHeapObjectSlot_1(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::SemiSpaceCopyObject_FullHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
        }
        Heap::FatalProcessOutOfMemory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline]
    pub unsafe fn EvacuateThinString_CompressedHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_ThinString,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_ {
            let actual = Tagged_String_::new_InternalizedString(ThinString::actual(object.op_arrow()));
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, actual.base);
            HeapObject::set_map_word_forwarded(
                &raw mut (*object.op_arrow()).base.base.base.base,
                actual.base,
                kRelaxedStore,
            );
            return REMOVE_SLOT;
        }
        Self::EvacuateObjectDefault_CompressedHeapObjectSlot_0(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields::kMaybePointers,
        )
    }

    #[inline]
    pub unsafe fn EvacuateThinString_FullHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_ThinString,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_ {
            let actual = Tagged_String_::new_InternalizedString(ThinString::actual(object.op_arrow()));
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, actual.base);
            HeapObject::set_map_word_forwarded(
                &raw mut (*object.op_arrow()).base.base.base.base,
                actual.base,
                kRelaxedStore,
            );
            return REMOVE_SLOT;
        }
        Self::EvacuateObjectDefault_FullHeapObjectSlot_0(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields::kMaybePointers,
        )
    }

    #[inline]
    pub unsafe fn EvacuateShortcutCandidate_CompressedHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_ConsString,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_
            && ConsString::unchecked_second(object.op_arrow())
                .base
                .op_eq_1_usize(ReadOnlyRoots::new(Self::heap(this)).empty_string().base.base.base)
        {
            let first = Cast_HeapObject_Object_Tagged(
                ConsString::unchecked_first(object.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, first);
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(first) {
                HeapObject::set_map_word_forwarded(
                    &raw mut (*object.op_arrow()).base.base.base.base,
                    first,
                    kRelaxedStore,
                );
                return REMOVE_SLOT;
            }
            // Use ScavengeObject to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::ScavengeObject_CompressedHeapObjectSlot_1(this, slot, first);
            HeapObject::set_map_word_forwarded(
                &raw mut (*object.op_arrow()).base.base.base.base,
                slot.ToHeapObject(),
                kRelaxedStore,
            );
            return result;
        }
        Self::EvacuateObjectDefault_CompressedHeapObjectSlot_0(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields::kMaybePointers,
        )
    }

    #[inline]
    pub unsafe fn EvacuateShortcutCandidate_FullHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_ConsString,
        object_size: SafeHeapObjectSize,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_
            && ConsString::unchecked_second(object.op_arrow())
                .base
                .op_eq_1_usize(ReadOnlyRoots::new(Self::heap(this)).empty_string().base.base.base)
        {
            let first = Cast_HeapObject_Object_Tagged(
                ConsString::unchecked_first(object.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, first);
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(first) {
                HeapObject::set_map_word_forwarded(
                    &raw mut (*object.op_arrow()).base.base.base.base,
                    first,
                    kRelaxedStore,
                );
                return REMOVE_SLOT;
            }
            // Use ScavengeObject to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::ScavengeObject_FullHeapObjectSlot_1(this, slot, first);
            HeapObject::set_map_word_forwarded(
                &raw mut (*object.op_arrow()).base.base.base.base,
                slot.ToHeapObject(),
                kRelaxedStore,
            );
            return result;
        }
        Self::EvacuateObjectDefault_FullHeapObjectSlot_0(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields::kMaybePointers,
        )
    }

    #[inline]
    pub unsafe fn EvacuateInPlaceInternalizableString_CompressedHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: CompressedHeapObjectSlot,
        object: Tagged_String_,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if (*this).shared_string_table_ {
            return Self::EvacuateObjectDefault_CompressedHeapObjectSlot_1(
                this,
                map,
                slot,
                object.base,
                object_size,
                object_fields,
            );
        }
        Self::EvacuateObjectDefault_CompressedHeapObjectSlot_0(this, map, slot, object.base, object_size, object_fields)
    }

    #[inline]
    pub unsafe fn EvacuateInPlaceInternalizableString_FullHeapObjectSlot(
        this: *mut Self,
        map: Tagged_Map,
        slot: FullHeapObjectSlot,
        object: Tagged_String_,
        object_size: SafeHeapObjectSize,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if (*this).shared_string_table_ {
            return Self::EvacuateObjectDefault_FullHeapObjectSlot_1(
                this,
                map,
                slot,
                object.base,
                object_size,
                object_fields,
            );
        }
        Self::EvacuateObjectDefault_FullHeapObjectSlot_0(this, map, slot, object.base, object_size, object_fields)
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_CompressedHeapObjectSlot_1(
        this: *mut Self,
        slot: CompressedHeapObjectSlot,
        map: Tagged_Map,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => Self::EvacuateThinString_CompressedHeapObjectSlot(
                this,
                map,
                slot,
                UncheckedCast_ThinString_HeapObject(source),
                size,
            ),
            kVisitShortcutCandidate => Self::EvacuateObjectDefault_CompressedHeapObjectSlot_0(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    UncheckedCast_String__HeapObject(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault_CompressedHeapObjectSlot_0(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_CompressedHeapObjectSlot_0(
        this: *mut Self,
        slot: CompressedHeapObjectSlot,
        map: Tagged_Map,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => Self::EvacuateThinString_CompressedHeapObjectSlot(
                this,
                map,
                slot,
                UncheckedCast_ThinString_HeapObject(source),
                size,
            ),
            kVisitShortcutCandidate => {
                // At the moment we don't allow weak pointers to cons strings.
                Self::EvacuateShortcutCandidate_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    UncheckedCast_ConsString_HeapObject(source),
                    size,
                )
            }
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    UncheckedCast_String__HeapObject(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault_CompressedHeapObjectSlot_0(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_FullHeapObjectSlot_1(
        this: *mut Self,
        slot: FullHeapObjectSlot,
        map: Tagged_Map,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => Self::EvacuateThinString_FullHeapObjectSlot(
                this,
                map,
                slot,
                UncheckedCast_ThinString_HeapObject(source),
                size,
            ),
            kVisitShortcutCandidate => Self::EvacuateObjectDefault_FullHeapObjectSlot_0(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    UncheckedCast_String__HeapObject(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault_FullHeapObjectSlot_0(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_FullHeapObjectSlot_0(
        this: *mut Self,
        slot: FullHeapObjectSlot,
        map: Tagged_Map,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => Self::EvacuateThinString_FullHeapObjectSlot(
                this,
                map,
                slot,
                UncheckedCast_ThinString_HeapObject(source),
                size,
            ),
            kVisitShortcutCandidate => {
                // At the moment we don't allow weak pointers to cons strings.
                Self::EvacuateShortcutCandidate_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    UncheckedCast_ConsString_HeapObject(source),
                    size,
                )
            }
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    UncheckedCast_String__HeapObject(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault_FullHeapObjectSlot_0(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
        }
    }

    #[inline]
    pub unsafe fn ScavengeObject_CompressedHeapObjectSlot_1(
        this: *mut Self,
        p: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest: Tagged_HeapObject = first_word.ToForwardingAddress(object);
            if dest.base.op_eq_1_usize(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map: Tagged_Map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_CompressedHeapObjectSlot_1(this, p, map, object)
    }

    #[inline]
    pub unsafe fn ScavengeObject_CompressedHeapObjectSlot_0(
        this: *mut Self,
        p: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest: Tagged_HeapObject = first_word.ToForwardingAddress(object);
            if dest.base.op_eq_1_usize(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map: Tagged_Map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_CompressedHeapObjectSlot_0(this, p, map, object)
    }

    #[inline]
    pub unsafe fn ScavengeObject_FullHeapObjectSlot_1(
        this: *mut Self,
        p: FullHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest: Tagged_HeapObject = first_word.ToForwardingAddress(object);
            if dest.base.op_eq_1_usize(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map: Tagged_Map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_FullHeapObjectSlot_1(this, p, map, object)
    }

    #[inline]
    pub unsafe fn ScavengeObject_FullHeapObjectSlot_0(
        this: *mut Self,
        p: FullHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest: Tagged_HeapObject = first_word.ToForwardingAddress(object);
            if dest.base.op_eq_1_usize(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map: Tagged_Map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_FullHeapObjectSlot_0(this, p, map, object)
    }

    #[inline]
    pub unsafe fn CheckAndScavengeObject_CompressedMaybeObjectSlot(
        this: *mut Self,
        heap: *mut Heap,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object: Tagged_MaybeObject = slot.op_deref();
        if Heap::InFromPage_Tagged_MaybeObject(object) {
            let heap_object: Tagged_HeapObject = object.base.GetHeapObject();
            let result = Self::ScavengeObject_CompressedHeapObjectSlot_0(
                this,
                CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                heap_object,
            );
            return result;
        } else if Heap::InToPage_Tagged_MaybeObject(object) {
            // Already updated slot. This can happen e.g. when a slot is found in both
            // the OLD_TO_NEW and OLD_TO_NEW_BACKGROUND remembered sets.
            return KEEP_SLOT;
        }
        // Slots can point to old space if the slot has been updated since it was
        // recorded. We remove the redundant slot now.
        REMOVE_SLOT
    }

    #[inline]
    pub unsafe fn CheckAndScavengeObject_FullMaybeObjectSlot(
        this: *mut Self,
        heap: *mut Heap,
        slot: FullMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object: Tagged_MaybeObject = slot.op_deref();
        if Heap::InFromPage_Tagged_MaybeObject(object) {
            let heap_object: Tagged_HeapObject = object.base.GetHeapObject();
            let result = Self::ScavengeObject_FullHeapObjectSlot_0(
                this,
                FullHeapObjectSlot::new_FullMaybeObjectSlot(slot.base),
                heap_object,
            );
            return result;
        } else if Heap::InToPage_Tagged_MaybeObject(object) {
            // Already updated slot. This can happen e.g. when a slot is found in both
            // the OLD_TO_NEW and OLD_TO_NEW_BACKGROUND remembered sets.
            return KEEP_SLOT;
        }
        // Slots can point to old space if the slot has been updated since it was
        // recorded. We remove the redundant slot now.
        REMOVE_SLOT
    }

    #[inline(always)]
    pub unsafe fn ShouldRecordWeakObject_0(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
            return false;
        }
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        if !map_word.IsForwardingAddress() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object: Tagged_HeapObject = map_word.ToForwardingAddress(object);
        slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(new_object) {
            // `host` is younger than `object`, but in rare cases `host`
            // could be promoted to old gen while `object` remains in young gen.
            // For such cases it is needed to update the old-to-new remembered set.
            AddToRememberedSet_0((*this).heap_, host, slot.base.address());
        }
        false
    }

    #[inline(always)]
    pub unsafe fn ShouldRecordWeakObject_1(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
            return false;
        }
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        if !map_word.IsForwardingAddress() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object: Tagged_HeapObject = map_word.ToForwardingAddress(object);
        slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
        false
    }

    pub unsafe fn RecordJSWeakRefIfNeeded_0(this: *mut Self, js_weak_ref: Tagged_JSWeakRef) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        if Self::ShouldRecordWeakObject_0(
            this,
            js_weak_ref.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*js_weak_ref.op_arrow()).target_ as *const TaggedImpl_0_u32,
            ),
        ) {
            Worklist_Tagged_JSWeakRef_64_Local::Push(&raw mut (*this).local_js_weak_refs_list_, js_weak_ref);
        }
    }

    pub unsafe fn RecordJSWeakRefIfNeeded_1(this: *mut Self, js_weak_ref: Tagged_JSWeakRef) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        if Self::ShouldRecordWeakObject_1(
            this,
            js_weak_ref.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*js_weak_ref.op_arrow()).target_ as *const TaggedImpl_0_u32,
            ),
        ) {
            Worklist_Tagged_JSWeakRef_64_Local::Push(&raw mut (*this).local_js_weak_refs_list_, js_weak_ref);
        }
    }

    pub unsafe fn RecordWeakCellIfNeeded_0(this: *mut Self, weak_cell: Tagged_WeakCell) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        let should_record_for_target = Self::ShouldRecordWeakObject_0(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl_0_u32,
            ),
        );
        let should_record_for_unregister_token_ = Self::ShouldRecordWeakObject_0(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl_0_u32,
            ),
        );
        if should_record_for_target || should_record_for_unregister_token_ {
            Worklist_Tagged_WeakCell_64_Local::Push(&raw mut (*this).local_weak_cells_list_, weak_cell);
        }
    }

    pub unsafe fn RecordWeakCellIfNeeded_1(this: *mut Self, weak_cell: Tagged_WeakCell) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        let should_record_for_target = Self::ShouldRecordWeakObject_1(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl_0_u32,
            ),
        );
        let should_record_for_unregister_token_ = Self::ShouldRecordWeakObject_1(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl_0_u32,
            ),
        );
        if should_record_for_target || should_record_for_unregister_token_ {
            Worklist_Tagged_WeakCell_64_Local::Push(&raw mut (*this).local_weak_cells_list_, weak_cell);
        }
    }

    pub unsafe fn RememberPromotedEphemeron(this: *mut Self, mut table: Tagged_EphemeronHashTable, index: i32) {
        let indices = unordered_map_5a3f::emplace_4364(
            &raw mut (*this).local_ephemeron_remembered_set_,
            &raw mut table,
            &mut rt::scoped(flat_hash_set_i32_Hash_i32_e113::new()).0,
        );
        raw_hash_set_FlatHashSetPolicy_i32::insert(&raw mut (*indices.first.op_arrow()).second.base, index);
    }

    pub unsafe fn ScavengePage(this: *mut Self, page: *mut MutablePage) {
        let record_old_to_shared_slots = Isolate::has_shared_space(Heap::isolate((*this).heap_));
        let chunk = BasePage::Chunk(page as *mut BasePage);
        if !MutablePage::slot_set_0_0(page).is_null() {
            RememberedSet_0::IterateAndTrackEmptyBuckets_Lambda(
                page,
                Scavenger_ScavengePage_Lambda_2481 { this_: this, chunk, page, record_old_to_shared_slots },
                &raw mut (*this).local_empty_chunks_,
            );
        }
        if BasePage::is_executable(page as *const BasePage) {
            let mut slot_updates = vector_4946::new();
            let _slot_updates = rt::guard(&raw mut slot_updates);
            // The code running write access to executable memory poses CFI attack
            // surface and needs to be kept to a minimum. So we do the iteration in
            // two rounds. First we iterate the slots and scavenge objects and in the
            // second round with write access, we only perform the pointer updates.
            let typed_slot_count = RememberedSet_0::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_47fae(
                page,
                Scavenger_ScavengePage_Lambda_2502 {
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
                MutablePage::ReleaseTypedSlotSet(page, OLD_TO_NEW);
            }
            let mut jit_page = rt::room!(WritableJitPage);
            ThreadIsolation::LookupWritableJitPage(
                &raw mut jit_page,
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage),
            );
            let _jit_page = rt::guard(&raw mut jit_page);
            for slot_update in
                rt::each(vector_4946::begin(&raw mut slot_updates).__i_, vector_4946::end(&raw mut slot_updates).__i_)
            {
                let new_target = *get_0_17f7(slot_update);
                let slot_type = *get_1_e628(slot_update);
                let slot_address = *get_2_58fe(slot_update);
                let mut jit_allocation = rt::room!(WritableJitAllocation);
                WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, &raw mut jit_page, slot_address);
                let _jit_allocation = rt::guard(&raw mut jit_allocation);
                UpdateTypedSlotHelper::internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_3f2ec(&raw mut jit_allocation, (*this).heap_, slot_type, slot_address, Scavenger_ScavengePage_Lambda_2538 { new_target });
            }
        }
        if !MutablePage::slot_set_1_0(page).is_null() {
            RememberedSet_1::IterateAndTrackEmptyBuckets_Lambda(
                page,
                Scavenger_ScavengePage_Lambda_2550 { this_: this, chunk, page, record_old_to_shared_slots },
                &raw mut (*this).local_empty_chunks_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2481 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl Scavenger_ScavengePage_Lambda_2481 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let result =
            Scavenger::CheckAndScavengeObject_CompressedMaybeObjectSlot((*this).this_, (*(*this).this_).heap_, slot);
        if result as i32 == REMOVE_SLOT as i32 && (*this).record_old_to_shared_slots {
            Scavenger::CheckOldToNewSlotForSharedUntyped_CompressedMaybeObjectSlot(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot,
            );
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2502 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
    pub slot_updates: *mut vector_4946,
}

impl Scavenger_ScavengePage_Lambda_2502 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut slot_type: SlotType, mut slot_address: usize) -> SlotCallbackResult {
        let old_target = UpdateTypedSlotHelper::GetTargetObject((*(*this).this_).heap_, slot_type, slot_address);
        let mut new_target = old_target;
        let slot = FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl_1_usize);
        let result =
            Scavenger::CheckAndScavengeObject_FullMaybeObjectSlot((*this).this_, Scavenger::heap((*this).this_), slot);
        if result as i32 == REMOVE_SLOT as i32 && (*this).record_old_to_shared_slots {
            Scavenger::CheckOldToNewSlotForSharedTyped(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot_type,
                slot_address,
                slot.op_deref(),
            );
        }
        if new_target.base.op_ne_1_usize(old_target.base) {
            vector_4946::emplace_back_83fd(
                (*this).slot_updates,
                &raw mut new_target,
                &raw mut slot_type,
                &raw mut slot_address,
            );
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2538 {
    pub new_target: Tagged_HeapObject,
}

impl Scavenger_ScavengePage_Lambda_2538 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        slot.store(Tagged_MaybeObject::new_HeapObject((*this).new_target));
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2550 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl Scavenger_ScavengePage_Lambda_2550 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let result =
            Scavenger::CheckAndScavengeObject_CompressedMaybeObjectSlot((*this).this_, (*(*this).this_).heap_, slot);
        if result as i32 == REMOVE_SLOT as i32 && (*this).record_old_to_shared_slots {
            Scavenger::CheckOldToNewSlotForSharedUntyped_CompressedMaybeObjectSlot(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot,
            );
        }
        result
    }
}

impl Scavenger {
    pub unsafe fn Process(this: *mut Self, delegate: *mut JobDelegate) {
        let mut copied_object_visitor = ScavengerCopiedObjectVisitor::new(this);
        let mut promoted_object_visitor = ScavengerPromotedObjectVisitor::new(this);
        let mut done = false;
        let mut objects: usize = 0;
        loop {
            done = true;
            let mut entry = Scavenger_ScavengedObjectListEntry::new();
            while !Self::ShouldEagerlyProcessPromotedList(this)
                && Worklist_ScavengedObjectListEntry_256_Local::Pop(&raw mut (*this).local_copied_list_, &raw mut entry)
            {
                HeapVisitor_ScavengerCopiedObjectVisitor::Visit_SafeHeapObjectSize(
                    &raw mut copied_object_visitor.base.base.base.base,
                    entry.map,
                    entry.heap_object,
                    entry.size,
                );
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::kInterruptThreshold as usize
                    == 0
                {
                    if !Worklist_ScavengedObjectListEntry_256_Local::IsGlobalEmpty(
                        &raw const (*this).local_copied_list_,
                    ) {
                        ((**(delegate as *const *const JobDelegate_vtable)).NotifyConcurrencyIncrease)(delegate);
                    }
                }
            }
            while Worklist_ScavengedObjectListEntry_256_Local::Pop(
                &raw mut (*this).local_promoted_list_,
                &raw mut entry,
            ) {
                HeapVisitor_ScavengerPromotedObjectVisitor::Visit_SafeHeapObjectSize(
                    &raw mut promoted_object_visitor.base.base.base.base,
                    entry.map,
                    entry.heap_object,
                    entry.size,
                );
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::kInterruptThreshold as usize
                    == 0
                {
                    if !Worklist_ScavengedObjectListEntry_256_Local::IsGlobalEmpty(
                        &raw const (*this).local_promoted_list_,
                    ) {
                        ((**(delegate as *const *const JobDelegate_vtable)).NotifyConcurrencyIncrease)(delegate);
                    }
                }
            }
            if done {
                break;
            }
        }
    }

    pub unsafe fn Finalize(this: *mut Self, surviving_new_large_objects: *mut vector_6a07) {
        let mut begin_1 = unordered_map_5a3f::begin(&raw mut (*this).local_ephemeron_remembered_set_);
        let end_1 = unordered_map_5a3f::end(&raw mut (*this).local_ephemeron_remembered_set_);
        while !op_eq___hash_map_iterator_3c02_ref(begin_1, end_1) {
            let it: *const pair_0cf4 = begin_1.op_deref();
            {
                rt::temp!(t_1, flat_hash_set_i32_Hash_i32_e113);
                EphemeronRememberedSet::RecordEphemeronKeyWrites(
                    Heap::ephemeron_remembered_set(Self::heap(this)),
                    (*it).first,
                    {
                        flat_hash_set_i32_Hash_i32_e113::ctor(t_1.p(), &raw const (*it).second);
                        t_1.live()
                    },
                );
            }
            __hash_map_iterator_3c02::op_inc(&raw mut begin_1);
        }
        Heap::IncrementNewSpaceSurvivingObjectSize(Self::heap(this), (*this).copied_size_);
        Heap::IncrementPromotedObjectsSize(Self::heap(this), (*this).promoted_size_);
        vector_6a07::emplace_back_3c8d(
            surviving_new_large_objects,
            &raw mut (*this).local_surviving_new_large_objects_,
        );
        EvacuationAllocator::Finalize(&raw mut (*this).allocator_);
        Worklist_MutablePage_ptr_64_Local::Publish(&raw mut (*this).local_empty_chunks_);
        Worklist_Tagged_EphemeronHashTable_128_Local::Publish(&raw mut (*this).local_ephemeron_table_list_);
        Worklist_Tagged_JSWeakRef_64_Local::Publish(&raw mut (*this).local_js_weak_refs_list_);
        Worklist_Tagged_WeakCell_64_Local::Publish(&raw mut (*this).local_weak_cells_list_);
    }

    pub unsafe fn Publish(this: *mut Self) {
        Worklist_ScavengedObjectListEntry_256_Local::Publish(&raw mut (*this).local_copied_list_);
        Worklist_ScavengedObjectListEntry_256_Local::Publish(&raw mut (*this).local_promoted_list_);
    }

    pub unsafe fn AddEphemeronHashTable(this: *mut Self, table: Tagged_EphemeronHashTable) {
        Worklist_Tagged_EphemeronHashTable_128_Local::Push(&raw mut (*this).local_ephemeron_table_list_, table);
    }

    #[inline]
    pub unsafe fn CheckOldToNewSlotForSharedUntyped_CompressedMaybeObjectSlot(
        this: *mut Self,
        chunk: *mut MemoryChunk,
        page: *mut MutablePage,
        slot: CompressedMaybeObjectSlot,
    ) {
        let object: Tagged_MaybeObject = slot.op_deref();
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object)
            && HeapLayout::InWritableSharedSpace(heap_object)
        {
            RememberedSet_3::Insert_0(page, MemoryChunk::Offset(chunk, slot.base.address()));
        }
    }

    #[inline]
    pub unsafe fn CheckOldToNewSlotForSharedTyped(
        this: *mut Self,
        chunk: *mut MemoryChunk,
        page: *mut MutablePage,
        slot_type: SlotType,
        slot_address: usize,
        new_target: Tagged_MaybeObject,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if new_target.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object)
            && HeapLayout::InWritableSharedSpace(heap_object)
        {
            let offset = MemoryChunk::Offset(chunk, slot_address);
            let _guard = rt::scoped(MutexGuard::new_Mutex_ref(MutablePage::mutex(page)));
            RememberedSet_3::InsertTyped(page, slot_type, offset as u32);
        }
    }

    pub unsafe fn PromoteIfLargeObject(this: *mut Self, object: Tagged_HeapObject) -> bool {
        let map = HeapObject::map(object.op_arrow());
        Self::HandleLargeObject(
            this,
            map,
            object,
            HeapObject::SafeSizeFromMap(object.op_arrow(), map),
            Map::ObjectFieldsFrom(Map::visitor_id(map.op_arrow())),
        )
    }

    pub unsafe fn PinAndPushObject(
        this: *mut Self,
        metadata: *mut MutablePage,
        object: Tagged_HeapObject,
        map_word: MapWord,
    ) {
        let map: Tagged_Map = map_word.ToMap();
        let object_size = HeapObject::SafeSizeFromMap(object.op_arrow(), map);
        HeapObject::set_map_word_forwarded(object.op_arrow(), object, kRelaxedStore);
        if BasePage::will_be_promoted(metadata as *const BasePage) {
            Self::PushPinnedPromotedObject(this, object, map, object_size);
        } else {
            Self::PushPinnedObject(this, object, map, object_size);
        }
    }

    pub unsafe fn PushPinnedObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        map: Tagged_Map,
        mut object_size: SafeHeapObjectSize,
    ) {
        Worklist_ScavengedObjectListEntry_256_Local::Push(
            &raw mut (*this).local_copied_list_,
            Scavenger_ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).copied_size_ =
            (*this).copied_size_.wrapping_add(*SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as usize);
    }

    pub unsafe fn PushPinnedPromotedObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        map: Tagged_Map,
        mut object_size: SafeHeapObjectSize,
    ) {
        Worklist_ScavengedObjectListEntry_256_Local::Push(
            &raw mut (*this).local_promoted_list_,
            Scavenger_ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).promoted_size_ =
            (*this).promoted_size_.wrapping_add(*SafeHeapObjectSize::base_value_34c69(&raw mut object_size) as usize);
    }
}

impl RootScavengeVisitor {
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::ScavengePointer(this, p);
    }

    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Copy all HeapObject pointers in [start, end)
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::ScavengePointer(this, p);
            SlotBase_FullObjectSlot_usize_8::op_inc(&raw mut p.base);
        }
    }

    pub unsafe fn ScavengePointer(this: *mut Self, p: FullObjectSlot) {
        let object: Tagged_Object = p.op_deref();
        if HeapLayout::InYoungGeneration(object) {
            Scavenger::ScavengeObject_FullHeapObjectSlot_0(
                (*this).scavenger_,
                FullHeapObjectSlot::new_FullObjectSlot(p.base),
                Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()),
            );
        }
    }

    pub unsafe fn ctor(this: *mut Self, scavenger: *mut Scavenger) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const RootScavengeVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).scavenger_ = scavenger;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Scavenger::Publish((*this).scavenger_);
        RootVisitor::dtor(this as *mut RootVisitor);
    }
}

// Remove this crashkey after chromium:1010312 is fixed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFullHeapCrashKey {
    pub active_: bool,
}

impl rt::Destroy for ScopedFullHeapCrashKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedFullHeapCrashKey) { ScopedFullHeapCrashKey::dtor(this) }
}

// A semi-space copying garbage collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector {
    pub heap_: *mut Heap,
    pub quarantined_page_sweeper_: unique_ptr_QuarantinedPageSweeper,
}
