// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-write-barrier-inl.h, src/heap/heap-write-barrier.cc, src/heap/heap-write-barrier.h

use crate::include::v8_internal::{IsSharedExternalPointerType, kSmiTag, kSmiTagMask};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{NEW_LO_SPACE, NEW_SPACE};
use crate::src::copies::base::flags::Flags_RangeWriteBarrierMode_u32;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_WriteBarrierMode};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::remembered_set::{
    RememberedSet_0, RememberedSet_1, RememberedSet_3, RememberedSet_6, RememberedSet_7,
};
use crate::src::objects::casting::{
    Cast_EphemeronHashTable_Object_Tagged, Cast_HeapObject_Object_Tagged, SbxCast_MutablePage_BasePage,
    UncheckedCast_TrustedObject_HeapObject,
};
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::objects::{
    SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_SCOPE, UNSAFE_SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4, TrustedPointerSlot,
};
use crate::src::objects::tagged::{
    Tagged_0862, Tagged_0e25, Tagged_142c, Tagged_17a2, Tagged_1e08, Tagged_1f9b, Tagged_24bc, Tagged_2663,
    Tagged_487e, Tagged_4e56, Tagged_5473, Tagged_5b87, Tagged_5e7b, Tagged_69f1, Tagged_803d, Tagged_8a87,
    Tagged_8d14, Tagged_8d97, Tagged_99ae, Tagged_99d4, Tagged_9f24, Tagged_ArrayList, Tagged_Boolean,
    Tagged_ByteArray, Tagged_BytecodeArray, Tagged_BytecodeWrapper, Tagged_Cell, Tagged_ClosureFeedbackCellArray,
    Tagged_Code, Tagged_CodeWrapper, Tagged_Context, Tagged_CppGCManagedBase, Tagged_CppGCManaged_BackingStore,
    Tagged_CppGCManaged_Duration, Tagged_CppGCManaged_Instant, Tagged_CppGCManaged_NativeModule,
    Tagged_CppGCManaged_PlainDate, Tagged_CppGCManaged_PlainDateTime, Tagged_CppGCManaged_PlainMonthDay,
    Tagged_CppGCManaged_PlainTime, Tagged_CppGCManaged_PlainYearMonth, Tagged_CppGCManaged_PluralRulesInternal,
    Tagged_CppGCManaged_ZonedDateTime, Tagged_DependentCode, Tagged_EnumCache, Tagged_EphemeronHashTable,
    Tagged_ExposedTrustedObject, Tagged_FeedbackCell, Tagged_FixedArray, Tagged_FixedArrayBase,
    Tagged_FixedUInt32Array, Tagged_Foreign, Tagged_HeapObject, Tagged_InstructionStream, Tagged_InterceptorInfo,
    Tagged_InternalizedString, Tagged_JSAny, Tagged_JSArray, Tagged_JSArrayBuffer, Tagged_JSCallable,
    Tagged_JSFunction, Tagged_JSGlobalProxy, Tagged_JSObject, Tagged_JSObjectOrUndefined, Tagged_JSPromise,
    Tagged_JSPrototype, Tagged_JSReceiver, Tagged_Map, Tagged_MaybeObject, Tagged_Module, Tagged_Name,
    Tagged_NameToIndexHashTable, Tagged_NativeContext, Tagged_Number, Tagged_Object,
    Tagged_ObjectBoilerplateDescription, Tagged_ObjectHashTable, Tagged_PreparseData, Tagged_RegExpData,
    Tagged_RegExpDataWrapper, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_StackTraceInfo, Tagged_String_,
    Tagged_TrustedByteArray, Tagged_TrustedFixedArray, Tagged_TrustedObject, Tagged_TurbofanType,
    Tagged_Union_ArrayList_Undefined, Tagged_Union_ByteArray_FixedArray, Tagged_Union_Cell_Undefined,
    Tagged_Union_Code_BytecodeArray, Tagged_Union_CoverageInfo_Undefined, Tagged_Union_DependentCode_Map,
    Tagged_Union_DescriptorArray_WasmStruct, Tagged_Union_JSArrayBuffer_Undefined, Tagged_Union_JSFunction_Smi,
    Tagged_Union_JSFunction_Undefined, Tagged_Union_JSPromise_Undefined, Tagged_Union_JSReceiver_Undefined,
    Tagged_Union_Name_Undefined, Tagged_Union_Null_Weak_Map, Tagged_Union_Object_Hole,
    Tagged_Union_ScopeInfo_Undefined, Tagged_Union_SharedFunctionInfo_Script, Tagged_Union_Smi_AllocationSite,
    Tagged_Union_Smi_ByteArray, Tagged_Union_Smi_BytecodeArray, Tagged_Union_Smi_Cell, Tagged_Union_Smi_Code,
    Tagged_Union_Smi_CppGCManagedBase, Tagged_Union_Smi_FixedArray, Tagged_Union_Smi_FixedArray_Undefined,
    Tagged_Union_Smi_Foreign_Undefined, Tagged_Union_Smi_Hole, Tagged_Union_Smi_JSObject, Tagged_Union_Smi_LoadHandler,
    Tagged_Union_Smi_PromiseReaction, Tagged_Union_Smi_SharedFunctionInfo, Tagged_Union_Smi_String_,
    Tagged_Union_Smi_String__ScopeInfo, Tagged_Union_Smi_TrustedByteArray, Tagged_Union_Smi_TrustedObject,
    Tagged_Union_Smi_Undefined, Tagged_Union_Smi_WeakArrayList, Tagged_Union_SourceTextModule_TheHole,
    Tagged_Union_StackTraceInfo_TheHole, Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject,
    Tagged_Union_Undefined_AccessCheckInfo, Tagged_Union_Undefined_InterceptorInfo, Tagged_Union_Undefined_JSFunction,
    Tagged_Union_WasmCustomMapWrapper_Null, Tagged_Union_WeakArrayList_Undefined, Tagged_Union_WeakCell_Undefined,
    Tagged_WasmCustomMap, Tagged_WasmDispatchTable, Tagged_WasmFuncRef, Tagged_WasmImportData,
    Tagged_WasmInstanceObject, Tagged_WasmInternalFunction, Tagged_WasmModuleObject, Tagged_WasmStackObject,
    Tagged_WasmSuspenderObject, Tagged_WasmTrustedInstanceData, Tagged_WeakArrayList, Tagged_a4a9, Tagged_a613,
    Tagged_ac1b, Tagged_accb, Tagged_af7b, Tagged_afe1, Tagged_bf90, Tagged_cc7d, Tagged_d84f, Tagged_e64c,
    Tagged_ea67, Tagged_efc8, Tagged_faf3,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer::{
    CodePointerMember, TrustedPointerMember_BytecodeArray_12_12, TrustedPointerMember_ExposedTrustedObject_8_13,
    TrustedPointerMember_RegExpData_7_7, TrustedPointerMember_Union_Code_BytecodeArray_12_13,
    TrustedPointerMember_WasmDispatchTable_5_5, TrustedPointerMember_WasmInternalFunction_3_3,
    TrustedPointerMember_WasmSuspenderObject_6_6, TrustedPointerMember_WasmTrustedInstanceData_4_4,
};
use crate::src::sandbox::trusted_pointer_tag::{
    TrustedPointerTag, kBytecodeArrayTrustedPointerTag, kRegExpDataTrustedPointerTag,
    kWasmDispatchTableTrustedPointerTag, kWasmSuspenderTrustedPointerTag, kWasmTrustedInstanceDataTrustedPointerTag,
};

impl WriteBarrier {
    // static
    #[inline]
    pub unsafe fn CombinedWriteBarrierInternal(
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        // Fast path: Marking is off and the host objects is either in the young
        // generation or shared space, for which we don't require remembered sets.
        if !MemoryChunk::PointersFromHereAreInteresting(host_chunk) {
            return;
        }
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
        // Old to old writes can bail out when marking is off.
        if !MemoryChunk::PointersToHereAreInteresting(value_chunk) {
            return;
        }
        Self::CombinedWriteBarrierInternalSlow(host, host_chunk, slot, value, value_chunk);
    }

    // static
    #[inline]
    pub unsafe fn ComputeWriteBarrierModeForObject(
        object: Tagged_HeapObject,
        promise: DisallowGarbageCollection,
    ) -> WriteBarrierMode {
        if FlagValues::disable_write_barriers.to_bool() {
            return SKIP_WRITE_BARRIER;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        if MemoryChunk::IsMarking(chunk) {
            return UPDATE_WRITE_BARRIER;
        }
        if HeapLayout::InYoungGeneration_MemoryChunk_ptr(chunk, object) {
            return SKIP_WRITE_BARRIER_SCOPE;
        }
        UPDATE_WRITE_BARRIER
    }

    // static
    #[inline]
    pub unsafe fn GetWriteBarrierModeForObject(
        ret: *mut WriteBarrierModeScope,
        object: Tagged_HeapObject,
        promise: DisallowGarbageCollection,
    ) {
        let mode = Self::ComputeWriteBarrierModeForObject(object, promise);
        WriteBarrierModeScope::ctor_Tagged_HeapObject(ret, object, mode);
    }

    // static
    #[inline]
    pub unsafe fn ForRelocInfo(
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        Self::GenerationalForRelocInfo(host, rinfo, value);
        Self::SharedForRelocInfo(host, rinfo, value);
        Self::MarkingForRelocInfo(host, rinfo, value);
    }

    // static
    #[inline]
    pub unsafe fn ForValue_ByteArray_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_ByteArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_FixedArray_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_FixedArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_FixedUInt32Array(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_FixedUInt32Array,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_HeapObject_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Map_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_Map,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_NativeContext_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_NativeContext,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Object_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_MaybeObject_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmImportData(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_WasmImportData,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmInstanceObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_WasmInstanceObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmTrustedInstanceData(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    // static
    #[inline]
    pub unsafe fn ForValue_ArrayList(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_ArrayList,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Boolean(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Boolean,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_ByteArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_ByteArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_BytecodeWrapper(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_BytecodeWrapper,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Cell(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Cell,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_ClosureFeedbackCellArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_ClosureFeedbackCellArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Context(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Context,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_Duration(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_Duration,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_Instant(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_Instant,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_PlainDate(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_PlainDate,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_PlainDateTime(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_PlainDateTime,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_PlainMonthDay(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_PlainMonthDay,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_PlainTime(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_PlainTime,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_PlainYearMonth(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_PlainYearMonth,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_ZonedDateTime(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_ZonedDateTime,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_BackingStore(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_BackingStore,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_8787(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_d84f,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_1052(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_99ae,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_PluralRulesInternal(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_PluralRulesInternal,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManaged_NativeModule(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManaged_NativeModule,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CppGCManagedBase(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_CppGCManagedBase,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_DependentCode(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_DependentCode,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_EnumCache(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_EnumCache,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_FeedbackCell(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_FeedbackCell,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_FixedArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_FixedArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_FixedArrayBase(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_FixedArrayBase,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Foreign(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Foreign,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_HeapObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_InterceptorInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_InternalizedString(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_InternalizedString,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSArrayBuffer(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSArrayBuffer,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSFunction(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSFunction,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSGlobalProxy(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSGlobalProxy,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSPromise(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSPromise,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSReceiver(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSReceiver,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Map(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Map,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Module(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Module,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Name(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Name,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_NameToIndexHashTable(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_NameToIndexHashTable,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_NativeContext(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_NativeContext,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Object(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_ObjectBoilerplateDescription(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_ObjectBoilerplateDescription,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_ObjectHashTable(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_ObjectHashTable,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_PreparseData(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_PreparseData,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_RegExpDataWrapper(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_RegExpDataWrapper,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Script(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Script,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_SharedFunctionInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_StackTraceInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_StackTraceInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_String_(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_String_,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_TurbofanType(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_TurbofanType,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_ArrayList_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_ArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_ByteArray_FixedArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_ByteArray_FixedArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Cell_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Cell_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_CoverageInfo_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_CoverageInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_DependentCode_Map(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_DependentCode_Map,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_DescriptorArray_WasmStruct(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_DescriptorArray_WasmStruct,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_c212(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_bf90,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_4c06(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_803d,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_e848(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_e64c,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_1293(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_24bc,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_048d(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_17a2,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_JSArrayBuffer_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_JSArrayBuffer_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSCallable(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSCallable,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_304a(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_142c,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_JSFunction_Smi(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_JSFunction_Smi,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_JSFunction_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_JSFunction_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_9730(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_0862,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSObjectOrUndefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSObjectOrUndefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_JSPromise_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_JSPromise_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_0151(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_5e7b,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSPrototype(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSPrototype,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_JSReceiver_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_JSReceiver_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Name_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Name_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Null_Weak_Map(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Null_Weak_Map,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Object_Hole(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Object_Hole,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_b739(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_faf3,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_3ca3(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_487e,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_ScopeInfo_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_ScopeInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_f998(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_0e25,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_SharedFunctionInfo_Script(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_SharedFunctionInfo_Script,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_326c(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_99d4,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_AllocationSite(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_AllocationSite,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_ByteArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_ByteArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_b48c(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_ac1b,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_Cell(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_Cell,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_Code(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_Code,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_CppGCManagedBase(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_CppGCManagedBase,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_29de(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_4e56,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_FixedArray_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_FixedArray_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_FixedArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_FixedArray,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_Foreign_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_Foreign_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_8521(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_2663,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_9367(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_accb,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_ac89(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_1e08,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_4074(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_5b87,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_JSAny(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_JSAny,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_7b84(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_8d97,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Number(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Number,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_MaybeObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_Hole(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_Hole,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_b110(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_a613,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_JSObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_JSObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_LoadHandler(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_LoadHandler,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_0bb9(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_9f24,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_43f4(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_5473,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_PromiseReaction(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_PromiseReaction,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_SharedFunctionInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_String__ScopeInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_String__ScopeInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_String_(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_String_,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_abd8(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_1f9b,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Smi_WeakArrayList(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_WeakArrayList,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_SourceTextModule_TheHole(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_SourceTextModule_TheHole,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_StackTraceInfo_TheHole(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_StackTraceInfo_TheHole,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_String__Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_String__Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_a477(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_af7b,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_TheHole_JSObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_TheHole_JSObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Undefined_AccessCheckInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Undefined_AccessCheckInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_f2b6(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_69f1,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_7a95(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_cc7d,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Undefined_InterceptorInfo(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_Undefined_JSFunction(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_c783(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_a4a9,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_f4ff(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_afe1,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_WasmCustomMapWrapper_Null(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_WasmCustomMapWrapper_Null,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_WeakArrayList_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_WeakArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Union_WeakCell_Undefined(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_WeakCell_Undefined,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_97ba(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_efc8,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmCustomMap(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmCustomMap,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmFuncRef(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmFuncRef,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmModuleObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmModuleObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WasmStackObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmStackObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_WeakArrayList(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WeakArrayList,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedObjectSlot(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    // static
    #[inline]
    pub unsafe fn ForValue_CodeWrapper(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_CodeWrapper,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Map_CompressedMaybeObjectSlot(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_Map,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Object_CompressedMaybeObjectSlot(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_String__CompressedMaybeObjectSlot(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_String_,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }

    //   static
    #[inline]
    pub unsafe fn ForEphemeronHashTable(
        host: Tagged_EphemeronHashTable,
        slot: CompressedObjectSlot,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        if !value.base.IsHeapObject() {
            return;
        }
        let host_chunk = MemoryChunk::FromHeapObject_EphemeronHashTable(host);
        let heap_object_value = Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug());
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(heap_object_value);
        let pointers_from_here_are_interesting: bool = !(*host_chunk).IsYoungOrSharedChunk();
        let is_marking = MemoryChunk::IsMarking(host_chunk);
        if is_marking {
            // Marking barrier: mark value & record slots when marking is on.
            Self::MarkingSlow_1(
                host.base,
                CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                heap_object_value,
            );
        } else if pointers_from_here_are_interesting && (*value_chunk).IsYoungOrSharedChunk() {
            Self::CombinedGenerationalAndSharedEphemeronBarrierSlow(host, slot.base.address(), heap_object_value);
        }
    }

    // static
    #[inline]
    pub unsafe fn ForExternalPointer_IsolateForSandbox(
        isolate: IsolateForSandbox,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        Self::Marking_IsolateForSandbox(isolate, host, slot, handle);
    }

    // static
    #[inline]
    pub unsafe fn ForTrustedPointer(
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        // Objects referenced via indirect pointers are currently never allocated in
        // the young generation.
        if !FlagValues::sticky_mark_bits.to_bool() {}
        Self::Marking_TrustedPointerSlot(host, slot);
    }

    // static
    #[inline]
    pub unsafe fn ForTrustedPointer_BytecodeArray_12_12(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_BytecodeArray_12_12,
        value: Tagged_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(
                slot as usize,
                TrustedPointerTagRange {
                    first: kBytecodeArrayTrustedPointerTag,
                    last: kBytecodeArrayTrustedPointerTag,
                },
            ),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_Code_13_13(
        host: *mut HeapObject,
        slot: *mut CodePointerMember,
        value: Tagged_Code,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(slot as usize, TrustedPointerTagRange { first: 13, last: 13 }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_ExposedTrustedObject_8_13(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_ExposedTrustedObject_8_13,
        value: Tagged_ExposedTrustedObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(slot as usize, TrustedPointerTagRange { first: 8, last: 13 }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_RegExpData_7_7(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_RegExpData_7_7,
        value: Tagged_RegExpData,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(
                slot as usize,
                TrustedPointerTagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
            ),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_Union_Code_BytecodeArray_12_13(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_Union_Code_BytecodeArray_12_13,
        value: Tagged_Union_Code_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(
                slot as usize,
                TrustedPointerTagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 },
            ),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_WasmDispatchTable_5_5(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_WasmDispatchTable_5_5,
        value: Tagged_WasmDispatchTable,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(
                slot as usize,
                TrustedPointerTagRange {
                    first: kWasmDispatchTableTrustedPointerTag,
                    last: kWasmDispatchTableTrustedPointerTag,
                },
            ),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_WasmInternalFunction_3_3(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_WasmInternalFunction_3_3,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(slot as usize, TrustedPointerTagRange { first: 3, last: 3 }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_WasmSuspenderObject_6_6(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_WasmSuspenderObject_6_6,
        value: Tagged_WasmSuspenderObject,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(
                slot as usize,
                TrustedPointerTagRange {
                    first: kWasmSuspenderTrustedPointerTag,
                    last: kWasmSuspenderTrustedPointerTag,
                },
            ),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_WasmTrustedInstanceData_4_4(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_WasmTrustedInstanceData_4_4,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new(
                slot as usize,
                TrustedPointerTagRange {
                    first: kWasmTrustedInstanceDataTrustedPointerTag,
                    last: kWasmTrustedInstanceDataTrustedPointerTag,
                },
            ),
            value.base,
            mode,
        );
    }

    // static
    #[inline]
    pub unsafe fn ForJSDispatchHandle_Tagged_HeapObject(
        host: Tagged_HeapObject,
        handle: JSDispatchHandle,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        Self::Marking(host, handle);
    }

    // static
    #[inline]
    pub unsafe fn ForJSDispatchHandle(host: *mut HeapObject, handle: JSDispatchHandle, mode: WriteBarrierMode) {
        Self::ForJSDispatchHandle_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host), handle, mode);
    }

    // static
    #[inline]
    pub unsafe fn ForProtectedPointer(
        host: Tagged_TrustedObject,
        slot: ProtectedPointerSlot,
        value: Tagged_TrustedObject,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        if MemoryChunk::InWritableSharedSpace(MemoryChunk::FromHeapObject_TrustedObject(value)) {
            Self::SharedSlow_Tagged_TrustedObject(host, slot, value);
        }
        Self::Marking_Tagged_TrustedObject(host, slot, value);
    }

    // static
    #[inline]
    pub unsafe fn ForProtectedPointer_BytecodeArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_Code(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Code,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_TrustedByteArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_TrustedByteArray,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_TrustedFixedArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_TrustedFixedArray,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_Union_Smi_BytecodeArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_Union_Smi_TrustedByteArray(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_TrustedByteArray,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_080e(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_8d14,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_Union_Smi_TrustedObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_Union_Smi_TrustedObject,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_f265(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_8a87,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_WasmInternalFunction(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_WasmSuspenderObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmSuspenderObject,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_WasmTrustedInstanceData(
        host: *mut HeapObject,
        slot: *mut TaggedImpl_0_u32,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::ForProtectedPointer(
            UncheckedCast_TrustedObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host)),
            ProtectedPointerSlot::new(slot as usize),
            UncheckedCast_TrustedObject_HeapObject(value_object),
            mode,
        );
    }

    // static
    #[inline]
    pub unsafe fn GenerationalForRelocInfo(
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        object: Tagged_HeapObject,
    ) {
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
            return;
        }
        Self::GenerationalBarrierForCodeSlow(host, rinfo, object);
    }

    // static
    #[inline]
    pub unsafe fn IsLocalMarking_Isolate(isolate: *mut Isolate) -> bool {
        IsolateData::is_local_marking(Isolate::isolate_data(isolate))
    }

    // static
    #[inline]
    pub unsafe fn IsAnyMarking_Isolate(isolate: *mut Isolate) -> bool {
        IsolateData::is_any_marking_active(Isolate::isolate_data(isolate))
    }

    // static
    #[inline]
    pub unsafe fn IsMarkingUntrusted(object: Tagged_HeapObject) -> bool {
        MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(object))
    }

    #[inline]
    pub unsafe fn MarkingForTesting(host: Tagged_HeapObject, slot: CompressedObjectSlot, value: Tagged_Object) {
        if !value.base.IsHeapObject() {
            return;
        }
        let value_heap_object = Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug());
        Self::Marking_CompressedHeapObjectSlot(
            host,
            CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn Marking_CompressedMaybeObjectSlot(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_MaybeObject,
    ) {
        let mut value_heap_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
            return;
        }
        Self::Marking_CompressedHeapObjectSlot(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn Marking_CompressedHeapObjectSlot(
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        if !Self::IsMarkingUntrusted(host) {
            return;
        }
        Self::MarkingSlow_0(host, slot, value);
    }

    #[inline]
    pub unsafe fn MarkingForRelocInfo(
        host: Tagged_InstructionStream,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        if !Self::IsMarkingUntrusted(host.base) {
            return;
        }
        Self::MarkingSlow_Tagged_InstructionStream(host, reloc_info, value);
    }

    #[inline]
    pub unsafe fn SharedForRelocInfo(
        host: Tagged_InstructionStream,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
        if !MemoryChunk::InWritableSharedSpace(value_chunk) {
            return;
        }
        Self::SharedSlow(host, reloc_info, value);
    }

    // static
    #[inline]
    pub unsafe fn ForArrayBufferExtension_Isolate(
        isolate: *mut Isolate,
        host: Tagged_JSArrayBuffer,
        extension: *mut ArrayBufferExtension,
    ) {
        if extension.is_null() {
            return;
        }
        if !Self::IsLocalMarking_Isolate(isolate) {
            return;
        }
        Self::MarkingSlow_Tagged_JSArrayBuffer(host, extension);
    }

    #[inline]
    pub unsafe fn Marking_IsolateForSandbox(
        isolate: IsolateForSandbox,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
    ) {
        if !Self::IsAnyMarking_Isolate(isolate.GetIsolate()) {
            return;
        }
        Self::MarkingSlow_ExternalPointerSlot(host, slot, handle);
    }

    #[inline]
    pub unsafe fn Marking_TrustedPointerSlot(host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        if marking_barrier.is_null() || MarkingBarrier::is_not_major(marking_barrier) {
            return;
        }
        Self::MarkingSlow_TrustedPointerSlot(host, slot);
    }

    #[inline]
    pub unsafe fn Marking_Tagged_TrustedObject(
        host: Tagged_TrustedObject,
        slot: ProtectedPointerSlot,
        value: Tagged_TrustedObject,
    ) {
        if !Self::IsMarkingUntrusted(host.base) {
            return;
        }
        Self::MarkingSlow_Tagged_TrustedObject(host, slot, value);
    }

    #[inline]
    pub unsafe fn Marking(host: Tagged_HeapObject, handle: JSDispatchHandle) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        if marking_barrier.is_null() || MarkingBarrier::is_not_major(marking_barrier) {
            return;
        }
        Self::MarkingSlow(host, handle);
    }

    // static
    #[inline]
    pub unsafe fn MarkingFromTracedHandle(value: Tagged_Object) {
        if !value.base.IsHeapObject() {
            return;
        }
        Self::MarkingSlowFromTracedHandle(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()));
    }

    // static
    #[inline]
    pub unsafe fn ForCppHeapPointer(host: Tagged_ea67, slot: CppHeapPointerSlot, value: *mut rt::c_void) {
        // The global write barrier guard is always armed when the young generation is
        // enabled for CppHeap. We must base these checks on trusted data to avoid
        // desync between table entry and value object.
        if !crate::include::cppgc::internal::write_barrier::WriteBarrier::IsEnabled() {
            return;
        }
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        // The global check is probabilistic and we need an exact check here.
        if MarkingBarrier::is_not_major(marking_barrier) {
            // There is no young-gen CppHeapPointerTable space so we should not mark
            // the table entry in this case.
            Self::GenerationalBarrierForCppHeapPointer(MarkingBarrier::heap(marking_barrier), host, value);
            return;
        }
        // Marking for a full GC is enabled.
        Self::MarkingSlowFromCppHeapWrappable(MarkingBarrier::heap(marking_barrier), host, slot, value);
    }

    // static
    #[inline]
    pub unsafe fn GenerationalBarrierForCppHeapPointer(heap: *mut Heap, host: Tagged_ea67, value: *mut rt::c_void) {
        if value.is_null() {
            return;
        }
        let page = BasePage::FromHeapObject(host.base);
        let space_id = BasePage::owner_identity(page);
        if space_id == NEW_SPACE || space_id == NEW_LO_SPACE {
            return;
        }
        Self::GenerationalBarrierForCppHeapPointerSlow(heap, host, value);
    }
}

rt::thread_local! { pub static current_marking_barrier: *mut MarkingBarrier; }

impl WriteBarrier {
    pub unsafe fn CurrentMarkingBarrier(verification_candidate: Tagged_HeapObject) -> *mut MarkingBarrier {
        let marking_barrier = *current_marking_barrier.p();
        marking_barrier
    }

    pub unsafe fn SetForThread(marking_barrier: *mut MarkingBarrier) -> *mut MarkingBarrier {
        let existing = *current_marking_barrier.p();
        *current_marking_barrier.p() = marking_barrier;
        existing
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_0(host: Tagged_HeapObject, slot: CompressedHeapObjectSlot, value: Tagged_HeapObject) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        MarkingBarrier::Write_CompressedHeapObjectSlot_0(marking_barrier, host, slot, value);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_1(host: Tagged_HeapObject, slot: CompressedHeapObjectSlot, value: Tagged_HeapObject) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        MarkingBarrier::Write_CompressedHeapObjectSlot_1(marking_barrier, host, slot, value);
    }

    // static
    #[inline(never)]
    pub unsafe fn MarkingSlowFromTracedHandle(value: Tagged_HeapObject) {
        let marking_barrier = Self::CurrentMarkingBarrier(value);
        MarkingBarrier::WriteWithoutHost(marking_barrier, value);
    }

    // This is currently a combined barrier for marking both the CppHeapPointerTable
    // entry and the referenced object (if any).
    //
    // static
    #[inline(never)]
    pub unsafe fn MarkingSlowFromCppHeapWrappable(
        heap: *mut Heap,
        host: Tagged_ea67,
        slot: CppHeapPointerSlot,
        object: *mut rt::c_void,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        let mut isolate =
            IsolateForPointerCompression::new_Isolate(Heap::isolate(MarkingBarrier::heap(marking_barrier)));
        let table: *mut CppHeapPointerTable = IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate);
        let space = IsolateForPointerCompression::GetCppHeapPointerTableSpace(&raw mut isolate);
        let handle: u32 = slot.Relaxed_LoadHandle();
        CppHeapPointerTable::Mark(table, space, handle, slot.base.address());
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_usize_usize(CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer), object as usize);
        rt::check!(_cmp, V8_Fatal, c"table.Get(handle, kAnyCppHeapPointer) == reinterpret_cast<Address>(object)");
        if !object.is_null() {
            CppHeap::WriteBarrier(CppHeap::From(Heap::cpp_heap(heap)), object);
        }
    }

    // static
    #[inline(never)]
    pub unsafe fn GenerationalBarrierForCppHeapPointerSlow(heap: *mut Heap, host: Tagged_ea67, value: *mut rt::c_void) {
        let cpp_heap = Heap::cpp_heap(heap);
        CppHeap::RememberCrossHeapReferenceIfNeeded(CppHeap::From(cpp_heap), host, value);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_Tagged_InstructionStream(
        host: Tagged_InstructionStream,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        MarkingBarrier::Write_Tagged_InstructionStream(marking_barrier, host, reloc_info, value);
    }

    // static
    #[inline(never)]
    pub unsafe fn SharedSlow(host: Tagged_InstructionStream, reloc_info: *mut RelocInfo, value: Tagged_HeapObject) {
        let info = MarkCompactCollector::ProcessRelocInfo(host, reloc_info, value);
        let _write_scope = rt::scoped(MutexGuard::new_Mutex_ref(MutablePage::mutex(info.page_metadata)));
        RememberedSet_3::InsertTyped(info.page_metadata, info.slot_type, info.offset);
    }

    // static
    #[inline(never)]
    pub unsafe fn SharedHeapBarrierSlow(object: Tagged_HeapObject, slot: usize) {
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        RememberedSet_3::Insert_0(
            SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(chunk), SourceLocation::CurrentIfDebug()),
            MemoryChunk::Offset(chunk, slot),
        );
    }

    // static
    #[inline(never)]
    pub unsafe fn SharedSlow_Tagged_TrustedObject(
        host: Tagged_TrustedObject,
        slot: ProtectedPointerSlot,
        value: Tagged_TrustedObject,
    ) {
        if !MemoryChunk::InWritableSharedSpace(MemoryChunk::FromHeapObject_TrustedObject(host)) {
            let host_chunk_metadata = MutablePage::FromHeapObject(Isolate::Current(), host.base);
            RememberedSet_6::Insert_0(
                host_chunk_metadata,
                BasePage::Offset(host_chunk_metadata as *const BasePage, slot.base.base.address()),
            );
        }
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_Tagged_JSArrayBuffer(host: Tagged_JSArrayBuffer, extension: *mut ArrayBufferExtension) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        MarkingBarrier::Write_Tagged_JSArrayBuffer(marking_barrier, host, extension);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_ExternalPointerSlot(host: Tagged_HeapObject, slot: ExternalPointerSlot, handle: u32) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        if marking_barrier.is_null() {
            return;
        }
        let isolate = Heap::isolate(MarkingBarrier::heap(marking_barrier));
        if IsSharedExternalPointerType(slot.tag_range()) {
            if MarkingBarrier::is_not_major(marking_barrier)
                && !IsolateData::is_shared_marking(Isolate::isolate_data(isolate))
            {
                return;
            }
        } else if !MarkingBarrier::is_activated(marking_barrier) {
            return;
        }
        let mut isolate_for_compression = IsolateForPointerCompression::new_Isolate(isolate);
        let table: *mut ExternalPointerTable = IsolateForPointerCompression::GetExternalPointerTableFor(
            &raw mut isolate_for_compression,
            slot.tag_range(),
        );
        let space = IsolateForPointerCompression::GetExternalPointerTableSpaceFor(
            &raw mut isolate_for_compression,
            slot.tag_range(),
            host.address(),
        );
        ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
        if MarkingBarrier::is_minor(marking_barrier) && HeapLayout::InYoungGeneration_Tagged_HeapObject(host) {
            let host_page = MutablePage::FromHeapObject(isolate, host);
            RememberedSet_7::Insert_0(host_page, BasePage::Offset(host_page as *const BasePage, slot.base.address()));
        }
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_TrustedPointerSlot(host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        MarkingBarrier::Write(marking_barrier, host, slot);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_Tagged_TrustedObject(
        host: Tagged_TrustedObject,
        slot: ProtectedPointerSlot,
        value: Tagged_TrustedObject,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        MarkingBarrier::Write_ProtectedPointerSlot_0(marking_barrier, host.base, slot, value.base);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow(host: Tagged_HeapObject, handle: JSDispatchHandle) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        // The JSDispatchTable is only marked during major GC so we can skip the
        // barrier if we're only doing a minor GC.
        // This is mostly an optimization, but it does help avoid scenarios where a
        // minor GC marking barrier marks a table entry as alive but not the Code
        // object contained in it (because it's not a young-gen object).
        if MarkingBarrier::is_minor(marking_barrier) {
            return;
        }
        // Mark both the table entry and its content.
        let isolate = Isolate::Current();
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(isolate);
        JSDispatchTable::Mark(jdt, handle);
        MarkingBarrier::MarkValue(marking_barrier, host, JSDispatchTable::GetCode(jdt, handle).base);
        // We don't need to record a slot here because the entries in the
        // JSDispatchTable are not compacted and because the pointers stored in the
        // table entries are updated after compacting GC.
    }

    pub unsafe fn MarkingFromCode(raw_host: usize, raw_slot: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let value: usize = slot.op_deref().base.ptr();
        Self::Marking_CompressedMaybeObjectSlot(host, slot, Tagged_MaybeObject::new_usize(value));
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn TrustedPointerMarkingFromCode(raw_host: usize, raw_slot: usize, raw_tag: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        let tag = raw_tag as TrustedPointerTag;
        let slot = TrustedPointerSlot::new(raw_slot, TrustedPointerTagRange::new(tag));
        Self::Marking_TrustedPointerSlot(host, slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn SharedMarkingFromCode(raw_host: usize, raw_slot: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let raw_value: usize = slot.op_deref().base.ptr();
        let value = Tagged_MaybeObject::new_usize(raw_value);
        Self::Marking_CompressedMaybeObjectSlot(host, slot, value);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn SharedFromCode(raw_host: usize, raw_slot: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        Self::SharedHeapBarrierSlow(host, raw_slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    // static
    pub unsafe fn PageFlagsAreConsistent(object: Tagged_HeapObject) -> bool {
        let metadata = BasePage::FromHeapObject_Isolate_ptr(Isolate::Current(), object);
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        if !FlagValues::sticky_mark_bits.to_bool() {
            let identity = BaseSpace::identity(BasePage::owner(metadata));
            let _cmp =
                CmpEQImpl_bool_bool(identity == NEW_SPACE || identity == NEW_LO_SPACE, (*chunk).InYoungGeneration());
            rt::check!(
                _cmp,
                V8_Fatal,
                c"identity == NEW_SPACE || identity == NEW_LO_SPACE == chunk->InYoungGeneration()"
            );
        }
        // Marking consistency.
        if BasePage::IsWritable(metadata) {
            // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
            // find a heap. The exception is when the ReadOnlySpace is writeable, during
            // bootstrapping, so explicitly allow this case.
            let heap = Heap::FromWritableHeapObject(object);
            if MemoryChunk::InWritableSharedSpace(chunk) {
                let _cmp = CmpEQImpl_bool_bool(
                    MemoryChunk::IsMarking(chunk),
                    IncrementalMarking::IsMajorMarking(Heap::incremental_marking(heap)),
                );
                rt::check!(_cmp, V8_Fatal, c"chunk->IsMarking() == heap->incremental_marking()->IsMajorMarking()");
            } else {
                let _cmp = CmpEQImpl_bool_bool(
                    MemoryChunk::IsMarking(chunk),
                    IncrementalMarking::IsMarking(Heap::incremental_marking(heap)),
                );
                rt::check!(_cmp, V8_Fatal, c"chunk->IsMarking() == heap->incremental_marking()->IsMarking()");
            }
        } else {
            rt::check!(!MemoryChunk::IsMarking(chunk), V8_Fatal, c"!chunk->IsMarking()");
        }
        true
    }

    // static
    #[inline(never)]
    pub unsafe fn GenerationalBarrierForCodeSlow(
        host: Tagged_InstructionStream,
        rinfo: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, value);
        let _write_scope = rt::scoped(MutexGuard::new_Mutex_ref(MutablePage::mutex(info.page_metadata)));
        RememberedSet_0::InsertTyped(info.page_metadata, info.slot_type, info.offset);
    }

    // static
    #[inline(never)]
    pub unsafe fn CombinedGenerationalAndSharedEphemeronBarrierSlow(
        table: Tagged_EphemeronHashTable,
        slot: usize,
        value: Tagged_HeapObject,
    ) {
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(value) {
            let table_chunk = MutablePage::FromHeapObject(Isolate::Current(), table.base);
            EphemeronRememberedSet::RecordEphemeronKeyWrite(
                Heap::ephemeron_remembered_set(BasePage::heap(table_chunk as *const BasePage)),
                table,
                slot,
            );
        } else {
            Self::SharedHeapBarrierSlow(table.base, slot);
        }
    }

    // static
    #[inline(never)]
    pub unsafe fn CombinedGenerationalAndSharedBarrierSlow(
        object: Tagged_HeapObject,
        slot: usize,
        value: Tagged_HeapObject,
    ) {
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(value) {
            Self::GenerationalBarrierSlow(object, slot, value);
        } else {
            Self::SharedHeapBarrierSlow(object, slot);
        }
    }

    // static
    #[inline(never)]
    pub unsafe fn CombinedWriteBarrierInternalSlow(
        host: Tagged_HeapObject,
        host_chunk: *mut MemoryChunk,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
        value_chunk: *mut MemoryChunk,
    ) {
        // Generational or shared heap write barrier (old-to-new or
        // old-to-shared).
        let pointers_from_here_are_interesting: bool = !(*host_chunk).IsYoungOrSharedChunk();
        if pointers_from_here_are_interesting && (*value_chunk).IsYoungOrSharedChunk() {
            Self::CombinedGenerationalAndSharedBarrierSlow(host, slot.base.address(), value);
        }
        // Marking barrier: mark value & record slots when marking is on.
        if MemoryChunk::IsMarking(host_chunk) {
            Self::MarkingSlow_0(host, slot, value);
        }
    }

    //  static
    #[inline(never)]
    pub unsafe fn GenerationalBarrierSlow(host: Tagged_HeapObject, slot: usize, value: Tagged_HeapObject) {
        let local_heap = LocalHeap::Current() as *const LocalHeap;
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, Heap::isolate(LocalHeap::heap(local_heap))),
            SourceLocation::CurrentIfDebug(),
        );
        if LocalHeap::is_main_thread(local_heap) {
            RememberedSet_0::Insert_1(host_page, MemoryChunk::Offset(host_chunk, slot));
        } else {
            RememberedSet_1::Insert_0(host_page, MemoryChunk::Offset(host_chunk, slot));
        }
    }

    // static
    pub unsafe fn EphemeronKeyWriteBarrierFromCode(raw_object: usize, key_slot_address: usize, isolate: *mut Isolate) {
        let table = Cast_EphemeronHashTable_Object_Tagged(
            Tagged_Object::new_usize(raw_object),
            SourceLocation::CurrentIfDebug(),
        );
        let key_slot = CompressedObjectSlot::new(key_slot_address);
        Self::ForEphemeronHashTable(table, key_slot, key_slot.op_deref(), UPDATE_WRITE_BARRIER);
    }
}

pub type RangeWriteBarrierMode = u32;
pub const kDoGenerationalOrShared: RangeWriteBarrierMode = 1 << 0;
pub const kDoMarking: RangeWriteBarrierMode = 1 << 1;
pub const kDoEvacuationSlotRecording: RangeWriteBarrierMode = 1 << 2;

pub unsafe fn ForRangeImpl_1_CompressedMaybeObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_1_CompressedMaybeObjectSlot_kPageMask;
    if (1 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 1 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_1_CompressedMaybeObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_MaybeObject = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (1 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 1 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (1 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (1 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_1_CompressedObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_1_CompressedObjectSlot_kPageMask;
    if (1 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 1 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_1_CompressedObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_Object = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (1 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 1 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (1 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (1 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_2_CompressedMaybeObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_2_CompressedMaybeObjectSlot_kPageMask;
    if (2 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 2 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_2_CompressedMaybeObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_MaybeObject = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (2 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 2 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (2 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (2 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_2_CompressedObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_2_CompressedObjectSlot_kPageMask;
    if (2 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 2 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_2_CompressedObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_Object = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (2 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 2 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (2 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (2 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_3_CompressedMaybeObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_3_CompressedMaybeObjectSlot_kPageMask;
    if (3 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 3 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_3_CompressedMaybeObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_MaybeObject = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (3 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 3 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (3 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (3 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_3_CompressedObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_3_CompressedObjectSlot_kPageMask;
    if (3 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 3 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_3_CompressedObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_Object = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (3 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 3 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (3 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (3 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_6_CompressedMaybeObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_6_CompressedMaybeObjectSlot_kPageMask;
    if (6 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 6 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_6_CompressedMaybeObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_MaybeObject = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (6 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 6 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (6 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (6 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_6_CompressedObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_6_CompressedObjectSlot_kPageMask;
    if (6 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 6 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_6_CompressedObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_Object = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (6 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 6 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (6 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (6 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_7_CompressedMaybeObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_7_CompressedMaybeObjectSlot_kPageMask;
    if (7 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 7 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_7_CompressedMaybeObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_MaybeObject = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (7 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 7 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (7 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (7 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub unsafe fn ForRangeImpl_7_CompressedObjectSlot(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page: u32 = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32
        & ForRangeImpl_7_CompressedObjectSlot_kPageMask;
    if (7 & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if 7 == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_7_CompressedObjectSlot_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
            }
            let value: Tagged_Object = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_heap_object) {
                break 'next;
            }
            if (7 & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet_0::Insert_1(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet_3::Insert_0(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if 7 == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (7 & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (7 & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
    }
}

pub const ForRangeImpl_2_CompressedObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_7_CompressedObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_2_CompressedMaybeObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_1_CompressedMaybeObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_3_CompressedMaybeObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_7_CompressedMaybeObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_6_CompressedMaybeObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_3_CompressedObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_1_CompressedObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

pub const ForRangeImpl_6_CompressedObjectSlot_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

impl WriteBarrier {
    pub unsafe fn ForRange_CompressedMaybeObjectSlot(
        heap: *mut Heap,
        object: Tagged_HeapObject,
        start_slot: CompressedMaybeObjectSlot,
        end_slot: CompressedMaybeObjectSlot,
    ) {
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        let source_chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let mut mode = Flags_RangeWriteBarrierMode_u32::new();
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) && !MemoryChunk::InWritableSharedSpace(source_chunk)
        {
            Flags_RangeWriteBarrierMode_u32::op_or_assign(&raw mut mode, kDoGenerationalOrShared);
        }
        if MemoryChunk::IsMarking(source_chunk) {
            Flags_RangeWriteBarrierMode_u32::op_or_assign(&raw mut mode, kDoMarking);
            if !(*source_chunk).ShouldSkipEvacuationSlotRecording() {
                Flags_RangeWriteBarrierMode_u32::op_or_assign(&raw mut mode, kDoEvacuationSlotRecording);
            }
        }
        match mode.to_u32() {
            0 => {}
            kDoGenerationalOrShared => {
                ForRangeImpl_1_CompressedMaybeObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            kDoMarking => {
                ForRangeImpl_2_CompressedMaybeObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            6 => {
                ForRangeImpl_6_CompressedMaybeObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            3 => {
                ForRangeImpl_3_CompressedMaybeObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            7 => {
                ForRangeImpl_7_CompressedMaybeObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn ForRange_CompressedObjectSlot(
        heap: *mut Heap,
        object: Tagged_HeapObject,
        start_slot: CompressedObjectSlot,
        end_slot: CompressedObjectSlot,
    ) {
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        let source_chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let mut mode = Flags_RangeWriteBarrierMode_u32::new();
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) && !MemoryChunk::InWritableSharedSpace(source_chunk)
        {
            Flags_RangeWriteBarrierMode_u32::op_or_assign(&raw mut mode, kDoGenerationalOrShared);
        }
        if MemoryChunk::IsMarking(source_chunk) {
            Flags_RangeWriteBarrierMode_u32::op_or_assign(&raw mut mode, kDoMarking);
            if !(*source_chunk).ShouldSkipEvacuationSlotRecording() {
                Flags_RangeWriteBarrierMode_u32::op_or_assign(&raw mut mode, kDoEvacuationSlotRecording);
            }
        }
        match mode.to_u32() {
            0 => {}
            kDoGenerationalOrShared => {
                ForRangeImpl_1_CompressedObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            kDoMarking => {
                ForRangeImpl_2_CompressedObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            6 => {
                ForRangeImpl_6_CompressedObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            3 => {
                ForRangeImpl_3_CompressedObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            7 => {
                ForRangeImpl_7_CompressedObjectSlot(heap, source_chunk, object, start_slot, end_slot);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl WriteBarrierModeScope {
    pub unsafe fn ctor(this: *mut Self, mode: WriteBarrierMode) {
        (*this).object_ = Tagged_HeapObject::new();
        (*this).mode_ = optional_WriteBarrierMode::new_WriteBarrierMode_ref_0(mode);
    }

    pub unsafe fn ctor_Tagged_HeapObject(this: *mut Self, object: Tagged_HeapObject, mode: WriteBarrierMode) {
        (*this).object_ = object;
        (*this).mode_ = optional_WriteBarrierMode::new_WriteBarrierMode_ref_0(mode);
    }

    pub unsafe fn dtor(this: *mut Self) {}
}

// A scoped object that determines the write barrier mode for a given object.
// The mode is only valid for the lifetime of this object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierModeScope {
    pub object_: Tagged_HeapObject,
    pub mode_: optional_WriteBarrierMode,
}

impl rt::Destroy for WriteBarrierModeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteBarrierModeScope) { WriteBarrierModeScope::dtor(this) }
}

impl WriteBarrierModeScope {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> WriteBarrierMode {
        *optional_WriteBarrierMode::op_deref(&raw mut (*this).mode_)
    }
}

// Write barrier interface. It's preferred to use the macros defined in
// `object-macros.h`.
//
// Refer to the `ForFoo()` versions which will dispatch to all relevant barriers
// instead of emiting marking, compaction, generational, and shared barriers
// separately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier {
    pub _empty: u8,
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn IsSkipWriteBarrierMode(mode: WriteBarrierMode) -> bool {
        mode as i32 <= UNSAFE_SKIP_WRITE_BARRIER as i32
    }
}
