// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_exception::exception_context;
use crate::include::v8_internal::{ExternalPointerTag, kNullAddress};
use crate::include::v8_local_handle::MaybeLocal_Promise;
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool, kNullMaybe};
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalOneByteStringResource_vtable,
    String__ExternalStringResource, String__ExternalStringResourceBase, String__ExternalStringResourceBase_vtable,
    String__ExternalStringResource_vtable,
};
use crate::include::v8_promise::promise_hook_type;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, make_shared_WasmDispatchTableData_0, shared_ptr_WasmWrapperHandle,
};
use crate::lib::string_view::string_view;
use crate::src::base::atomicops::{Relaxed_Load_i16, Relaxed_Memcpy, Relaxed_Store_i16};
use crate::src::base::bit_field::{
    BitField_Promise_1_1, BitField_Suspend_0_1, BitField_bool_0_1, BitField_bool_0_1_u8, BitField_bool_22_1,
    BitField_bool_27_1, BitField_i32_0_10, BitField_i32_29_3, BitField_u32_2_30,
};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, CmpNEImpl_usize_i32, FatalNoSecurityImpact, V8_Fatal,
};
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::{
    AdaptArguments, ClearFreedMemoryMode, HasGuardRegions, InitializedFlag, JSDispatchHandle, PerformHeapLimitCheck,
    ResizableFlag, SafeHeapObjectSize, SharedFlag,
};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::unique_array::{UniqueArray_u16, UniqueArray_u8};
use crate::src::base::vector::{
    OneByteVector_usize, StaticOneByteVector_1, StaticOneByteVector_12, StaticOneByteVector_13, StaticOneByteVector_14,
    StaticOneByteVector_16, StaticOneByteVector_18, StaticOneByteVector_19, StaticOneByteVector_21,
    StaticOneByteVector_22, StaticOneByteVector_23, StaticOneByteVector_24, StaticOneByteVector_25,
    StaticOneByteVector_26, StaticOneByteVector_27, StaticOneByteVector_29, StaticOneByteVector_33,
    StaticOneByteVector_34, StaticOneByteVector_36, StaticOneByteVector_37, StaticOneByteVector_38,
    StaticOneByteVector_4, StaticOneByteVector_40, StaticOneByteVector_41, StaticOneByteVector_42,
    StaticOneByteVector_43, StaticOneByteVector_44, StaticOneByteVector_45, StaticOneByteVector_46,
    StaticOneByteVector_49, StaticOneByteVector_50, StaticOneByteVector_55, StaticOneByteVector_57,
    StaticOneByteVector_6, StaticOneByteVector_61, StaticOneByteVector_7, StaticOneByteVector_9,
    VectorOf_DirectHandle_Object, Vector_DirectHandle_Object, Vector_WasmValue, Vector_const_DirectHandle_Object,
    Vector_const_u16, Vector_const_u8, Vector_i8,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, ExtendedMapKind, ExternalArrayType, InterceptorKind,
    NewJSObjectType, RelaxedStoreTag, ScriptEventType, StringTransitionStrategy, ToPrimitiveHint,
    USE_DEFAULT_MINIMUM_CAPACITY, WasmCodePointer, allocation_type, concurrency_mode, garbage_collection_reason,
    interceptor_kind, is_strict, kAcquireLoad, kAdapt, kContiguousReadOnlySpaceMask, kDontAdapt, kDontThrow,
    kDoubleAligned, kDoubleUnaligned, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array,
    kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array,
    kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray, kMaxInt,
    kMaxSafeInteger, kRelaxedStore, kReleaseStore, kTaggedAligned, kTaggedSize, kThrowOnError, language_mode,
    new_js_object_type, script_event_type, store_origin, string_transition_strategy, to_primitive_hint,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::flags::{GCFlags, base_Flags_Flag_u32_bca5a};
use crate::src::copies::base::logging::CmpNEImpl_i32_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_BackingStore_43bf7, __Cr_unique_ptr_u16_array_96984, unique_ptr_u8_array,
};
use crate::src::copies::lib::__optional::optional::{
    optional_AllocationType, optional_MessageTemplate, optional_Tagged_NativeContext, optional_cd02,
};
use crate::src::copies::lib::array::{array_u16_13, array_u16_8};
use crate::src::copies::lib::initializer_list::initializer_list_DirectHandle_Object;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation, SKIP_NONE, error_utils_stack_trace_collection};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_0426, DirectHandle_1ba2, DirectHandle_AccessCheckInfo, DirectHandle_AccessorInfo,
    DirectHandle_AliasedArgumentsEntry, DirectHandle_AllocationSite, DirectHandle_ArrayList,
    DirectHandle_BreakPointInfo, DirectHandle_ByteArray, DirectHandle_BytecodeArray, DirectHandle_CallableTask,
    DirectHandle_CallbackTask, DirectHandle_Cell, DirectHandle_ClosureFeedbackCellArray, DirectHandle_Code,
    DirectHandle_Context, DirectHandle_ContextCell, DirectHandle_CppGCManagedBase, DirectHandle_DescriptorArray,
    DirectHandle_DictionaryTemplateInfo, DirectHandle_EmbedderDataArray, DirectHandle_EnumCache,
    DirectHandle_ErrorStackData, DirectHandle_ExtendedMap, DirectHandle_FeedbackCell, DirectHandle_FixedArray,
    DirectHandle_FixedArrayBase, DirectHandle_FixedInt32Array, DirectHandle_FixedUInt32Array,
    DirectHandle_ForInEnumeratorHolder, DirectHandle_Foreign, DirectHandle_FunctionTemplateInfo,
    DirectHandle_HeapObject, DirectHandle_Hole, DirectHandle_InterceptorInfo, DirectHandle_InternalizedString,
    DirectHandle_InterpreterData, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSArrayBuffer,
    DirectHandle_JSAsyncDisposableStack, DirectHandle_JSAsyncFromSyncIterator, DirectHandle_JSBoundFunction,
    DirectHandle_JSDeferredModuleNamespace, DirectHandle_JSDisposableStackBase, DirectHandle_JSFunction,
    DirectHandle_JSGeneratorObject, DirectHandle_JSGlobalProxy, DirectHandle_JSIteratorResult, DirectHandle_JSMap,
    DirectHandle_JSModuleNamespace, DirectHandle_JSObject, DirectHandle_JSPromise, DirectHandle_JSPrototype,
    DirectHandle_JSReceiver, DirectHandle_JSRegExp, DirectHandle_JSSet, DirectHandle_JSStringIterator,
    DirectHandle_JSSyncDisposableStack, DirectHandle_JSTemporalPlainDate, DirectHandle_JSTemporalPlainMonthDay,
    DirectHandle_JSTemporalPlainTime, DirectHandle_JSTemporalPlainYearMonth, DirectHandle_JSTypedArray,
    DirectHandle_JSUint8ArraySetFromResult, DirectHandle_JSWeakCollection, DirectHandle_JSWrappedFunction,
    DirectHandle_Map, DirectHandle_MegaDomHandler, DirectHandle_Name, DirectHandle_NameDictionary,
    DirectHandle_NativeContext, DirectHandle_Number, DirectHandle_Object, DirectHandle_ObjectBoilerplateDescription,
    DirectHandle_ObjectHashTable, DirectHandle_ObjectTemplateInfo, DirectHandle_OnHeapBasicBlockProfilerData,
    DirectHandle_PodArray_pair_i32_i32, DirectHandle_PromiseCapability, DirectHandle_PromiseResolveThenableJobTask,
    DirectHandle_PropertyArray, DirectHandle_PropertyCell, DirectHandle_PropertyDescriptorObject,
    DirectHandle_PrototypeInfo, DirectHandle_PrototypeSharedClosureInfo, DirectHandle_RegExpData,
    DirectHandle_ScopeInfo, DirectHandle_Script, DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString,
    DirectHandle_SharedFunctionInfo, DirectHandle_Smi, DirectHandle_SourceTextModule,
    DirectHandle_SourceTextModuleInfo, DirectHandle_StackFrameInfo, DirectHandle_StackTraceInfo, DirectHandle_String_,
    DirectHandle_SwissNameDictionary, DirectHandle_Symbol, DirectHandle_TransitionArray, DirectHandle_TrustedByteArray,
    DirectHandle_TrustedFixedArray, DirectHandle_TrustedObject, DirectHandle_Tuple2, DirectHandle_TurbofanType,
    DirectHandle_Union_SharedFunctionInfo_Script, DirectHandle_Union_Smi_JSFunction, DirectHandle_WasmArray,
    DirectHandle_WasmCapiFunctionData, DirectHandle_WasmContinuationObject, DirectHandle_WasmDispatchTable,
    DirectHandle_WasmDispatchTableForImports, DirectHandle_WasmExportedFunctionData, DirectHandle_WasmFastApiCallData,
    DirectHandle_WasmFuncRef, DirectHandle_WasmImportData, DirectHandle_WasmInternalFunction,
    DirectHandle_WasmResumeData, DirectHandle_WasmStackObject, DirectHandle_WasmStruct,
    DirectHandle_WasmSuspenderObject, DirectHandle_WasmTrustedInstanceData, DirectHandle_WasmTypeInfo,
    DirectHandle_WeakArrayList, DirectHandle_WeakFixedArray, DirectHandle_f31b, HandleScope, Handle_30dd,
    Handle_AccessorInfo, Handle_AllocationSite, Handle_ArrayList, Handle_Boolean, Handle_BreakPoint,
    Handle_CallSiteInfo, Handle_Cell, Handle_Code, Handle_Context, Handle_CppGCManagedBase,
    Handle_CppHeapExternalObject, Handle_DebugInfo, Handle_DebugScriptScopeInfo, Handle_DeoptimizationData,
    Handle_DoubleStringCache, Handle_ExternalTwoByteString, Handle_FeedbackVector, Handle_FixedArray,
    Handle_FixedDoubleArray, Handle_Foreign, Handle_FunctionTemplateInfo, Handle_HashSeedWrapper, Handle_HeapNumber,
    Handle_HeapObject, Handle_InstructionStream, Handle_InternalizedString, Handle_JSAny, Handle_JSArray,
    Handle_JSArrayBuffer, Handle_JSArrayBufferView, Handle_JSDataViewOrRabGsabDataView, Handle_JSFunction,
    Handle_JSGlobalObject, Handle_JSGlobalProxy, Handle_JSMessageObject, Handle_JSObject, Handle_JSPromise,
    Handle_JSProxy, Handle_JSReceiver, Handle_JSTypedArray, Handle_JSWeakMap, Handle_LoadHandler, Handle_Map,
    Handle_Name, Handle_NativeContext, Handle_Null, Handle_Number, Handle_Object, Handle_OnHeapBasicBlockProfilerData,
    Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_PropertyArray, Handle_PropertyCell,
    Handle_ProtectedFixedArray, Handle_ProtectedWeakFixedArray, Handle_RegisteredSymbolTable, Handle_Script,
    Handle_ScriptContextTable, Handle_SeqOneByteString, Handle_SeqTwoByteString, Handle_SharedFunctionInfo,
    Handle_SmallOrderedHashMap, Handle_SmallOrderedHashSet, Handle_SmallOrderedNameDictionary, Handle_Smi,
    Handle_SmiStringCache, Handle_StackTraceInfo, Handle_StoreHandler, Handle_String_, Handle_Symbol,
    Handle_SyntheticModule, Handle_TrustedByteArray, Handle_TrustedFixedArray, Handle_TrustedForeign,
    Handle_TrustedWeakFixedArray, Handle_TurbofanBitsetType, Handle_TurbofanHeapConstantType,
    Handle_TurbofanOtherNumberConstantType, Handle_TurbofanRangeType, Handle_TurbofanUnionType,
    Handle_TurboshaftFloat64RangeType, Handle_TurboshaftFloat64SetType, Handle_TurboshaftWord32RangeType,
    Handle_TurboshaftWord32SetType, Handle_TurboshaftWord64RangeType, Handle_TurboshaftWord64SetType,
    Handle_WasmCustomMap, Handle_WasmDispatchTable, Handle_WasmStruct, Handle_WeakArrayList, Handle_WeakFixedArray,
    UncheckedCast_ExtendedMap_Map, direct_handle_AccessorInfo, direct_handle_AtomRegExpData,
    direct_handle_BytecodeArray, direct_handle_Code, direct_handle_Context, direct_handle_ContextCell,
    direct_handle_DictionaryTemplateInfo, direct_handle_EmbedderDataArray, direct_handle_FixedArray,
    direct_handle_FunctionTemplateInfo, direct_handle_InterceptorInfo, direct_handle_InternalizedString,
    direct_handle_InterpreterData, direct_handle_IrRegExpData, direct_handle_Map, direct_handle_MegaDomHandler,
    direct_handle_ObjectTemplateInfo, direct_handle_PropertyArray,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140, direct_handle_Smi,
    direct_handle_SourceTextModule, direct_handle_String_, direct_handle_SwissNameDictionary, direct_handle_Symbol,
    direct_handle_WasmArray, direct_handle_WasmCapiFunctionData, direct_handle_WasmDispatchTable,
    direct_handle_WasmDispatchTableForImports, direct_handle_WasmExportedFunctionData,
    direct_handle_WasmFastApiCallData, direct_handle_WasmImportData, direct_handle_WasmResumeData,
    direct_handle_WasmStruct, direct_handle_WasmSuspenderObject, direct_handle_WasmTrustedInstanceData,
    direct_handle_WasmTypeInfo, handle_ByteArray, handle_Context, handle_CppGCManagedBase,
    handle_CppHeapExternalObject, handle_DebugInfo, handle_FeedbackVector, handle_FixedArray, handle_FixedDoubleArray,
    handle_Foreign, handle_HashSeedWrapper, handle_InstructionStream, handle_JSFunction, handle_JSMessageObject,
    handle_JSObject, handle_JSProxy, handle_LoadHandler, handle_Map, handle_NameDictionary, handle_NativeContext,
    handle_PropertyArray, handle_PropertyCell, handle_SlicedString, handle_StoreHandler, handle_Symbol,
    handle_SyntheticModule, handle_TrustedFixedArray, handle_TrustedForeign, handle_WasmCustomMap, handle_WasmStruct,
    handle_WeakArrayList, handle_WeakFixedArray, indirect_handle_BreakPoint, indirect_handle_CallSiteInfo,
    indirect_handle_Cell, indirect_handle_DebugScriptScopeInfo, indirect_handle_InternalizedString_Isolate_ptr,
    indirect_handle_Script, indirect_handle_StackTraceInfo_Isolate_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_Code, MaybeDirectHandle_FeedbackCell,
    MaybeDirectHandle_HeapObject, MaybeDirectHandle_JSBoundFunction, MaybeDirectHandle_JSFunction,
    MaybeDirectHandle_Map, MaybeDirectHandle_String_, MaybeDirectHandle_WasmTrustedInstanceData, MaybeHandle_3b26,
    MaybeHandle_Code, MaybeHandle_DeoptimizationData, MaybeHandle_FixedArray, MaybeHandle_InstructionStream,
    MaybeHandle_JSArrayBuffer, MaybeHandle_Object, MaybeHandle_SeqOneByteString, MaybeHandle_SeqTwoByteString,
    MaybeHandle_String_, MaybeHandle_TrustedByteArray, MaybeObjectDirectHandle, kNullMaybeHandle,
};
use crate::src::heap::allocation_result::{AllocationOrigin, allocation_origin};
use crate::src::heap::factory_base::{
    FactoryBase_Factory, FactoryBase_LocalFactory, NewCodeOptions, NumberCacheMode, number_cache_mode,
};
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::{AccessorInfo, AccessorInfo_Flags, InterceptorInfo, InterceptorInfo_Flags};
use crate::src::objects::backing_store::{BackingStore, wasm_memory_flag};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{
    Cast_027d, Cast_02a1, Cast_0509, Cast_0e12, Cast_26ba, Cast_2cdb, Cast_2f62, Cast_3233, Cast_349e, Cast_48e5,
    Cast_4eeb, Cast_5651, Cast_5bac, Cast_5d28, Cast_5d6e, Cast_67cc, Cast_685a, Cast_6ecd, Cast_74b7, Cast_75e0,
    Cast_7749, Cast_795e, Cast_8078, Cast_947c, Cast_9977, Cast_9cb8, Cast_9e0e, Cast_AccessorInfo_HeapObject_Tagged,
    Cast_AllocationSite_HeapObject_Tagged, Cast_ContextCell_HeapObject_Tagged, Cast_Context_HeapObject_Tagged,
    Cast_CppGCManagedBase_6f1c, Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedArray_HeapObject_Tagged,
    Cast_FixedArray_Object_Tagged, Cast_FixedDoubleArray_19de, Cast_FixedDoubleArray_e8c4, Cast_FixedDoubleArray_f578,
    Cast_Foreign_HeapObject_Tagged, Cast_HashSeedWrapper_4279, Cast_HeapObject_1098, Cast_HeapObject_Undefined_Handle,
    Cast_InterceptorInfo_77c6, Cast_JSArrayBuffer_JSObject_Handle, Cast_JSArray_JSObject_Handle,
    Cast_JSArray_JSObject_Tagged, Cast_JSBoundFunction_JSObject_Handle, Cast_JSCallable_JSReceiver_Tagged,
    Cast_JSCallable_Object_Tagged, Cast_JSExternalObject_JSObject_Handle, Cast_JSFunction_HeapObject_Tagged,
    Cast_JSGlobalObject_HeapObject_Tagged, Cast_JSGlobalProxy_JSObject_Handle, Cast_JSIteratorResult_JSObject_Handle,
    Cast_JSMap_JSObject_Handle, Cast_JSMessageObject_d48e, Cast_JSObject_HeapObject_Tagged,
    Cast_JSPromise_JSObject_Handle, Cast_JSProxy_HeapObject_Tagged, Cast_JSSet_JSObject_Handle,
    Cast_JSStringIterator_JSObject_Handle, Cast_JSTypedArray_838a, Cast_JSWeakMap_JSObject_Tagged,
    Cast_LoadHandler_HeapObject_Tagged, Cast_Map_HeapObject_Tagged, Cast_Map_Object_Tagged,
    Cast_MegaDomHandler_HeapObject_Tagged, Cast_NativeContext_Context_Tagged, Cast_PropertyArray_HeapObject_Tagged,
    Cast_PropertyCell_HeapObject_Tagged, Cast_SlicedString_7838, Cast_SlicedString_HeapObject_Tagged,
    Cast_SourceTextModule_4c08, Cast_StoreHandler_HeapObject_Tagged, Cast_String__Name_DirectHandle,
    Cast_String__Name_Handle, Cast_Symbol_HeapObject_Tagged, Cast_SyntheticModule_995f,
    Cast_ThinString_String__DirectHandle, Cast_TransitionArray_3cd3, Cast_WasmArray_HeapObject_Tagged,
    Cast_WasmCustomMap_HeapObject_Tagged, Cast_WasmResumeData_HeapObject_Tagged, Cast_WasmStackObject_5782,
    Cast_WasmStruct_HeapObject_Tagged, Cast_WasmTypeInfo_HeapObject_Tagged, Cast_WeakArrayList_HeapObject_Tagged,
    Cast_WeakFixedArray_HeapObject_Tagged, Cast_WeakFixedArray_Object_Tagged, Cast_a416, Cast_a7d1, Cast_b1b3,
    Cast_b645, Cast_b925, Cast_b942, Cast_bc27, Cast_c0f2, Cast_d3e4, Cast_dd32, Cast_e211, Cast_e832, Cast_ee0f,
    Cast_f852, Cast_fa2f, Cast_fa34, Cast_ff84, TrustedCast_0b97, TrustedCast_1b07, TrustedCast_42fe, TrustedCast_6af8,
    TrustedCast_AtomRegExpData_HeapObject_Tagged, TrustedCast_BytecodeArray_HeapObject_Tagged,
    TrustedCast_DebugInfo_HeapObject_Tagged, TrustedCast_InterpreterData_6810,
    TrustedCast_IrRegExpData_HeapObject_Tagged, TrustedCast_TrustedForeign_HeapObject_Tagged,
    TrustedCast_WasmImportData_HeapObject_Tagged, TrustedCast_b60e, TrustedCast_e47e, UncheckedCast_065e,
    UncheckedCast_487d, UncheckedCast_5019, UncheckedCast_61b5,
    UncheckedCast_WasmDispatchTable_HeapObject_Tagged_HeapObject, UncheckedCast_b790,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::debug_objects::{DebugInfo, DebugInfo_DebuggerHints, DebugInfo_Flags};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseNameDictionary_GlobalDictionary_1cb1, NameDictionary};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS,
    FLOAT64_ELEMENTS, GetHoleyElementsKind, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsDoubleElementsKind,
    IsRabGsabTypedArrayElementsKind, PACKED_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND, UINT16_ELEMENTS,
    UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::feedback_cell::{FeedbackCell, FeedbackCell_ClosureCountTransition};
use crate::src::objects::feedback_vector::{FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakArrayList_c721,
    TaggedArrayBase_WeakFixedArray_MaybeObject, TaggedArrayBase_bb52, WeakArrayList,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    FixedDoubleArray, PrimitiveArrayBase_ByteArray_u8, PrimitiveArrayBase_FixedDoubleArray_f64,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::{
    FunctionKind, IsAsyncGeneratorFunction, IsModuleWithTopLevelAwait, IsResumableFunction, function_kind,
};
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::HashTable_ObjectHashTable_132a;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsInternalizedString_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject,
    IsString_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    EXTERNAL_ONE_BYTE_STRING_TYPE, EXTERNAL_TWO_BYTE_STRING_TYPE, InstanceType, IsInternalizedString,
    IsJSApiObject_InstanceType, IsJSObject_InstanceType, IsJSReceiver_InstanceType, IsOneByteString,
    IsSharedString_InstanceType, JS_ARRAY_TYPE, JS_CLASS_CONSTRUCTOR_TYPE, JS_ERROR_TYPE, JS_FUNCTION_TYPE,
    JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE, JS_GLOBAL_PROXY_TYPE, JS_OBJECT_TYPE, JS_REG_EXP_TYPE,
    JS_SPECIAL_API_OBJECT_TYPE, MAP_TYPE, NATIVE_CONTEXT_TYPE, SEQ_ONE_BYTE_STRING_TYPE, SEQ_TWO_BYTE_STRING_TYPE,
    UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE, UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE, WASM_GLOBAL_OBJECT_TYPE,
    WASM_INSTANCE_OBJECT_TYPE, WASM_MEMORY_OBJECT_TYPE, WASM_MODULE_OBJECT_TYPE, WASM_TABLE_OBJECT_TYPE,
};
use crate::src::objects::instance_type_checker::kNonJsReceiverMapLimit;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::{JSArray, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSArrayBufferView_Bits, JSDataViewOrRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakCollection};
use crate::src::objects::js_disposable_stack::{JSDisposableStackBase, JSDisposableStackBase_Status};
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSAsyncFromSyncIterator, JSExternalObject, JSGlobalObject, JSIteratorResult,
    JSMessageObject, JSObject, JSReceiver, JSStringIterator, JSUint8ArraySetFromResult,
};
use crate::src::objects::js_promise::{JSPromise, JSPromise_Flags};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, IrRegExpData_Bits, JSRegExp, RegExpData, RegExpDataWrapper, reg_exp_data_type,
};
use crate::src::objects::managed::{CppGCManagedBase, TrustedManaged_WasmDispatchTableData};
use crate::src::objects::map::{ExtendedMap, ExtendedMapSizeForKind, Map, Map_Bits1, Map_Bits2, Map_Bits3};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{
    IsUniqueName, Name, PrivateSymbolKind, Symbol, Symbol_Flags, name_hash_field_type, private_symbol_kind,
};
use crate::src::objects::objects::{
    IsCallable_Tagged_HeapObject, IsConstructor_Tagged_HeapObject, Object, SKIP_WRITE_BARRIER, SPECIAL_TRANSITION,
    SharedObjectConditionalSafePublishGuard, UPDATE_WRITE_BARRIER, WriteBarrierMode, kVariableSizeSentinel,
};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedHashTable_OrderedHashMap_2, OrderedHashTable_OrderedHashSet_1,
    SmallOrderedHashTable, SmallOrderedHashTableImpl_SmallOrderedHashMap,
    SmallOrderedHashTableImpl_SmallOrderedHashSet, SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
    SmallOrderedNameDictionary,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FROZEN, NONE, PropertyAttributes, PropertyDetails, READ_ONLY, Representation,
    kInvalidEnumCacheSentinel, property_cell_type, property_kind,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{InterpreterData, OnHeapBasicBlockProfilerData, SharedFunctionInfo};
use crate::src::objects::slots::{MemsetTagged_CompressedMaybeObjectSlot, MemsetTagged_CompressedObjectSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModuleInfo, SourceTextModule_Flags};
use crate::src::objects::string::{
    ExternalString, ExternalStringResourceWrapper, SeqOneByteString, SeqOneByteSubStringKey, SeqTwoByteString,
    SeqTwoByteSubStringKey, SharedStringAccessGuardIfNeeded, SlicedString, String_, String__FlatContent, ThinString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    MakeWeak_Map, Tagged_0e25, Tagged_17a2, Tagged_1f9b, Tagged_24bc, Tagged_5473, Tagged_5e7b, Tagged_99d4,
    Tagged_9f24, Tagged_ArrayList, Tagged_ByteArray, Tagged_BytecodeArray, Tagged_Context, Tagged_DescriptorArray,
    Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_HeapObject, Tagged_InstructionStream, Tagged_JSArray,
    Tagged_JSArrayBufferView, Tagged_JSAsyncFromSyncIterator, Tagged_JSBoundFunction, Tagged_JSGlobalProxy,
    Tagged_JSIteratorResult, Tagged_JSObject, Tagged_JSObjectOrUndefined, Tagged_JSPromise, Tagged_JSPrototype,
    Tagged_JSStringIterator, Tagged_JSTypedArray, Tagged_JSUint8ArraySetFromResult, Tagged_Map, Tagged_MaybeObject,
    Tagged_Name, Tagged_Object, Tagged_PropertyArray, Tagged_ReadOnly_Map, Tagged_RegExpData, Tagged_RegExpDataWrapper,
    Tagged_ScopeInfo, Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_String_, Tagged_Symbol, Tagged_TemplateInfo,
    Tagged_TemplateInfoWithProperties, Tagged_TemplateLiteralObject, Tagged_TrustedFixedArray,
    Tagged_Union_ArrayList_Undefined, Tagged_Union_Cell_Undefined, Tagged_Union_CoverageInfo_Undefined,
    Tagged_Union_JSPromise_Undefined, Tagged_Union_JSReceiver_Undefined, Tagged_Union_Null_Weak_Map,
    Tagged_Union_Smi_Cell, Tagged_Union_SourceTextModule_TheHole, Tagged_Union_StackTraceInfo_TheHole,
    Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject, Tagged_Union_WasmCustomMapWrapper_Null,
    Tagged_WasmArray, Tagged_WeakArrayList, Tagged_WeakFixedArray, Tagged_accb,
};
use crate::src::objects::tagged_field::{TaggedField_Object, TaggedMember_Union_String__Undefined};
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateInfo_Flags, ObjectTemplateInfo,
    ObjectTemplateInfo_Flags, TemplateInfo, TemplateInfoWithProperties, TemplateInfo_Flags,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType,
    TurbofanTypeHighBits, TurbofanTypeLowBits, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftFloat64Type, TurboshaftFloatSpecialValues,
    TurboshaftWord32RangeType, TurboshaftWord32SetType, TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, root_index};
use crate::src::sandbox::external_entity_table::ExternalEntityTable_JSDispatchEntry_536870912_Space;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant, utf8_variant};
use crate::src::strings::unicode_decoder::{
    StrictUtf8Decoder, Utf8Decoder, Utf8DecoderBase_StrictUtf8Decoder, Utf8DecoderBase_Utf8Decoder,
    Utf8DecoderBase_Wtf8Decoder, Wtf8Decoder,
};
use crate::src::utils::memcopy::{CopyChars_u16_u16, CopyChars_u16_u8, CopyChars_u8_u8, MemCopy};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::module_instantiate::{
    InitializeElementSegment, Promise, Suspend, kNoPromise, kNoSuspend, kOnlyInternalFunction,
};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ValueType, kWasmBottom, ref_type_kind,
};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_constants::kMinimumSupertypeArraySize;
use crate::src::wasm::wasm_objects::{
    OnResume, WasmArray, WasmCapiFunctionData, WasmContinuationObject, WasmCustomMap, WasmDispatchTable,
    WasmDispatchTableForImports, WasmExportedFunctionData, WasmFastApiCallData, WasmFunctionData, WasmImportData,
    WasmInternalFunction, WasmResumeData, WasmStackObject, WasmStruct, WasmSuspenderObject, WasmTrustedInstanceData,
    WasmTrustedInstanceData_kProtectedFieldOffsets, WasmTrustedInstanceData_kTaggedFieldOffsets, WasmTypeInfo,
    on_resume,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone_containers::ZoneVector_u16;
use rt::offset_of;

impl Factory {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        Handle_RegisteredSymbolTable::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kApiPrivateSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        Handle_RegisteredSymbolTable::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kApiSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArgumentsIteratorAccessor,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayBufferDetachingProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayBufferMutableProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncArrayLikeOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncArrayLikeOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncIterableOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncIterableOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArraySpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncDisposableStackOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncDisposableStackOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncDisposeFromSyncDisposeSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncFunctionAwaitRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncFunctionAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorAwaitRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorReturnResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncIteratorValueUnwrapSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Handle_ArrayList {
        Handle_ArrayList::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBasicBlockProfilingData,
        ))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBoundFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBoundFunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBuiltinsConstantsTable,
        ))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Handle_Object {
        Handle_Object::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kCachedBigIntDivisor,
        ))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kConstructStubCreateDeoptPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kConstructStubInvokeDeoptPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Handle_HeapObject {
        Handle_HeapObject::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kCurrentMicrotask,
        ))
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDeoptPCOffsetAfterAdaptShadowStack,
        ))
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Handle_WeakArrayList {
        Handle_WeakArrayList::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDetachedContexts,
        ))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Handle_DoubleStringCache {
        Handle_DoubleStringCache::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDoubleStringCache,
        ))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Handle_ProtectedFixedArray {
        Handle_ProtectedFixedArray::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyProtectedFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Handle_ProtectedWeakFixedArray {
        Handle_ProtectedWeakFixedArray::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyProtectedWeakFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Handle_Script {
        Handle_Script::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyScript,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Handle_TrustedByteArray {
        Handle_TrustedByteArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyTrustedByteArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Handle_TrustedFixedArray {
        Handle_TrustedFixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyTrustedFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Handle_TrustedWeakFixedArray {
        Handle_TrustedWeakFixedArray::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyTrustedWeakFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Handle_WasmDispatchTable {
        Handle_WasmDispatchTable::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyWasmDispatchTable,
        ))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Handle_FunctionTemplateInfo {
        Handle_FunctionTemplateInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kErrorStackGetterSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Handle_FunctionTemplateInfo {
        Handle_FunctionTemplateInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kErrorStackSetterSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Handle_Object {
        Handle_Object::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFeedbackVectorsForProfilingTools,
        ))
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionPrototypeAccessor,
        ))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Handle_Object {
        Handle_Object::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionsMarkedForDisabledEagerInlining,
        ))
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Handle_Object {
        Handle_Object::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionsMarkedForManualOptimization,
        ))
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kInterpreterEntryReturnPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kIsConcatSpreadableProtector,
        ))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Handle_ProtectedWeakFixedArray {
        Handle_ProtectedWeakFixedArray::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kJSToWasmWrappers,
        ))
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kLastDebuggingId,
        ))
    }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kLastScriptId,
        ))
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kLastStackTraceId,
        ))
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kInstantiateLazyClosureAccessor,
        ))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Handle_HeapObject {
        Handle_HeapObject::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDebugLocalsBlockListCache,
        ))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMapIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMaterializedObjects,
        ))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMegaDOMProtector,
        ))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Handle_ArrayList {
        Handle_ArrayList::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMessageListeners,
        ))
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kModuleNamespaceEntryAccessor,
        ))
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Handle_Object {
        Handle_Object::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNextCachedBigIntDivisor,
        ))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNextTemplateSerialNumber,
        ))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoDateTimeConfigurationChangeProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoElementsProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoProfilingProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoUndetectableObjectsProtector,
        ))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNumberStringNotRegexpLikeProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAllResolveElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAllSettledRejectElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAllSettledResolveElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAnyRejectElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseCapabilityDefaultRejectSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseCapabilityDefaultResolveSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseCatchFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseGetCapabilitiesExecutorSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseHookProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseResolveProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseSpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseThenFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseThenProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseThrowerFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseValueThunkFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kProxyRevokeSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        Handle_RegisteredSymbolTable::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPublicSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpMatchGlobalAtomCache,
        ))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpMultipleCache,
        ))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpSpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpSplitCache,
        ))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Handle_WeakArrayList {
        Handle_WeakArrayList::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kScriptList,
        ))
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSerializedGlobalProxySizes,
        ))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Handle_HeapObject {
        Handle_HeapObject::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSerializedObjects,
        ))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSetIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kShadowRealmImportValueFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Handle_WeakArrayList {
        Handle_WeakArrayList::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSharedWasmMemories,
        ))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Handle_SmiStringCache {
        Handle_SmiStringCache::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSmiStringCache,
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSourceTextModuleExecuteAsyncModuleFulfilledSFI,
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSourceTextModuleExecuteAsyncModuleRejectedSFI,
        ))
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringLengthProtector,
        ))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringSplitCache,
        ))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringWrapperToPrimitiveProtector,
        ))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kTypedArraySpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kValueUnavailableAccessor,
        ))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Handle_WeakFixedArray {
        Handle_WeakFixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWasmCanonicalRtts,
        ))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Handle_WeakFixedArray {
        Handle_WeakFixedArray::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWasmSharedCanonicalRtts,
        ))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Handle_HeapObject {
        Handle_HeapObject::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWeakRefsKeepDuringJob,
        ))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWrappedFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWrappedFunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_SeqOneByteString(
        this: *mut Self,
        string: Handle_SeqOneByteString,
    ) -> Handle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return Handle_String_::new_SeqOneByteString(string);
        }
        Handle_String_::new_InternalizedString(indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle_String_::new_SeqOneByteString(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_SeqTwoByteString(
        this: *mut Self,
        string: Handle_SeqTwoByteString,
    ) -> Handle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return Handle_String_::new_SeqTwoByteString(string);
        }
        Handle_String_::new_InternalizedString(indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle_String_::new_SeqTwoByteString(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_String_(this: *mut Self, string: Handle_String_) -> Handle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return string;
        }
        Handle_String_::new_InternalizedString(indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle_String_::new_String_(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeName_Name(this: *mut Self, name: Handle_Name) -> Handle_Name {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if IsUniqueName(name.op_deref()) {
            return name;
        }
        Handle_Name::new_InternalizedString(indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle_String_::new_String_(Cast_String__Name_Handle(name, SourceLocation::CurrentIfDebug())),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_String__DirectHandle_String_(
        this: *mut Self,
        string: DirectHandle_String_,
    ) -> DirectHandle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return string;
        }
        DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            string,
        ))
    }

    #[inline]
    pub unsafe fn InternalizeName_Name_DirectHandle_Name(
        this: *mut Self,
        name: DirectHandle_Name,
    ) -> DirectHandle_Name {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if IsUniqueName(name.op_deref()) {
            return name;
        }
        DirectHandle_Name::new_InternalizedString_DirectHandle_InternalizedString(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            Cast_String__Name_DirectHandle(name, SourceLocation::CurrentIfDebug()),
        ))
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_12(
        this: *mut Self,
        str_: *const [i8; 12],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_12(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_13(
        this: *mut Self,
        str_: *const [i8; 13],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_13(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_14(
        this: *mut Self,
        str_: *const [i8; 14],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_14(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_16(
        this: *mut Self,
        str_: *const [i8; 16],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_16(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_18(
        this: *mut Self,
        str_: *const [i8; 18],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_18(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_19(
        this: *mut Self,
        str_: *const [i8; 19],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_19(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_1(
        this: *mut Self,
        str_: *const [i8; 1],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_1(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_21(
        this: *mut Self,
        str_: *const [i8; 21],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_21(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_22(
        this: *mut Self,
        str_: *const [i8; 22],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_22(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_23(
        this: *mut Self,
        str_: *const [i8; 23],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_23(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_24(
        this: *mut Self,
        str_: *const [i8; 24],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_24(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_25(
        this: *mut Self,
        str_: *const [i8; 25],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_25(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_26(
        this: *mut Self,
        str_: *const [i8; 26],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_26(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_27(
        this: *mut Self,
        str_: *const [i8; 27],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_27(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_29(
        this: *mut Self,
        str_: *const [i8; 29],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_29(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_33(
        this: *mut Self,
        str_: *const [i8; 33],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_33(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_34(
        this: *mut Self,
        str_: *const [i8; 34],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_34(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_36(
        this: *mut Self,
        str_: *const [i8; 36],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_36(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_37(
        this: *mut Self,
        str_: *const [i8; 37],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_37(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_38(
        this: *mut Self,
        str_: *const [i8; 38],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_38(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_40(
        this: *mut Self,
        str_: *const [i8; 40],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_40(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_41(
        this: *mut Self,
        str_: *const [i8; 41],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_41(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_42(
        this: *mut Self,
        str_: *const [i8; 42],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_42(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_43(
        this: *mut Self,
        str_: *const [i8; 43],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_43(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_44(
        this: *mut Self,
        str_: *const [i8; 44],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_44(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_45(
        this: *mut Self,
        str_: *const [i8; 45],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_45(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_46(
        this: *mut Self,
        str_: *const [i8; 46],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_46(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_49(
        this: *mut Self,
        str_: *const [i8; 49],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_49(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_4(
        this: *mut Self,
        str_: *const [i8; 4],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_4(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_50(
        this: *mut Self,
        str_: *const [i8; 50],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_50(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_55(
        this: *mut Self,
        str_: *const [i8; 55],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_55(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_57(
        this: *mut Self,
        str_: *const [i8; 57],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_57(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_61(
        this: *mut Self,
        str_: *const [i8; 61],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_61(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_6(
        this: *mut Self,
        str_: *const [i8; 6],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_6(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_7(
        this: *mut Self,
        str_: *const [i8; 7],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_7(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_9(
        this: *mut Self,
        str_: *const [i8; 9],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_9(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewSubString_String__DirectHandle(
        this: *mut Self,
        str_: DirectHandle_String_,
        begin: u32,
        end: u32,
    ) -> DirectHandle_String_ {
        if begin == 0 && end == String_::length(str_.op_arrow().op_arrow().op_arrow()) {
            return str_;
        }
        DirectHandle_String_::new_String_(Self::NewProperSubString(this, str_, begin, end))
    }

    #[inline]
    pub unsafe fn NewSubString_String__Handle(
        this: *mut Self,
        str_: Handle_String_,
        begin: u32,
        end: u32,
    ) -> Handle_String_ {
        if begin == 0 && end == String_::length(str_.op_arrow().op_arrow()) {
            return str_;
        }
        Self::NewProperSubString(this, DirectHandle_String_::new_String_(str_), begin, end)
    }

    #[inline]
    pub unsafe fn NewJSArrayWithElements(
        this: *mut Self,
        elements: DirectHandle_FixedArrayBase,
        elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle_JSArray {
        Self::NewJSArrayWithElements_u32(
            this,
            elements,
            elements_kind,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                elements.op_arrow().op_arrow().op_arrow(),
            )),
            allocation,
        )
    }

    #[inline]
    pub unsafe fn NewFastOrSlowJSObjectFromMap_i32(
        this: *mut Self,
        map: DirectHandle_Map,
        number_of_slow_properties: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle_AllocationSite,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_JSObject {
        let js_object: Handle_JSObject = if Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()) {
            Self::NewSlowJSObjectFromMap_i32(
                this,
                map,
                number_of_slow_properties,
                allocation,
                allocation_site,
                new_js_object_type,
            )
        } else {
            Self::NewJSObjectFromMap(this, map, allocation, allocation_site, new_js_object_type)
        };
        js_object
    }

    #[inline]
    pub unsafe fn NewFastOrSlowJSObjectFromMap(this: *mut Self, map: DirectHandle_Map) -> Handle_JSObject {
        Self::NewFastOrSlowJSObjectFromMap_i32(
            this,
            map,
            NameDictionary::kInitialCapacity,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    pub unsafe fn NewForeign_79(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_79(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_78(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_78(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_80(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_80(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_81(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_81(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_88(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_88(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_95(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_95(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_92(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_92(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_89(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_89(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_90(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_90(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_94(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_94(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_93(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_93(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_91(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_91(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_85(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_85(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_84(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_84(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_83(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_83(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_82(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_82(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    pub unsafe fn NewForeign_87(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_87(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn read_only_roots(this: *const Self) -> ReadOnlyRoots {
        ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this))
    }

    #[inline(always)]
    pub unsafe fn allocator(this: *const Self) -> *mut HeapAllocator {
        Heap::allocator(Isolate::heap(Self::isolate(this)))
    }
}

impl Factory_CodeBuilder {
    #[inline]
    pub unsafe fn set_empty_source_position_table(this: *mut Self) -> *mut Self {
        Self::set_source_position_table(this, Factory::empty_trusted_byte_array(Isolate::factory((*this).isolate_)))
    }

    #[inline]
    pub unsafe fn set_interpreter_data(this: *mut Self, interpreter_data: Handle_30dd) -> *mut Self {
        (*this).interpreter_data_ = MaybeHandle_3b26::new_a47d(interpreter_data);
        this
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, desc: *const CodeDesc, kind: CodeKind) {
        (*this).isolate_ = isolate;
        (*this).local_isolate_ = Isolate::main_thread_local_isolate((*this).isolate_);
        (*this).code_desc_ = desc;
        (*this).kind_ = kind;
        (*this).self_reference_ = MaybeHandle_Object::new();
        (*this).builtin_ = builtin::NoBuiltinId;
        (*this).inlined_bytecode_size_ = 0;
        (*this).osr_offset_ = BytecodeOffset::None_();
        (*this).bytecode_offset_table_ = MaybeHandle_TrustedByteArray::new();
        (*this).source_position_table_ = MaybeHandle_TrustedByteArray::new();
        (*this).deoptimization_data_ = MaybeHandle_DeoptimizationData::new();
        (*this).interpreter_data_ = MaybeHandle_3b26::new();
        (*this).profiler_data_ = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).is_context_specialized_ = false;
        (*this).is_turbofanned_ = false;
        (*this).stack_slots_ = 0;
        (*this).parameter_count_ = 0;
    }

    pub unsafe fn ctor_LocalIsolate_ptr(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        desc: *const CodeDesc,
        kind: CodeKind,
    ) {
        (*this).isolate_ = LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate);
        (*this).local_isolate_ = local_isolate;
        (*this).code_desc_ = desc;
        (*this).kind_ = kind;
        (*this).self_reference_ = MaybeHandle_Object::new();
        (*this).builtin_ = builtin::NoBuiltinId;
        (*this).inlined_bytecode_size_ = 0;
        (*this).osr_offset_ = BytecodeOffset::None_();
        (*this).bytecode_offset_table_ = MaybeHandle_TrustedByteArray::new();
        (*this).source_position_table_ = MaybeHandle_TrustedByteArray::new();
        (*this).deoptimization_data_ = MaybeHandle_DeoptimizationData::new();
        (*this).interpreter_data_ = MaybeHandle_3b26::new();
        (*this).profiler_data_ = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).is_context_specialized_ = false;
        (*this).is_turbofanned_ = false;
        (*this).stack_slots_ = 0;
        (*this).parameter_count_ = 0;
    }

    pub unsafe fn NewTrustedByteArray(this: *mut Self, length: u32) -> DirectHandle_TrustedByteArray {
        DirectHandle_TrustedByteArray::new_TrustedByteArray(FactoryBase_LocalFactory::NewTrustedByteArray(
            LocalIsolate::factory((*this).local_isolate_) as *mut FactoryBase_LocalFactory,
            length,
            allocation_type::kTrusted,
        ))
    }

    pub unsafe fn NewCode(this: *mut Self, options: *const NewCodeOptions) -> Handle_Code {
        FactoryBase_LocalFactory::NewCode(
            LocalIsolate::factory((*this).local_isolate_) as *mut FactoryBase_LocalFactory,
            options,
        )
    }

    pub unsafe fn BuildInternal(this: *mut Self, retry_allocation_or_fail: bool) -> MaybeHandle_Code {
        let reloc_info = Self::NewTrustedByteArray(this, (*(*this).code_desc_).reloc_size as u32);
        // Basic block profiling data for builtins is stored in the JS heap rather
        // than in separately-allocated C++ objects. Allocate that data now if
        // appropriate.
        let mut on_heap_profiler_data = DirectHandle_OnHeapBasicBlockProfilerData::new();
        if !(*this).profiler_data_.is_null() && Isolate::IsGeneratingEmbeddedBuiltins((*this).isolate_) {
            on_heap_profiler_data = BasicBlockProfilerData::CopyToJSHeap((*this).profiler_data_, (*this).isolate_);
            // Add the on-heap data to a global list, which keeps it alive and allows
            // iteration.
            let list = DirectHandle_ArrayList::new_Tagged_ArrayList(
                Heap::basic_block_profiling_data(Isolate::heap((*this).isolate_)),
                (*this).isolate_,
            );
            let new_list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
                (*this).isolate_,
                list,
                DirectHandle_Object::new_OnHeapBasicBlockProfilerData(on_heap_profiler_data),
                allocation_type::kOld,
            );
            Heap::SetBasicBlockProfilingData(Isolate::heap((*this).isolate_), new_list);
        }
        let istream_allocation = Self::AllocateUninitializedInstructionStream(this, retry_allocation_or_fail);
        if istream_allocation.is_null() {
            return MaybeHandle_Code::new();
        }
        let mut istream = Handle_InstructionStream::new();
        // The InstructionStream object has not been fully initialized yet. We
        // rely on the fact that no allocation will happen from this point on.
        let raw_istream = InstructionStream::Initialize(
            istream_allocation,
            Tagged_Map::new_ReadOnly_Map(
                ReadOnlyRoots::new_LocalIsolate_ptr((*this).local_isolate_).instruction_stream_map(),
            ),
            CodeDesc::body_size((*this).code_desc_) as u32,
            (*(*this).code_desc_).constant_pool_offset,
            reloc_info.op_deref(),
        );
        istream = handle_InstructionStream(raw_istream, (*this).local_isolate_);
        let mut code = Handle_Code::new();
        let new_code_options = NewCodeOptions {
            kind: (*this).kind_,
            builtin: (*this).builtin_,
            is_context_specialized: (*this).is_context_specialized_,
            is_turbofanned: (*this).is_turbofanned_,
            parameter_count: (*this).parameter_count_,
            instruction_size: CodeDesc::instruction_size((*this).code_desc_),
            metadata_size: CodeDesc::metadata_size((*this).code_desc_),
            inlined_bytecode_size: (*this).inlined_bytecode_size_,
            osr_offset: (*this).osr_offset_,
            handler_table_offset: CodeDesc::handler_table_offset_relative((*this).code_desc_),
            constant_pool_offset: CodeDesc::constant_pool_offset_relative((*this).code_desc_),
            code_comments_offset: CodeDesc::code_comments_offset_relative((*this).code_desc_),
            jump_table_info_offset: CodeDesc::jump_table_info_offset_relative((*this).code_desc_),
            unwinding_info_offset: CodeDesc::unwinding_info_offset_relative((*this).code_desc_),
            bytecode_or_interpreter_data: (*this).interpreter_data_,
            deoptimization_data: (*this).deoptimization_data_,
            bytecode_offset_table: (*this).bytecode_offset_table_,
            source_position_table: (*this).source_position_table_,
            instruction_stream: MaybeHandle_InstructionStream::new_InstructionStream(istream),
            instruction_start: kNullAddress,
        };
        code = Self::NewCode(this, &raw const new_code_options);
        let raw_istream: Tagged_InstructionStream = istream.op_deref();
        // Allow self references to created code object by patching the handle to
        // point to the newly allocated InstructionStream object.
        let mut self_reference = Handle_Object::new();
        if (*this).self_reference_.ToHandle_Object(&raw mut self_reference) {
            if Isolate::IsGeneratingEmbeddedBuiltins((*this).isolate_) {
                BuiltinsConstantsTableBuilder::PatchSelfReference(
                    Isolate::builtins_constants_table_builder((*this).isolate_),
                    DirectHandle_Object::new_Object(self_reference),
                    istream,
                );
            }
            Handle_Object::PatchValue(
                &raw mut self_reference,
                Tagged_Object::new_TaggedImpl_1_usize(raw_istream.base.base),
            );
        }
        // Likewise, any references to the basic block counters marker need to be
        // updated to point to the newly-allocated counters array.
        if !on_heap_profiler_data.is_null() {
            BuiltinsConstantsTableBuilder::PatchBasicBlockCountersReference(
                Isolate::builtins_constants_table_builder((*this).isolate_),
                handle_ByteArray(
                    OnHeapBasicBlockProfilerData::counts(on_heap_profiler_data.op_arrow().op_arrow().op_arrow()),
                    (*this).isolate_,
                ),
            );
        }
        InstructionStream::Finalize(
            istream.op_arrow().op_arrow(),
            code.op_deref(),
            reloc_info.op_deref(),
            *(*this).code_desc_,
            Isolate::heap((*this).isolate_),
        );
        MaybeHandle_Code::new_Code(code)
    }

    pub unsafe fn AllocateUninitializedInstructionStream(
        this: *mut Self,
        retry_allocation_or_fail: bool,
    ) -> Tagged_HeapObject {
        let heap = LocalIsolate::heap((*this).local_isolate_);
        let mut result = Tagged_HeapObject::new();
        let object_size = InstructionStream::SizeFor(CodeDesc::body_size((*this).code_desc_));
        if retry_allocation_or_fail {
            result = HeapAllocator::AllocateRawWith_1(
                Heap::allocator(LocalHeap::heap(heap)),
                object_size,
                allocation_type::kCode,
                allocation_origin::kRuntime,
                kTaggedAligned,
                AllocationHint::new(),
            );
            rt::check!(!result.is_null(), V8_Fatal, c"!result.is_null()");
            let _cmp = CmpNEImpl_usize_i32(result.base.ptr() & kContiguousReadOnlySpaceMask, 0);
            rt::check!(_cmp, V8_Fatal, c"result.ptr() & kContiguousReadOnlySpaceMask != 0");
            return result;
        }
        // Return null if we cannot allocate the code object.
        result = LocalHeap::AllocateRawWith_0(
            heap,
            object_size,
            allocation_type::kCode,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        rt::check!(
            result.is_null() || (result.base.ptr() & kContiguousReadOnlySpaceMask) != 0,
            V8_Fatal,
            c"!result.is_null() implies (result.ptr() & kContiguousReadOnlySpaceMask) != 0"
        );
        result
    }

    pub unsafe fn TryBuild(this: *mut Self) -> MaybeHandle_Code { Self::BuildInternal(this, false) }

    pub unsafe fn Build(this: *mut Self) -> Handle_Code { Self::BuildInternal(this, true).ToHandleChecked() }
}

impl Factory {
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            size,
            allocation,
            allocation_origin::kRuntime,
            alignment,
            hint,
        )
    }

    pub unsafe fn New(this: *mut Self, map: DirectHandle_Map, allocation: AllocationType) -> Tagged_HeapObject {
        let size = Map::instance_size(map.op_arrow().op_arrow().op_arrow());
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            size,
            allocation,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        // New space objects are allocated white.
        let write_barrier_mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            write_barrier_mode,
        );
        result
    }

    pub unsafe fn NewFillerObject(
        this: *mut Self,
        size: i32,
        alignment: AllocationAlignment,
        allocation: AllocationType,
        origin: AllocationOrigin,
    ) -> DirectHandle_HeapObject {
        let heap = Isolate::heap(Self::isolate(this));
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            size,
            allocation,
            origin,
            alignment,
            AllocationHint::new(),
        );
        Heap::CreateFillerObjectAt(
            heap,
            result.address(),
            size,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new_AllocationType_ref_0(allocation),
        );
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result, allocation));
        DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(result, Self::isolate(this))
    }

    pub unsafe fn NewPrototypeInfo(this: *mut Self) -> DirectHandle_PrototypeInfo {
        FactoryBase_Factory::New_PrototypeInfo_1(this as *mut FactoryBase_Factory)
    }

    pub unsafe fn NewPrototypeSharedClosureInfo(
        this: *mut Self,
        mut object_boilerplate_description: DirectHandle_ObjectBoilerplateDescription,
        mut context: DirectHandle_Context,
        mut feedback_array: DirectHandle_ClosureFeedbackCellArray,
    ) -> DirectHandle_PrototypeSharedClosureInfo {
        FactoryBase_Factory::New_9498(
            this as *mut FactoryBase_Factory,
            &raw mut object_boilerplate_description,
            &raw mut feedback_array,
            &raw mut context,
        )
    }

    pub unsafe fn NewEnumCache(
        this: *mut Self,
        mut keys: DirectHandle_FixedArray,
        mut indices: DirectHandle_FixedArray,
        allocation: AllocationType,
    ) -> DirectHandle_EnumCache {
        FactoryBase_Factory::New_EnumCache_a3ab(
            this as *mut FactoryBase_Factory,
            allocation,
            &raw mut keys,
            &raw mut indices,
        )
    }

    pub unsafe fn NewTuple2(
        this: *mut Self,
        mut value1: DirectHandle_Object,
        mut value2: DirectHandle_Object,
        allocation: AllocationType,
    ) -> DirectHandle_Tuple2 {
        FactoryBase_Factory::New_Tuple2_c12e(
            this as *mut FactoryBase_Factory,
            allocation,
            &raw mut value1,
            &raw mut value2,
        )
    }

    pub unsafe fn NewTuple2_RelaxedStoreTag(
        this: *mut Self,
        mut value1: DirectHandle_Object,
        mut value2: DirectHandle_Object,
        mut tag: RelaxedStoreTag,
        allocation: AllocationType,
    ) -> DirectHandle_Tuple2 {
        FactoryBase_Factory::New_Tuple2_a731(
            this as *mut FactoryBase_Factory,
            allocation,
            &raw mut value1,
            &raw mut value2,
            &raw mut tag,
        )
    }

    pub unsafe fn NewForInEnumeratorHolder(
        this: *mut Self,
        mut enum_cache_map: DirectHandle_Map,
        mut named_keys: DirectHandle_FixedArray,
        mut elements_length: Tagged_Smi,
        mut cache_length: Tagged_Smi,
        allocation: AllocationType,
    ) -> DirectHandle_ForInEnumeratorHolder {
        FactoryBase_Factory::New_4b22(
            this as *mut FactoryBase_Factory,
            allocation,
            &raw mut enum_cache_map,
            &raw mut named_keys,
            &raw mut elements_length,
            &raw mut cache_length,
        )
    }

    pub unsafe fn NewHole(this: *mut Self) -> DirectHandle_Hole { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn NewPropertyArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle_PropertyArray {
        if length == 0 {
            return DirectHandle_PropertyArray::new_PropertyArray(FactoryBase_Factory::empty_property_array(
                this as *mut FactoryBase_Factory,
            ));
        }
        let result = FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, length, allocation);
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            FactoryBase_Factory::property_array_map(this as *mut FactoryBase_Factory).op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_PropertyArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        PropertyArray::initialize_length(array.op_arrow(), length);
        MemsetTagged_CompressedObjectSlot(
            PropertyArray::data_start(array.op_arrow()).base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            length as usize,
        );
        direct_handle_PropertyArray(array, Self::isolate(this))
    }

    pub unsafe fn TryNewFixedArray(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> MaybeHandle_FixedArray {
        if length == 0 {
            return MaybeHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                this as *mut FactoryBase_Factory,
            ));
        }
        let size = TaggedArrayBase_FixedArray_Object::SizeFor(length as i32);
        let heap = Isolate::heap(Self::isolate(this));
        let allocation = Heap::AllocateRaw(heap, size, allocation_type, allocation_origin::kRuntime, kTaggedAligned);
        let mut result = Tagged_HeapObject::new();
        if !allocation.To_HeapObject(&raw mut result) {
            return MaybeHandle_FixedArray::new();
        }
        if size > Heap::MaxRegularHeapObjectSize(heap, allocation_type)
            && (*v8_flags.p()).use_marking_progress_bar.to_bool()
        {
            MarkingProgressTracker::Enable(
                MutablePage::marking_progress_tracker(
                    LargePage::FromHeapObject(Self::isolate(this), result) as *mut MutablePage
                ),
                size as usize,
            );
        }
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            FactoryBase_Factory::fixed_array_map(this as *mut FactoryBase_Factory).op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_FixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_Undefined(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref(),
            ),
            length as usize,
        );
        MaybeHandle_FixedArray::new_FixedArray(handle_FixedArray(array, Self::isolate(this)))
    }

    pub unsafe fn NewFeedbackVector(
        this: *mut Self,
        shared: DirectHandle_SharedFunctionInfo,
        closure_feedback_cell_array: DirectHandle_ClosureFeedbackCellArray,
        parent_feedback_cell: DirectHandle_FeedbackCell,
    ) -> Handle_FeedbackVector {
        let length = FeedbackMetadata::slot_count(
            SharedFunctionInfo::feedback_metadata(shared.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let size = FeedbackVector::SizeFor(length);
        let mut witness = rt::room!(AllocationWitness);
        FactoryBase_Factory::AllocateWithWitness(
            &raw mut witness,
            this as *mut FactoryBase_Factory,
            size,
            allocation_type::kOld,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<FeedbackVector>(), &raw const witness) as *mut FeedbackVector;
        FeedbackVector::ctor(
            p_1,
            &raw const witness,
            length,
            shared.op_deref(),
            closure_feedback_cell_array.op_deref(),
            parent_feedback_cell.op_deref(),
        );
        handle_FeedbackVector(p_1, Self::isolate(this))
    }

    pub unsafe fn NewEmbedderDataArray(this: *mut Self, length: i32) -> DirectHandle_EmbedderDataArray {
        let size = EmbedderDataArray::SizeFor(length);
        let array = Cast_9cb8(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size,
                allocation_type::kYoung,
                FactoryBase_Factory::embedder_data_array_map(this as *mut FactoryBase_Factory).op_deref(),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        EmbedderDataArray::set_length(array.op_arrow(), length);
        if length > 0 {
            for i in 0..length {
                // TODO(v8): consider initializing embedded data array with Smi::zero().
                EmbedderDataSlot::Initialize(
                    &mut EmbedderDataSlot::new_Tagged_EmbedderDataArray(array, i),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref().base.base,
                    ),
                );
            }
        }
        direct_handle_EmbedderDataArray(array, Self::isolate(this))
    }

    pub unsafe fn NewTurboshaftWord32RangeType(
        this: *mut Self,
        from: u32,
        to: u32,
        allocation: AllocationType,
    ) -> Handle_TurboshaftWord32RangeType {
        let result = Handle_TurboshaftWord32RangeType::new(
            Cast_dd32(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurboshaftWord32RangeType>() as i32,
                    allocation,
                    FactoryBase_Factory::turboshaft_word32range_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurboshaftWord32RangeType::set_from(result.op_arrow().op_arrow(), from);
        TurboshaftWord32RangeType::set_to(result.op_arrow().op_arrow(), to);
        result
    }

    pub unsafe fn NewTurboshaftWord32SetType(
        this: *mut Self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle_TurboshaftWord32SetType {
        let result = Handle_TurboshaftWord32SetType::new(
            Cast_bc27(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    TurboshaftWord32SetType::SizeFor(set_size as i32),
                    allocation,
                    FactoryBase_Factory::turboshaft_word32set_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurboshaftWord32SetType::set_set_size(result.op_arrow().op_arrow(), set_size);
        result
    }

    pub unsafe fn NewTurboshaftWord64RangeType(
        this: *mut Self,
        from_high: u32,
        from_low: u32,
        to_high: u32,
        to_low: u32,
        allocation: AllocationType,
    ) -> Handle_TurboshaftWord64RangeType {
        let result = Handle_TurboshaftWord64RangeType::new(
            Cast_4eeb(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurboshaftWord64RangeType>() as i32,
                    allocation,
                    FactoryBase_Factory::turboshaft_word64range_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurboshaftWord64RangeType::set_from_high(result.op_arrow().op_arrow(), from_high);
        TurboshaftWord64RangeType::set_from_low(result.op_arrow().op_arrow(), from_low);
        TurboshaftWord64RangeType::set_to_high(result.op_arrow().op_arrow(), to_high);
        TurboshaftWord64RangeType::set_to_low(result.op_arrow().op_arrow(), to_low);
        result
    }

    pub unsafe fn NewTurboshaftWord64SetType(
        this: *mut Self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle_TurboshaftWord64SetType {
        let result = Handle_TurboshaftWord64SetType::new(
            Cast_fa34(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    TurboshaftWord64SetType::SizeFor(set_size as i32),
                    allocation,
                    FactoryBase_Factory::turboshaft_word64set_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurboshaftWord64SetType::set_set_size(result.op_arrow().op_arrow(), set_size);
        result
    }

    pub unsafe fn NewTurboshaftFloat64RangeType(
        this: *mut Self,
        special_values: u32,
        padding: u32,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle_TurboshaftFloat64RangeType {
        let result = Handle_TurboshaftFloat64RangeType::new(
            Cast_6ecd(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurboshaftFloat64RangeType>() as i32,
                    allocation,
                    FactoryBase_Factory::turboshaft_float64range_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurboshaftFloat64Type::set_special_values(
            result.op_arrow().op_arrow() as *mut TurboshaftFloat64Type,
            TurboshaftFloatSpecialValues::new(special_values),
        );
        TurboshaftFloat64RangeType::set_min(result.op_arrow().op_arrow(), min);
        TurboshaftFloat64RangeType::set_max(result.op_arrow().op_arrow(), max);
        result
    }

    pub unsafe fn NewTurboshaftFloat64SetType(
        this: *mut Self,
        special_values: u32,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle_TurboshaftFloat64SetType {
        let result = Handle_TurboshaftFloat64SetType::new(
            Cast_7749(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    TurboshaftFloat64SetType::SizeFor(set_size as i32),
                    allocation,
                    FactoryBase_Factory::turboshaft_float64set_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurboshaftFloat64Type::set_special_values(
            result.op_arrow().op_arrow() as *mut TurboshaftFloat64Type,
            TurboshaftFloatSpecialValues::new(special_values),
        );
        TurboshaftFloat64SetType::set_set_size(result.op_arrow().op_arrow(), set_size);
        result
    }

    pub unsafe fn NewTurbofanBitsetType(
        this: *mut Self,
        bitset_low: u32,
        bitset_high: u32,
        allocation: AllocationType,
    ) -> Handle_TurbofanBitsetType {
        let result = Handle_TurbofanBitsetType::new(
            Cast_5d28(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurbofanBitsetType>() as i32,
                    allocation,
                    FactoryBase_Factory::turbofan_bitset_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurbofanBitsetType::set_bitset_low(result.op_arrow().op_arrow(), TurbofanTypeLowBits::new(bitset_low));
        TurbofanBitsetType::set_bitset_high(result.op_arrow().op_arrow(), TurbofanTypeHighBits::new(bitset_high));
        result
    }

    pub unsafe fn NewTurbofanUnionType(
        this: *mut Self,
        type1: DirectHandle_TurbofanType,
        type2: DirectHandle_TurbofanType,
        allocation: AllocationType,
    ) -> Handle_TurbofanUnionType {
        let result = Handle_TurbofanUnionType::new(
            Cast_74b7(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurbofanUnionType>() as i32,
                    allocation,
                    FactoryBase_Factory::turbofan_union_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurbofanUnionType::set_type1(result.op_arrow().op_arrow(), type1.op_deref(), UPDATE_WRITE_BARRIER);
        TurbofanUnionType::set_type2(result.op_arrow().op_arrow(), type2.op_deref(), UPDATE_WRITE_BARRIER);
        result
    }

    pub unsafe fn NewTurbofanRangeType(
        this: *mut Self,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle_TurbofanRangeType {
        let result = Handle_TurbofanRangeType::new(
            Cast_67cc(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurbofanRangeType>() as i32,
                    allocation,
                    FactoryBase_Factory::turbofan_range_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurbofanRangeType::set_min(result.op_arrow().op_arrow(), min);
        TurbofanRangeType::set_max(result.op_arrow().op_arrow(), max);
        result
    }

    pub unsafe fn NewTurbofanHeapConstantType(
        this: *mut Self,
        constant: DirectHandle_HeapObject,
        allocation: AllocationType,
    ) -> Handle_TurbofanHeapConstantType {
        let result = Handle_TurbofanHeapConstantType::new(
            Cast_349e(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurbofanHeapConstantType>() as i32,
                    allocation,
                    FactoryBase_Factory::turbofan_heap_constant_type_map(this as *mut FactoryBase_Factory).op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurbofanHeapConstantType::set_constant(result.op_arrow().op_arrow(), constant.op_deref(), UPDATE_WRITE_BARRIER);
        result
    }

    pub unsafe fn NewTurbofanOtherNumberConstantType(
        this: *mut Self,
        constant: f64,
        allocation: AllocationType,
    ) -> Handle_TurbofanOtherNumberConstantType {
        let result = Handle_TurbofanOtherNumberConstantType::new(
            Cast_9e0e(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<TurbofanOtherNumberConstantType>() as i32,
                    allocation,
                    FactoryBase_Factory::turbofan_other_number_constant_type_map(this as *mut FactoryBase_Factory)
                        .op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        TurbofanOtherNumberConstantType::set_constant(result.op_arrow().op_arrow(), constant);
        result
    }

    pub unsafe fn NewOnHeapBasicBlockProfilerData(
        this: *mut Self,
        block_ids: DirectHandle_FixedInt32Array,
        counts: DirectHandle_FixedUInt32Array,
        branches: DirectHandle_PodArray_pair_i32_i32,
        name: DirectHandle_String_,
        schedule: DirectHandle_String_,
        code: DirectHandle_String_,
        hash: i32,
        allocation: AllocationType,
    ) -> Handle_OnHeapBasicBlockProfilerData {
        let result = Handle_OnHeapBasicBlockProfilerData::new_Tagged_OnHeapBasicBlockProfilerData(
            Cast_02a1(
                FactoryBase_Factory::AllocateRawWithImmortalMap(
                    this as *mut FactoryBase_Factory,
                    size_of::<OnHeapBasicBlockProfilerData>() as i32,
                    allocation,
                    FactoryBase_Factory::on_heap_basic_block_profiler_data_map(this as *mut FactoryBase_Factory)
                        .op_deref(),
                    kTaggedAligned,
                    AllocationHint::new(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        OnHeapBasicBlockProfilerData::set_block_ids(
            result.op_arrow().op_arrow(),
            Tagged_ByteArray::new_FixedInt32Array(block_ids.op_deref()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_counts(
            result.op_arrow().op_arrow(),
            Tagged_ByteArray::new_FixedUInt32Array(counts.op_deref()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_branches(
            result.op_arrow().op_arrow(),
            Tagged_ByteArray::new_PodArray_pair_i32_i32(branches.op_deref()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_name(result.op_arrow().op_arrow(), name.op_deref(), mode);
        OnHeapBasicBlockProfilerData::set_schedule(result.op_arrow().op_arrow(), schedule.op_deref(), mode);
        OnHeapBasicBlockProfilerData::set_code(result.op_arrow().op_arrow(), code.op_deref(), mode);
        OnHeapBasicBlockProfilerData::set_hash(result.op_arrow().op_arrow(), Smi::FromInt(hash));
        result
    }

    pub unsafe fn NewFixedDoubleArrayWithHoles(this: *mut Self, length: u32) -> DirectHandle_FixedArrayBase {
        let array = DirectHandle_FixedArrayBase::new_FixedArrayBase(FactoryBase_Factory::NewFixedDoubleArray(
            this as *mut FactoryBase_Factory,
            length,
            allocation_type::kYoung,
        ));
        if length > 0 {
            FixedDoubleArray::FillWithHoles(
                Cast_FixedDoubleArray_f578(array, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                0,
                length,
            );
        }
        array
    }

    pub unsafe fn AllocateSmallOrderedHashTable_SmallOrderedHashMap(
        this: *mut Self,
        map: DirectHandle_Map,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedHashMap {
        capacity = bit_ceil_u32(SmallOrderedHashTable::kMinCapacity.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::kMaxCapacity);
        let size = SmallOrderedHashTableImpl_SmallOrderedHashMap::SizeFor(capacity);
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation,
            map.op_deref(),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let table = Handle_SmallOrderedHashMap::new_Tagged_SmallOrderedHashMap(
            Cast_8078(result, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        );
        SmallOrderedHashTableImpl_SmallOrderedHashMap::Initialize(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn AllocateSmallOrderedHashTable_SmallOrderedHashSet(
        this: *mut Self,
        map: DirectHandle_Map,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedHashSet {
        capacity = bit_ceil_u32(SmallOrderedHashTable::kMinCapacity.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::kMaxCapacity);
        let size = SmallOrderedHashTableImpl_SmallOrderedHashSet::SizeFor(capacity);
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation,
            map.op_deref(),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let table = Handle_SmallOrderedHashSet::new_Tagged_SmallOrderedHashSet(
            Cast_f852(result, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        );
        SmallOrderedHashTableImpl_SmallOrderedHashSet::Initialize(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn AllocateSmallOrderedHashTable_SmallOrderedNameDictionary(
        this: *mut Self,
        map: DirectHandle_Map,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedNameDictionary {
        capacity = bit_ceil_u32(SmallOrderedHashTable::kMinCapacity.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::kMaxCapacity);
        let size = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SizeFor(capacity);
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation,
            map.op_deref(),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let table = Handle_SmallOrderedNameDictionary::new_Tagged_SmallOrderedNameDictionary(
            Cast_a416(result, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Initialize(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn NewSmallOrderedHashSet(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedHashSet {
        Self::AllocateSmallOrderedHashTable_SmallOrderedHashSet(
            this,
            DirectHandle_Map::new_Map(FactoryBase_Factory::small_ordered_hash_set_map(
                this as *mut FactoryBase_Factory,
            )),
            capacity,
            allocation,
        )
    }

    pub unsafe fn NewSmallOrderedHashMap(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedHashMap {
        Self::AllocateSmallOrderedHashTable_SmallOrderedHashMap(
            this,
            DirectHandle_Map::new_Map(FactoryBase_Factory::small_ordered_hash_map_map(
                this as *mut FactoryBase_Factory,
            )),
            capacity,
            allocation,
        )
    }

    pub unsafe fn NewSmallOrderedNameDictionary(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedNameDictionary {
        let dict = Self::AllocateSmallOrderedHashTable_SmallOrderedNameDictionary(
            this,
            DirectHandle_Map::new_Map(FactoryBase_Factory::small_ordered_name_dictionary_map(
                this as *mut FactoryBase_Factory,
            )),
            capacity,
            allocation,
        );
        SmallOrderedNameDictionary::SetHash(dict.op_arrow().op_arrow(), PropertyArray::kNoHashSentinel);
        dict
    }

    pub unsafe fn NewOrderedHashSet(this: *mut Self) -> Handle_OrderedHashSet {
        OrderedHashSet::Allocate_Isolate(
            Self::isolate(this),
            OrderedHashTable_OrderedHashSet_1::kInitialCapacity,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
    }

    pub unsafe fn NewOrderedHashMap(this: *mut Self) -> Handle_OrderedHashMap {
        OrderedHashMap::Allocate_Isolate(
            Self::isolate(this),
            OrderedHashTable_OrderedHashMap_2::kInitialCapacity,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
    }

    pub unsafe fn NewNameDictionary(this: *mut Self, at_least_space_for: i32) -> DirectHandle_NameDictionary {
        DirectHandle_NameDictionary::new_NameDictionary(NameDictionary::New_Isolate(
            Self::isolate(this),
            at_least_space_for,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ))
    }

    pub unsafe fn NewPropertyDescriptorObject(this: *mut Self) -> DirectHandle_PropertyDescriptorObject {
        FactoryBase_Factory::New_PropertyDescriptorObject_0(this as *mut FactoryBase_Factory)
    }

    pub unsafe fn CreateCanonicalEmptySwissNameDictionary(this: *mut Self) -> DirectHandle_SwissNameDictionary {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let empty_meta_table = DirectHandle_ByteArray::new_ByteArray(FactoryBase_Factory::NewByteArray(
            this as *mut FactoryBase_Factory,
            SwissNameDictionary::kMetaTableEnumerationDataStartIndex,
            allocation_type::kReadOnly,
            kTaggedAligned,
        ));
        let map = Tagged_Map::new_ReadOnly_Map(roots.swiss_name_dictionary_map());
        let size = SwissNameDictionary::SizeFor(0) as i32;
        let obj = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation_type::kReadOnly,
            map,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result = Cast_d3e4(obj, SourceLocation::CurrentIfDebug());
        SwissNameDictionary::Initialize_Isolate(result.op_arrow(), Self::isolate(this), empty_meta_table.op_deref(), 0);
        direct_handle_SwissNameDictionary(result, Self::isolate(this))
    }

    // Internalized strings are created in the old generation (data space).
    pub unsafe fn InternalizeUtf8String(this: *mut Self, str_: string_view) -> Handle_String_ {
        let utf8_data = OneByteVector_usize(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c());
        rt::local!(decoder, Utf8Decoder);
        Utf8Decoder::ctor(decoder, utf8_data);
        if (*decoder).base.is_ascii() {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString_Vector_const_u8(
                this as *mut FactoryBase_Factory,
                utf8_data,
            ));
        }
        if (*decoder).base.is_one_byte() {
            let n_1 = (*decoder).base.utf16_length() as usize;
            let mut buffer =
                unique_ptr_u8_array::new_u8_ptr_1296(rt::operator_new(rt::array_size::<u8>(n_1, 0)) as *mut u8);
            let _buffer = rt::guard(&raw mut buffer);
            Utf8DecoderBase_Utf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Utf8Decoder,
                buffer.get(),
                utf8_data,
            );
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString_Vector_const_u8(
                this as *mut FactoryBase_Factory,
                Vector_const_u8::new_u8_ptr(buffer.get(), (*decoder).base.utf16_length() as usize),
            ));
        }
        let n_3 = (*decoder).base.utf16_length() as usize;
        let mut buffer = __Cr_unique_ptr_u16_array_96984::new_u16_ptr_7b33(rt::operator_new(rt::array_size::<u16>(
            n_3, 0,
        )) as *mut u16);
        let _buffer_2 = rt::guard(&raw mut buffer);
        Utf8DecoderBase_Utf8Decoder::Decode_u16(decoder as *mut Utf8DecoderBase_Utf8Decoder, buffer.get(), utf8_data);
        Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString_Vector_const_u16(
            this as *mut FactoryBase_Factory,
            Vector_const_u16::new_u16_ptr(buffer.get(), (*decoder).base.utf16_length() as usize),
        ))
    }

    pub unsafe fn InternalizeSubString_SeqOneByteString_DirectHandle(
        this: *mut Self,
        string: DirectHandle_SeqOneByteString,
        from: u32,
        length: u32,
    ) -> Handle_String_ {
        rt::local!(key, SeqOneByteSubStringKey);
        SeqOneByteSubStringKey::ctor(key, Self::isolate(this), string, from as i32, length as i32);
        Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeStringWithKey_SeqOneByteSubStringKey(
            this as *mut FactoryBase_Factory,
            key,
        ))
    }

    pub unsafe fn InternalizeSubString_SeqOneByteString_Handle(
        this: *mut Self,
        string: Handle_SeqOneByteString,
        from: u32,
        length: u32,
    ) -> Handle_String_ {
        rt::local!(key, SeqOneByteSubStringKey);
        SeqOneByteSubStringKey::ctor(
            key,
            Self::isolate(this),
            DirectHandle_SeqOneByteString::new_SeqOneByteString(string),
            from as i32,
            length as i32,
        );
        Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeStringWithKey_SeqOneByteSubStringKey(
            this as *mut FactoryBase_Factory,
            key,
        ))
    }

    pub unsafe fn InternalizeSubString_SeqTwoByteString_DirectHandle(
        this: *mut Self,
        string: DirectHandle_SeqTwoByteString,
        from: u32,
        length: u32,
    ) -> Handle_String_ {
        rt::local!(key, SeqTwoByteSubStringKey);
        SeqTwoByteSubStringKey::ctor(key, Self::isolate(this), string, from as i32, length as i32);
        Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeStringWithKey_SeqTwoByteSubStringKey(
            this as *mut FactoryBase_Factory,
            key,
        ))
    }

    pub unsafe fn InternalizeSubString_SeqTwoByteString_Handle(
        this: *mut Self,
        string: Handle_SeqTwoByteString,
        from: u32,
        length: u32,
    ) -> Handle_String_ {
        rt::local!(key, SeqTwoByteSubStringKey);
        SeqTwoByteSubStringKey::ctor(
            key,
            Self::isolate(this),
            DirectHandle_SeqTwoByteString::new_SeqTwoByteString(string),
            from as i32,
            length as i32,
        );
        Handle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeStringWithKey_SeqTwoByteSubStringKey(
            this as *mut FactoryBase_Factory,
            key,
        ))
    }
}

pub unsafe fn ThrowInvalidEncodedStringBytes(isolate: *mut Isolate, message: MessageTemplate) {
    let error_obj =
        DirectHandle_JSObject::new_JSObject(Factory::NewWasmRuntimeError(Isolate::factory(isolate), message));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        error_obj,
        DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_uncatchable_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        NONE,
    );
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(error_obj.op_deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonSharedStringPolicy {
    pub _empty: u8,
}

impl NonSharedStringPolicy {
    #[inline]
    pub unsafe fn AllocateOneByteString(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle_SeqOneByteString {
        FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length,
            allocation,
            AllocationHint::new(),
        )
    }

    #[inline]
    pub unsafe fn AllocateTwoByteString(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle_SeqTwoByteString {
        FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length,
            allocation,
            AllocationHint::new(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringPolicy {
    pub _empty: u8,
}

impl SharedStringPolicy {
    #[inline]
    pub unsafe fn AllocateOneByteString(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle_SeqOneByteString {
        FactoryBase_Factory::NewRawSharedOneByteString(Isolate::factory(isolate) as *mut FactoryBase_Factory, length)
    }

    #[inline]
    pub unsafe fn AllocateTwoByteString(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle_SeqTwoByteString {
        FactoryBase_Factory::NewRawSharedTwoByteString(Isolate::factory(isolate) as *mut FactoryBase_Factory, length)
    }
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_8388(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf16_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Wtf16Decoder::Decode_u8(
                &raw mut decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_496e(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf16_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Wtf16Decoder::Decode_u8(
                &raw mut decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_0f30(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromTwoByteLittleEndian_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Wtf16Decoder::Decode_u8(
                &raw mut decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_5a57(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromTwoByteLittleEndian_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if decoder.is_one_byte() {
        if decoder.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Wtf16Decoder::Decode_u8(
                &raw mut decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_6caa(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_StrictUtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_9d15(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_StrictUtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_7304(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_StrictUtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_a74c(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_StrictUtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_976f(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_StrictUtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_StrictUtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_StrictUtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_27ac(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Utf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Utf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Utf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Utf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Utf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Utf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_6428(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Utf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Utf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Utf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Utf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Utf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Utf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_f023(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Utf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Utf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Utf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Utf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Utf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Utf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_9adf(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Utf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Utf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Utf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Utf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Utf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Utf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_d0fe(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Utf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Utf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Utf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Utf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Utf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Utf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_7d48(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Wtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Wtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Wtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Wtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Wtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Wtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_dc01(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Wtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Wtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Wtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Wtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Wtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Wtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_bc31(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Wtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Wtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Wtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Wtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Wtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Wtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_dd5c(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Wtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Wtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Wtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Wtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Wtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Wtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_9171(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle_String_ {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle_String_::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        string_view { __data_: c"NewStringFromBytes".as_ptr(), __size_: 18 },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase_Wtf8Decoder::Decode_u8(
                decoder as *mut Utf8DecoderBase_Wtf8Decoder,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
            );
            return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                codepoint[0] as u16,
            ));
        }
        // Allocate string.
        let mut result = Handle_SeqOneByteString::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
        Utf8DecoderBase_Wtf8Decoder::Decode_u8(
            decoder as *mut Utf8DecoderBase_Wtf8Decoder,
            SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
        );
        return MaybeHandle_String_::new_SeqOneByteString(result);
    }
    // Allocate string.
    let mut result = Handle_SeqTwoByteString::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .To_SeqTwoByteString(&raw mut result)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = DisallowGarbageCollection::new();
    let _publish_guard_2 =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.op_deref().base, allocation));
    Utf8DecoderBase_Wtf8Decoder::Decode_u16(
        decoder as *mut Utf8DecoderBase_Wtf8Decoder,
        SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
    );
    MaybeHandle_String_::new_SeqTwoByteString(result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder {
    pub _empty: u8,
}

impl StringBuilder {
    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_cf943(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_6caa(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2a305(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_7304(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_08265(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_976f(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2c43e(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Utf8Decoder_27ac(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_5d80d(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Utf8Decoder_f023(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_b9d2b(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Utf8Decoder_d0fe(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_355c0(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Wtf8Decoder_7d48(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_ca0de(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Wtf8Decoder_bc31(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_d2b19(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Wtf8Decoder_9171(isolate, peek_bytes, allocation, message)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringBuilder {
    pub _empty: u8,
}

impl SharedStringBuilder {
    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_47b42(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_9d15(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_3a637(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_a74c(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_b44a4(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Utf8Decoder_6428(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_1386a(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Utf8Decoder_9adf(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_292d9(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Wtf8Decoder_dc01(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_4b410(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle_String_ {
        NewStringFromBytes_Wtf8Decoder_dd5c(isolate, peek_bytes, allocation, message)
    }
}

pub unsafe fn local_NewStringFromUtf8Variant_Lambda_SharedStringBuilder_Isolate_ptr_Lambda_Utf8Variant_SharedStringBuil_9d891(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    utf8_variant: Utf8Variant,
    mut string_builder: SharedStringBuilder,
    allocation: AllocationType,
) -> MaybeHandle_String_ {
    match utf8_variant {
        utf8_variant::kLossyUtf8 => return SharedStringBuilder::local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_b44a4(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kUtf8 => return SharedStringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_47b42(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidUtf8),
        utf8_variant::kUtf8NoTrap => return SharedStringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_47b42(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kWtf8 => return SharedStringBuilder::local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_292d9(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidWtf8),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_NewStringFromUtf8Variant_Lambda_StringBuilder_Isolate_ptr_Lambda_Utf8Variant_StringBuilder_Al_5492e(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    utf8_variant: Utf8Variant,
    mut string_builder: StringBuilder,
    allocation: AllocationType,
) -> MaybeHandle_String_ {
    match utf8_variant {
        utf8_variant::kLossyUtf8 => return StringBuilder::local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2c43e(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kUtf8 => return StringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_cf943(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidUtf8),
        utf8_variant::kUtf8NoTrap => return StringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_cf943(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kWtf8 => return StringBuilder::local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_355c0(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidWtf8),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_NewStringFromUtf8Variant_Lambda_SharedStringBuilder_Isolate_ptr_Lambda_Utf8Variant_SharedStringBuil_c49e3(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    utf8_variant: Utf8Variant,
    mut string_builder: SharedStringBuilder,
    allocation: AllocationType,
) -> MaybeHandle_String_ {
    match utf8_variant {
        utf8_variant::kLossyUtf8 => return SharedStringBuilder::local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_1386a(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kUtf8 => return SharedStringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_3a637(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidUtf8),
        utf8_variant::kUtf8NoTrap => return SharedStringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_3a637(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kWtf8 => return SharedStringBuilder::local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_4b410(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidWtf8),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_NewStringFromUtf8Variant_Lambda_StringBuilder_Isolate_ptr_Lambda_Utf8Variant_StringBuilder_Al_e6808(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    utf8_variant: Utf8Variant,
    mut string_builder: StringBuilder,
    allocation: AllocationType,
) -> MaybeHandle_String_ {
    match utf8_variant {
        utf8_variant::kLossyUtf8 => return StringBuilder::local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_5d80d(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kUtf8 => return StringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2a305(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidUtf8),
        utf8_variant::kUtf8NoTrap => return StringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2a305(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kWtf8 => return StringBuilder::local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_ca0de(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidWtf8),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_NewStringFromUtf8Variant_Lambda_StringBuilder_Isolate_ptr_Lambda_Utf8Variant_StringBuilder_Al_8344d(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    utf8_variant: Utf8Variant,
    mut string_builder: StringBuilder,
    allocation: AllocationType,
) -> MaybeHandle_String_ {
    match utf8_variant {
        utf8_variant::kLossyUtf8 => return StringBuilder::local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_b9d2b(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kUtf8 => return StringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_08265(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidUtf8),
        utf8_variant::kUtf8NoTrap => return StringBuilder::local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_08265(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kNone),
        utf8_variant::kWtf8 => return StringBuilder::local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_d2b19(&raw mut string_builder, isolate, peek_bytes, allocation, message_template::kWasmTrapStringInvalidWtf8),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn CopyBytes(ret: *mut UniqueArray_u8, src: *const i8, length: usize) {
    UniqueArray_u8::NewForOverwrite(ret, length);
    let _copy = rt::guard(ret);
    Relaxed_Memcpy(UniqueArray_u8::data(ret) as *mut i8, src, length);
    _copy.forget();
}

#[inline]
pub unsafe fn CopyCodeUnits(ret: *mut UniqueArray_u16, src: *const i16, length: usize) {
    UniqueArray_u16::NewForOverwrite(ret, length);
    let _copy = rt::guard(ret);
    for i in 0..length {
        let dest = UniqueArray_u16::data(ret).add(i) as *mut i16;
        Relaxed_Store_i16(dest, Relaxed_Load_i16(src.add(i)));
    }
    _copy.forget();
}

impl Factory {
    pub unsafe fn NewStringFromUtf8_Vector_const_u8_UnicodeConfig_AllocationType(
        this: *mut Self,
        mut string: Vector_const_u8,
        mut config: UnicodeConfig,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        if string.size() > kMaxInt as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut private_copy = UniqueArray_u8::new();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray_u8);
                CopyBytes(t_1.p(), string.data() as *const i8, string.size());
                UniqueArray_u8::op_assign_u8(&raw mut private_copy, t_1.live())
            };
        }
        let peek_bytes = Factory_NewStringFromUtf8_Lambda_932 {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            string: &raw mut string,
        };
        if config.dest_shared() {
            return local_NewStringFromUtf8Variant_Lambda_SharedStringBuilder_Isolate_ptr_Lambda_Utf8Variant_SharedStringBuil_9d891(Self::isolate(this), peek_bytes, config.variant(), SharedStringBuilder { _empty: 0 }, allocation_type::kSharedOld);
        }
        local_NewStringFromUtf8Variant_Lambda_StringBuilder_Isolate_ptr_Lambda_Utf8Variant_StringBuilder_Al_5492e(
            Self::isolate(this),
            peek_bytes,
            config.variant(),
            StringBuilder { _empty: 0 },
            allocation,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewStringFromUtf8_Lambda_932 {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray_u8,
    pub string: *mut Vector_const_u8,
}

impl Factory_NewStringFromUtf8_Lambda_932 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Vector_const_u8 {
        if (*(*this).config).source_shared() {
            return Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span((*this).private_copy));
        }
        *(*this).string
    }
}

impl Factory {
    pub unsafe fn NewStringFromUtf8(
        this: *mut Self,
        str_: string_view,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        Self::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
            this,
            OneByteVector_usize(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c()),
            utf8_variant::kLossyUtf8,
            allocation,
        )
    }

    pub unsafe fn NewStringFromUtf8_DirectHandle_WasmArray(
        this: *mut Self,
        mut array: DirectHandle_WasmArray,
        mut start: u32,
        end: u32,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle_String_ {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let mut length: u32 = end.wrapping_sub(start);
        let mut private_copy = UniqueArray_u8::new();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray_u8);
                CopyBytes(
                    t_1.p(),
                    WasmArray::ElementAddress(array.op_arrow().op_arrow().op_arrow(), start) as *const i8,
                    length as usize,
                );
                UniqueArray_u8::op_assign_u8(&raw mut private_copy, t_1.live())
            };
        }
        let peek_bytes = Factory_NewStringFromUtf8_Lambda_968 {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            array: &raw mut array,
            start: &raw mut start,
            length: &raw mut length,
        };
        if config.dest_shared() {
            return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(local_NewStringFromUtf8Variant_Lambda_SharedStringBuilder_Isolate_ptr_Lambda_Utf8Variant_SharedStringBuil_c49e3(Self::isolate(this), peek_bytes, config.variant(), SharedStringBuilder { _empty: 0 }, allocation_type::kSharedOld));
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
            local_NewStringFromUtf8Variant_Lambda_StringBuilder_Isolate_ptr_Lambda_Utf8Variant_StringBuilder_Al_e6808(
                Self::isolate(this),
                peek_bytes,
                config.variant(),
                StringBuilder { _empty: 0 },
                allocation_type::kYoung,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewStringFromUtf8_Lambda_968 {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray_u8,
    pub array: *mut DirectHandle_WasmArray,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl Factory_NewStringFromUtf8_Lambda_968 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Vector_const_u8 {
        if (*(*this).config).source_shared() {
            return Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span((*this).private_copy));
        }
        let contents = WasmArray::ElementAddress((*(*this).array).op_arrow().op_arrow().op_arrow(), 0) as *const u8;
        Vector_const_u8::new_u8_ptr(contents.offset(*(*this).start as isize), *(*this).length as usize)
    }
}

impl Factory {
    pub unsafe fn NewStringFromUtf8_DirectHandle_ByteArray(
        this: *mut Self,
        mut array: DirectHandle_ByteArray,
        mut start: u32,
        mut end: u32,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let peek_bytes =
            Factory_NewStringFromUtf8_Lambda_992 { array: &raw mut array, start: &raw mut start, end: &raw mut end };
        local_NewStringFromUtf8Variant_Lambda_StringBuilder_Isolate_ptr_Lambda_Utf8Variant_StringBuilder_Al_8344d(
            Self::isolate(this),
            peek_bytes,
            utf8_variant,
            StringBuilder { _empty: 0 },
            allocation,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewStringFromUtf8_Lambda_992 {
    pub array: *mut DirectHandle_ByteArray,
    pub start: *mut u32,
    pub end: *mut u32,
}

impl Factory_NewStringFromUtf8_Lambda_992 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Vector_const_u8 {
        let contents = PrimitiveArrayBase_ByteArray_u8::begin(
            (*(*this).array).op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
        ) as *const u8;
        Vector_const_u8::new_u8_ptr(
            contents.offset(*(*this).start as isize),
            (*(*this).end).wrapping_sub(*(*this).start) as usize,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wtf16Decoder {
    pub length_: u32,
    pub is_one_byte_: bool,
}

impl Wtf16Decoder {
    #[inline]
    pub unsafe fn new(data: Vector_const_u16) -> Self {
        let mut this = Self { length_: data.size() as u32, is_one_byte_: false };
        this.is_one_byte_ = String_::IsOneByte(data.begin(), this.length_);
        this
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { false }

    #[inline]
    pub unsafe fn is_one_byte(self) -> bool { self.is_one_byte_ }

    #[inline]
    pub unsafe fn utf16_length(self) -> u32 { self.length_ }

    #[inline]
    pub unsafe fn Decode_u8(this: *mut Self, out: *mut u8, data: Vector_const_u16) {
        CopyChars_u16_u8(out, data.begin(), (*this).length_ as usize);
    }

    #[inline]
    pub unsafe fn Decode_u16(this: *mut Self, out: *mut u16, data: Vector_const_u16) {
        CopyChars_u16_u16(out, data.begin(), (*this).length_ as usize);
    }
}

impl Factory {
    pub unsafe fn NewStringFromUtf16(
        this: *mut Self,
        mut array: DirectHandle_WasmArray,
        mut start: u32,
        end: u32,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle_String_ {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let mut length: u32 = end.wrapping_sub(start);
        if length > String_::kMaxLength {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut private_copy = UniqueArray_u16::new();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray_u16);
                CopyCodeUnits(
                    t_1.p(),
                    WasmArray::ElementAddress(array.op_arrow().op_arrow().op_arrow(), start) as *const i16,
                    length as usize,
                );
                UniqueArray_u16::op_assign_u16(&raw mut private_copy, t_1.live())
            };
        }
        let peek_bytes = Factory_NewStringFromUtf16_Lambda {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            array: &raw mut array,
            start: &raw mut start,
            length: &raw mut length,
        };
        if config.dest_shared() {
            return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(NewStringFromBytes_Wtf16Decoder_496e(
                Self::isolate(this),
                peek_bytes,
                allocation_type::kSharedOld,
                message_template::kNone,
            ));
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(NewStringFromBytes_Wtf16Decoder_8388(
            Self::isolate(this),
            peek_bytes,
            allocation_type::kYoung,
            message_template::kNone,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewStringFromUtf16_Lambda {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray_u16,
    pub array: *mut DirectHandle_WasmArray,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl Factory_NewStringFromUtf16_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Vector_const_u16 {
        if (*(*this).config).source_shared() {
            return Vector_const_u16::new_u16_18446744073709551615(UniqueArray_u16::as_span((*this).private_copy));
        }
        let contents = WasmArray::ElementAddress((*(*this).array).op_arrow().op_arrow().op_arrow(), 0) as *const u16;
        Vector_const_u16::new_u16_ptr(contents.offset(*(*this).start as isize), *(*this).length as usize)
    }
}

impl Factory {
    pub unsafe fn WasmStringAddShared(
        this: *mut Self,
        left: DirectHandle_String_,
        right: DirectHandle_String_,
    ) -> MaybeDirectHandle_String_ {
        let left_length = String_::length(left.op_arrow().op_arrow().op_arrow());
        let right_length = String_::length(right.op_arrow().op_arrow().op_arrow());
        if left_length == 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(right);
        }
        if right_length == 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(left);
        }
        let length: u32 = left_length.wrapping_add(right_length);
        if length > String_::kMaxLength {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let one_byte_repr: bool = String_::IsOneByteRepresentation(left.op_arrow().op_arrow().op_arrow())
            && String_::IsOneByteRepresentation(right.op_arrow().op_arrow().op_arrow());
        if one_byte_repr {
            let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::NewRawSharedOneByteString(this as *mut FactoryBase_Factory, length)
                    .ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.op_deref().base,
                SharedFlag::base_new_bool_ref_758fd(true),
            ));
            let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
            let _access_guard = rt::guard(&raw mut access_guard);
            let dest = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            let src = String_::GetDirectStringChars_u8(
                left.op_arrow().op_arrow().op_arrow(),
                &raw const no_gc,
                &raw const access_guard,
            );
            CopyChars_u8_u8(dest, src, left_length as usize);
            let src = String_::GetDirectStringChars_u8(
                right.op_arrow().op_arrow().op_arrow(),
                &raw const no_gc,
                &raw const access_guard,
            );
            CopyChars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
            MaybeDirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(result)
        } else {
            let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                FactoryBase_Factory::NewRawSharedTwoByteString(this as *mut FactoryBase_Factory, length)
                    .ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
            let _access_guard_2 = rt::guard(&raw mut access_guard);
            let dest = SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                left.op_deref(),
                dest,
                0,
                left_length,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                right.op_deref(),
                dest.offset(left_length as isize),
                0,
                right_length,
                &raw const access_guard,
            );
            MaybeDirectHandle_String_::new_SeqTwoByteString(result)
        }
    }

    pub unsafe fn NewStringFromTwoByte_u16_ptr(
        this: *mut Self,
        string: *const u16,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        if length == 0 {
            return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                this as *mut FactoryBase_Factory,
            ));
        }
        if String_::IsOneByte(string, length) {
            if length == 1 {
                return MaybeHandle_String_::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                    this as *mut FactoryBase_Factory,
                    *string.add(0),
                ));
            }
            let mut result = Handle_SeqOneByteString::new();
            if !FactoryBase_Factory::NewRawOneByteString(
                this as *mut FactoryBase_Factory,
                length,
                allocation,
                AllocationHint::new(),
            )
            .To_SeqOneByteString(&raw mut result)
            {
                return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = DisallowGarbageCollection::new();
            CopyChars_u16_u8(SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc), string, length as usize);
            MaybeHandle_String_::new_SeqOneByteString(result)
        } else {
            let mut result = Handle_SeqTwoByteString::new();
            if !FactoryBase_Factory::NewRawTwoByteString(
                this as *mut FactoryBase_Factory,
                length,
                allocation,
                AllocationHint::new(),
            )
            .To_SeqTwoByteString(&raw mut result)
            {
                return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = DisallowGarbageCollection::new();
            CopyChars_u16_u16(SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc), string, length as usize);
            MaybeHandle_String_::new_SeqTwoByteString(result)
        }
    }

    pub unsafe fn NewStringFromTwoByte(
        this: *mut Self,
        string: Vector_const_u16,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        if string.size() > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        Self::NewStringFromTwoByte_u16_ptr(this, string.begin(), string.size() as u32, allocation)
    }

    pub unsafe fn NewStringFromTwoByte_ZoneVector_u16_ptr(
        this: *mut Self,
        string: *const ZoneVector_u16,
        allocation: AllocationType,
    ) -> MaybeDirectHandle_String_ {
        if ZoneVector_u16::size(string) > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::NewStringFromTwoByte_u16_ptr(
            this,
            ZoneVector_u16::data(string),
            ZoneVector_u16::size(string) as u32,
            allocation,
        ))
    }

    pub unsafe fn NewStringFromTwoByteLittleEndian(
        this: *mut Self,
        mut str_: Vector_const_u16,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle_String_ {
        if str_.size() > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let mut private_copy = UniqueArray_u16::new();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray_u16);
                CopyCodeUnits(t_1.p(), str_.data() as *const i16, str_.size());
                UniqueArray_u16::op_assign_u16(&raw mut private_copy, t_1.live())
            };
        }
        let peek_bytes = Factory_NewStringFromTwoByteLittleEndian_Lambda {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            str_: &raw mut str_,
        };
        if config.dest_shared() {
            return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(NewStringFromBytes_Wtf16Decoder_5a57(
                Self::isolate(this),
                peek_bytes,
                allocation_type::kSharedOld,
                message_template::kNone,
            ));
        }
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(NewStringFromBytes_Wtf16Decoder_0f30(
            Self::isolate(this),
            peek_bytes,
            allocation_type::kYoung,
            message_template::kNone,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewStringFromTwoByteLittleEndian_Lambda {
    pub config: *mut UnicodeConfig,
    pub private_copy: *mut UniqueArray_u16,
    pub str_: *mut Vector_const_u16,
}

impl Factory_NewStringFromTwoByteLittleEndian_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Vector_const_u16 {
        if (*(*this).config).source_shared() {
            return Vector_const_u16::new_u16_18446744073709551615(UniqueArray_u16::as_span((*this).private_copy));
        }
        *(*this).str_
    }
}

impl Factory {
    pub unsafe fn NewInternalizedStringImpl(
        this: *mut Self,
        string: DirectHandle_String_,
        len: i32,
        hash_field: u32,
        known_one_byte_content: bool,
    ) -> DirectHandle_InternalizedString {
        if known_one_byte_content {
            let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                FactoryBase_Factory::AllocateRawOneByteInternalizedString(
                    this as *mut FactoryBase_Factory,
                    len,
                    hash_field,
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            String_::WriteToFlat_u8(
                string.op_deref(),
                SeqOneByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
                0,
                len as u32,
            );
            return Cast_fa2f(result, SourceLocation::CurrentIfDebug());
        }
        let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
            FactoryBase_Factory::AllocateRawTwoByteInternalizedString(
                this as *mut FactoryBase_Factory,
                len,
                hash_field,
            ),
        );
        let no_gc = DisallowGarbageCollection::new();
        String_::WriteToFlat_u16(
            string.op_deref(),
            SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc),
            0,
            len as u32,
        );
        Cast_75e0(result, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn ComputeInternalizationStrategyForString(
        this: *mut Self,
        string: DirectHandle_String_,
        internalized_map: *mut MaybeDirectHandle_Map,
        known_one_byte_content: bool,
    ) -> StringTransitionStrategy {
        // The serializer requires internalized strings to be in ReadOnlySpace s.t.
        // other objects referencing the string can be allocated in RO space
        // themselves.
        if Isolate::enable_ro_allocation_for_snapshot(Self::isolate(this))
            && Isolate::serializer_enabled(Self::isolate(this))
        {
            return string_transition_strategy::kCopy;
        }
        // Do not internalize young strings in-place: This allows us to ignore both
        // string table and stub cache on scavenges.
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(string.op_deref().base) {
            return string_transition_strategy::kCopy;
        }
        // If the string table is shared, we need to copy if the string is not already
        // in the shared heap.
        if FlagValues::shared_string_table.to_bool() && !HeapLayout::InAnySharedSpace(string.op_deref().base) {
            return string_transition_strategy::kCopy;
        }
        // If the string table is not shared and the string is in shared space, we
        // need to copy the string to the local heap.
        if !FlagValues::shared_string_table.to_bool() && HeapLayout::InAnySharedSpace(string.op_deref().base) {
            return string_transition_strategy::kCopy;
        }
        // This method may be called concurrently, so snapshot the map from the input
        // string instead of the calling IsType methods on HeapObject, which would
        // reload the map each time.
        let map = HeapObject::map(&raw const (*string.op_arrow().op_arrow().op_arrow()).base.base.base);
        *internalized_map = FactoryBase_Factory::GetInPlaceInternalizedStringMap(this as *mut FactoryBase_Factory, map);
        if !(*internalized_map).is_null() {
            // The map says 2-byte but the caller verified the content fits in one
            // byte; fall back to kCopy so NewInternalizedStringImpl can allocate a
            // one-byte internalized string. Otherwise the in-place map swap would
            // lock the wider representation in for the lifetime of the intern entry.
            if known_one_byte_content && !IsOneByteString(map) {
                *internalized_map = MaybeDirectHandle_Map::new();
                return string_transition_strategy::kCopy;
            }
            return string_transition_strategy::kInPlace;
        }
        if IsInternalizedString(map) {
            return string_transition_strategy::kAlreadyTransitioned;
        }
        string_transition_strategy::kCopy
    }

    pub unsafe fn InternalizeExternalString_ExternalOneByteString(
        this: *mut Self,
        string: DirectHandle_String_,
    ) -> DirectHandle_InternalizedString {
        let map: DirectHandle_Map = FactoryBase_Factory::GetInPlaceInternalizedStringMap(
            this as *mut FactoryBase_Factory,
            HeapObject::map(&raw const (*string.op_arrow().op_arrow().op_arrow()).base.base.base),
        )
        .ToHandleChecked();
        let external_string = Cast_5651(Self::New(this, map, allocation_type::kOld), SourceLocation::CurrentIfDebug());
        ExternalString::InitPointerTableFields(external_string.op_arrow() as *mut ExternalString, Self::isolate(this));
        let cast_string = Cast_5bac(string.op_deref(), SourceLocation::CurrentIfDebug());
        String_::set_length(
            &raw mut (*external_string.op_arrow()).base.base.base,
            String_::length(&raw const (*cast_string.op_arrow()).base.base.base),
        );
        Name::set_raw_hash_field(
            &raw mut (*external_string.op_arrow()).base.base.base.base,
            Name::raw_hash_field(&raw const (*cast_string.op_arrow()).base.base.base.base),
        );
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            Tagged_String_::new_ExternalOneByteString(external_string),
        );
        direct_handle_InternalizedString(
            Cast_9977(external_string, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        )
    }

    pub unsafe fn InternalizeExternalString_ExternalTwoByteString(
        this: *mut Self,
        string: DirectHandle_String_,
    ) -> DirectHandle_InternalizedString {
        let map: DirectHandle_Map = FactoryBase_Factory::GetInPlaceInternalizedStringMap(
            this as *mut FactoryBase_Factory,
            HeapObject::map(&raw const (*string.op_arrow().op_arrow().op_arrow()).base.base.base),
        )
        .ToHandleChecked();
        let external_string = Cast_b925(Self::New(this, map, allocation_type::kOld), SourceLocation::CurrentIfDebug());
        ExternalString::InitPointerTableFields(external_string.op_arrow() as *mut ExternalString, Self::isolate(this));
        let cast_string = Cast_a7d1(string.op_deref(), SourceLocation::CurrentIfDebug());
        String_::set_length(
            &raw mut (*external_string.op_arrow()).base.base.base,
            String_::length(&raw const (*cast_string.op_arrow()).base.base.base),
        );
        Name::set_raw_hash_field(
            &raw mut (*external_string.op_arrow()).base.base.base.base,
            Name::raw_hash_field(&raw const (*cast_string.op_arrow()).base.base.base.base),
        );
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            Tagged_String_::new_ExternalTwoByteString(external_string),
        );
        direct_handle_InternalizedString(
            Cast_c0f2(external_string, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        )
    }

    pub unsafe fn ComputeSharingStrategyForString(
        this: *mut Self,
        string: DirectHandle_String_,
        shared_map: *mut MaybeDirectHandle_Map,
    ) -> StringTransitionStrategy {
        // TODO(pthier): Avoid copying LO-space strings. Update page flags instead.
        if !HeapLayout::InAnySharedSpace(string.op_deref().base) {
            return string_transition_strategy::kCopy;
        }
        let instance_type = Map::instance_type(
            HeapObject::map(&raw const (*string.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
        );
        if IsSharedString_InstanceType(instance_type) {
            return string_transition_strategy::kAlreadyTransitioned;
        }
        match instance_type {
            SEQ_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle_Map::new_Map(FactoryBase_Factory::shared_seq_two_byte_string_map(
                    this as *mut FactoryBase_Factory,
                ));
                string_transition_strategy::kInPlace
            }
            SEQ_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle_Map::new_Map(FactoryBase_Factory::shared_seq_one_byte_string_map(
                    this as *mut FactoryBase_Factory,
                ));
                string_transition_strategy::kInPlace
            }
            EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle_Map::new_Map(FactoryBase_Factory::shared_external_two_byte_string_map(
                    this as *mut FactoryBase_Factory,
                ));
                string_transition_strategy::kInPlace
            }
            EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle_Map::new_Map(FactoryBase_Factory::shared_external_one_byte_string_map(
                    this as *mut FactoryBase_Factory,
                ));
                string_transition_strategy::kInPlace
            }
            UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle_Map::new_Map(
                    FactoryBase_Factory::shared_uncached_external_two_byte_string_map(this as *mut FactoryBase_Factory),
                );
                string_transition_strategy::kInPlace
            }
            UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle_Map::new_Map(
                    FactoryBase_Factory::shared_uncached_external_one_byte_string_map(this as *mut FactoryBase_Factory),
                );
                string_transition_strategy::kInPlace
            }
            _ => string_transition_strategy::kCopy,
        }
    }

    pub unsafe fn NewSurrogatePairString(this: *mut Self, lead: u16, trail: u16) -> DirectHandle_String_ {
        let str_ = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
            FactoryBase_Factory::NewRawTwoByteString(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                2,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let dest = SeqTwoByteString::GetChars(str_.op_arrow().op_arrow().op_arrow(), no_gc);
        *dest.add(0) = lead;
        *dest.add(1) = trail;
        DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(str_)
    }

    pub unsafe fn NewCopiedSubstring(
        this: *mut Self,
        str_: DirectHandle_String_,
        begin: u32,
        length: u32,
    ) -> Handle_String_ {
        let mut one_byte = false;
        {
            let no_gc = DisallowGarbageCollection::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut flat, str_.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
            if String__FlatContent::IsOneByte(&raw const flat) {
                one_byte = true;
            } else {
                one_byte = String_::IsOneByte(
                    String__FlatContent::ToUC16Vector(&raw const flat).data().offset(begin as isize),
                    length,
                );
            }
        }
        if one_byte {
            let result: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
                this as *mut FactoryBase_Factory,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let dest = SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc);
            String_::WriteToFlat_u8(str_.op_deref(), dest, begin, length);
            Handle_String_::new_SeqOneByteString(result)
        } else {
            let result: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
                this as *mut FactoryBase_Factory,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let dest = SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc);
            String_::WriteToFlat_u16(str_.op_deref(), dest, begin, length);
            Handle_String_::new_SeqTwoByteString(result)
        }
    }

    pub unsafe fn NewCopiedSubstringShared(
        this: *mut Self,
        str_: DirectHandle_String_,
        begin: u32,
        length: u32,
    ) -> Handle_String_ {
        let mut one_byte = false;
        {
            let no_gc = DisallowGarbageCollection::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut flat, str_.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
            if String__FlatContent::IsOneByte(&raw const flat) {
                one_byte = true;
            } else {
                one_byte = String_::IsOneByte(
                    String__FlatContent::ToUC16Vector(&raw const flat).data().offset(begin as isize),
                    length,
                );
            }
        }
        if one_byte {
            let result: Handle_SeqOneByteString =
                FactoryBase_Factory::NewRawSharedOneByteString(this as *mut FactoryBase_Factory, length)
                    .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.op_deref().base,
                SharedFlag::base_new_bool_ref_758fd(true),
            ));
            let dest = SeqOneByteString::GetChars(result.op_arrow().op_arrow(), no_gc);
            String_::WriteToFlat_u8(str_.op_deref(), dest, begin, length);
            Handle_String_::new_SeqOneByteString(result)
        } else {
            let result: Handle_SeqTwoByteString =
                FactoryBase_Factory::NewRawSharedTwoByteString(this as *mut FactoryBase_Factory, length)
                    .ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.op_deref().base,
                SharedFlag::base_new_bool_ref_758fd(true),
            ));
            let dest = SeqTwoByteString::GetChars(result.op_arrow().op_arrow(), no_gc);
            String_::WriteToFlat_u16(str_.op_deref(), dest, begin, length);
            Handle_String_::new_SeqTwoByteString(result)
        }
    }

    pub unsafe fn NewProperSubString(
        this: *mut Self,
        mut str_: DirectHandle_String_,
        begin: u32,
        end: u32,
    ) -> Handle_String_ {
        str_ = String_::Flatten_String__DirectHandle(Self::isolate(this), str_, allocation_type::kYoung);
        if begin >= end {
            return Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                this as *mut FactoryBase_Factory,
            ));
        }
        let length: u32 = end.wrapping_sub(begin);
        if length == 1 {
            return FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                this as *mut FactoryBase_Factory,
                String_::Get(str_.op_arrow().op_arrow().op_arrow(), begin),
            );
        }
        if length == 2 {
            // Optimization for 2-byte strings often used as keys in a decompression
            // dictionary.  Check whether we already have the string in the string
            // table to prevent creation of many unnecessary strings.
            let c1 = String_::Get(str_.op_arrow().op_arrow().op_arrow(), begin);
            let c2 = String_::Get(str_.op_arrow().op_arrow().op_arrow(), begin.wrapping_add(1));
            return FactoryBase_Factory::MakeOrFindTwoCharacterString(this as *mut FactoryBase_Factory, c1, c2);
        }
        if !FlagValues::string_slices.to_bool() || length < SlicedString::kMinLength {
            return Self::NewCopiedSubstring(this, str_, begin, length);
        }
        let mut offset = begin as i32;
        if IsSlicedString_Tagged_HeapObject(str_.op_deref().base) {
            let slice = Cast_SlicedString_7838(str_, SourceLocation::CurrentIfDebug());
            str_ = direct_handle_String_(
                SlicedString::parent(slice.op_arrow().op_arrow().op_arrow()),
                Self::isolate(this),
            );
            offset = offset.wrapping_add(SlicedString::offset(slice.op_arrow().op_arrow().op_arrow()));
        }
        if IsThinString_Tagged_HeapObject(str_.op_deref().base) {
            let thin = Cast_ThinString_String__DirectHandle(str_, SourceLocation::CurrentIfDebug());
            str_ = DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(
                direct_handle_InternalizedString(
                    ThinString::actual(thin.op_arrow().op_arrow().op_arrow()),
                    Self::isolate(this),
                ),
            );
        }
        let map =
            DirectHandle_Map::new_Map(if String_::IsOneByteRepresentation(str_.op_arrow().op_arrow().op_arrow()) {
                FactoryBase_Factory::sliced_one_byte_string_map(this as *mut FactoryBase_Factory)
            } else {
                FactoryBase_Factory::sliced_two_byte_string_map(this as *mut FactoryBase_Factory)
            });
        let slice = Cast_SlicedString_HeapObject_Tagged(
            Self::New(this, map, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        Name::set_raw_hash_field(&raw mut (*slice.op_arrow()).base.base, Name::kEmptyHashField as u32);
        String_::set_length(slice.op_arrow() as *mut String_, length);
        SlicedString::set_parent(slice.op_arrow(), str_.op_deref(), UPDATE_WRITE_BARRIER);
        SlicedString::set_offset(slice.op_arrow(), offset);
        Handle_String_::new_SlicedString(handle_SlicedString(slice, Self::isolate(this)))
    }

    pub unsafe fn NewExternalStringFromOneByte(
        this: *mut Self,
        resource: *mut String__ExternalOneByteStringResource,
    ) -> MaybeHandle_String_ {
        let length: usize =
            ((**(resource as *const *const String__ExternalOneByteStringResource_vtable)).length)(resource);
        if length > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if length == 0 {
            return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                this as *mut FactoryBase_Factory,
            ));
        }
        let map = DirectHandle_Map::new_Map(
            if ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                resource as *const String__ExternalStringResourceBase,
            ) {
                FactoryBase_Factory::external_one_byte_string_map(this as *mut FactoryBase_Factory)
            } else {
                FactoryBase_Factory::uncached_external_one_byte_string_map(this as *mut FactoryBase_Factory)
            },
        );
        let wrapper = ExternalStringResourceWrapper::New(Self::isolate(this));
        let external_string = Cast_5651(Self::New(this, map, allocation_type::kOld), SourceLocation::CurrentIfDebug());
        ExternalString::InitPointerTableFields(external_string.op_arrow() as *mut ExternalString, Self::isolate(this));
        String_::set_length(&raw mut (*external_string.op_arrow()).base.base.base, length as u32);
        Name::set_raw_hash_field(
            &raw mut (*external_string.op_arrow()).base.base.base.base,
            Name::kEmptyHashField as u32,
        );
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(
            external_string.op_arrow() as *mut ExternalString,
            Self::isolate(this),
            wrapper,
        );
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            Tagged_String_::new_ExternalOneByteString(external_string),
        );
        MaybeHandle_String_::new_String_(Handle_String_::new_Tagged_String__Isolate_ptr(
            Tagged_String_::new_ExternalOneByteString(external_string),
            Self::isolate(this),
        ))
    }

    pub unsafe fn NewExternalStringFromTwoByte(
        this: *mut Self,
        resource: *mut String__ExternalStringResource,
    ) -> MaybeHandle_String_ {
        let length: usize = ((**(resource as *const *const String__ExternalStringResource_vtable)).length)(resource);
        if length > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if length == 0 {
            return MaybeHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                this as *mut FactoryBase_Factory,
            ));
        }
        let map = DirectHandle_Map::new_Map(
            if ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                resource as *const String__ExternalStringResourceBase,
            ) {
                FactoryBase_Factory::external_two_byte_string_map(this as *mut FactoryBase_Factory)
            } else {
                FactoryBase_Factory::uncached_external_two_byte_string_map(this as *mut FactoryBase_Factory)
            },
        );
        let wrapper = ExternalStringResourceWrapper::New(Self::isolate(this));
        let string = Cast_b925(Self::New(this, map, allocation_type::kOld), SourceLocation::CurrentIfDebug());
        ExternalString::InitPointerTableFields(string.op_arrow() as *mut ExternalString, Self::isolate(this));
        String_::set_length(&raw mut (*string.op_arrow()).base.base.base, length as u32);
        Name::set_raw_hash_field(&raw mut (*string.op_arrow()).base.base.base.base, Name::kEmptyHashField as u32);
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(string.op_arrow() as *mut ExternalString, Self::isolate(this), wrapper);
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            Tagged_String_::new_ExternalTwoByteString(string),
        );
        MaybeHandle_String_::new_ExternalTwoByteString(Handle_ExternalTwoByteString::new_Tagged_ExternalTwoByteString(
            string,
            Self::isolate(this),
        ))
    }

    pub unsafe fn NewJSStringIterator(this: *mut Self, string: Handle_String_) -> DirectHandle_JSStringIterator {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::initial_string_iterator_map(
                Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let flat_string = DirectHandle_String_::new_String_(String_::Flatten_String__Handle(
            Self::isolate(this),
            string,
            allocation_type::kYoung,
        ));
        let iterator = DirectHandle_JSStringIterator::new_JSStringIterator(Cast_JSStringIterator_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let raw: Tagged_JSStringIterator = iterator.op_deref();
        JSStringIterator::set_string(raw.op_arrow(), flat_string.op_deref(), UPDATE_WRITE_BARRIER);
        JSStringIterator::set_index(raw.op_arrow(), 0);
        iterator
    }

    pub unsafe fn NewSymbolInternal(
        this: *mut Self,
        kind: PrivateSymbolKind,
        allocation: AllocationType,
    ) -> Tagged_Symbol {
        // Statically ensure that it is safe to allocate symbols in paged spaces.
        let symbol = Cast_Symbol_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size_of::<Symbol>() as i32,
                allocation,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).symbol_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Generate a random hash value.
        let hash = Isolate::GenerateIdentityHash(Self::isolate(this), BitField_u32_2_30::kMax);
        Name::set_raw_hash_field(
            symbol.op_arrow() as *mut Name,
            Name::CreateHashFieldValue(hash as u32, name_hash_field_type::kHash),
        );
        if ReadOnlyHeap::roots_init_complete(Isolate::read_only_heap(Self::isolate(this))) {
            Symbol::set_description(
                symbol.op_arrow(),
                Tagged_Union_String__Undefined::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
                SKIP_WRITE_BARRIER,
            );
        } else {
            // Can't use setter during bootstrapping as its typecheck tries to access
            // the roots table before it is initialized.
            TaggedMember_Union_String__Undefined::store(
                &raw mut (*symbol.op_arrow()).description_,
                &raw mut (*symbol.op_deref()).base.base.base,
                Tagged_Union_String__Undefined::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
                SKIP_WRITE_BARRIER,
            );
        }
        Symbol::set_flags(symbol.op_arrow(), Symbol_Flags::new(0));
        Symbol::set_private_symbol_kind(symbol.op_arrow(), kind);
        symbol
    }

    pub unsafe fn NewSymbol(this: *mut Self, allocation: AllocationType) -> Handle_Symbol {
        handle_Symbol(Self::NewSymbolInternal(this, private_symbol_kind::kPublic, allocation), Self::isolate(this))
    }

    pub unsafe fn NewPrivateSymbol(this: *mut Self, allocation: AllocationType) -> Handle_Symbol {
        let symbol = Self::NewSymbolInternal(this, private_symbol_kind::kInternal, allocation);
        handle_Symbol(symbol, Self::isolate(this))
    }

    pub unsafe fn NewPrivateNameSymbol(this: *mut Self, name: DirectHandle_String_) -> DirectHandle_Symbol {
        let symbol = Self::NewSymbolInternal(this, private_symbol_kind::kFieldName, allocation_type::kOld);
        Symbol::set_description(
            symbol.op_arrow(),
            Tagged_Union_String__Undefined::new_String_(name.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        direct_handle_Symbol(symbol, Self::isolate(this))
    }

    pub unsafe fn NewPrivateBrandSymbol(this: *mut Self, name: DirectHandle_String_) -> DirectHandle_Symbol {
        let symbol = Self::NewSymbolInternal(this, private_symbol_kind::kBrand, allocation_type::kOld);
        Symbol::set_description(
            symbol.op_arrow(),
            Tagged_Union_String__Undefined::new_String_(name.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        direct_handle_Symbol(symbol, Self::isolate(this))
    }

    pub unsafe fn NewContextInternal(
        this: *mut Self,
        map: DirectHandle_Map,
        size: i32,
        variadic_part_length: i32,
        allocation: AllocationType,
    ) -> Tagged_Context {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            size,
            allocation,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let context = Cast_Context_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        Context::set_length(context.op_arrow(), variadic_part_length);
        if size > Context::kTodoHeaderSize {
            let start = HeapObject::RawField(context.op_arrow() as *const HeapObject, Context::kTodoHeaderSize);
            let end = HeapObject::RawField(context.op_arrow() as *const HeapObject, size);
            let slot_count: usize = end.base.op_sub_SlotBase_CompressedObjectSlot_u32_4_ref(start.base);
            MemsetTagged_CompressedObjectSlot(
                start.base,
                Tagged_MaybeObject::new_Undefined(
                    FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref(),
                ),
                slot_count,
            );
        }
        context
    }

    // Creates new maps and new native context and wires them up.
    //
    // +-+------------->|NativeContext|
    // | |                    |
    // | |                   map
    // | |                    v
    // | |              |context_map| <Map(NATIVE_CONTEXT_TYPE)>
    // | |                  |   |
    // | +--native_context--+  map
    // |                        v
    // |   +------->|contextful_meta_map| <Map(MAP_TYPE)>
    // |   |             |      |
    // |   +-----map-----+      |
    // |                        |
    // +-----native_context-----+
    //
    pub unsafe fn NewNativeContext(this: *mut Self) -> Handle_NativeContext {
        // All maps that belong to this new native context will have this meta map.
        // The native context does not exist yet, so create the map as contextless
        // for now.
        let contextful_meta_map = DirectHandle_Map::new_Map(Self::NewContextlessMap(
            this,
            MAP_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        HeapObject::set_map(
            contextful_meta_map.op_arrow().op_arrow().op_arrow() as *mut HeapObject,
            Self::isolate(this),
            contextful_meta_map.op_deref(),
        );
        let context_map = Self::NewMapWithMetaMap(
            this,
            contextful_meta_map,
            NATIVE_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    c"NewNativeContext".as_ptr(),
                    DirectHandle_Map::new_Map(FactoryBase_Factory::meta_map(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                    )),
                    contextful_meta_map,
                    c"contextful meta map".as_ptr(),
                    DirectHandle_HeapObject::new(),
                );
            }
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    c"NewNativeContext".as_ptr(),
                    DirectHandle_Map::new_Map(FactoryBase_Factory::meta_map(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory
                    )),
                    context_map,
                    c"native context map".as_ptr(),
                    DirectHandle_HeapObject::new(),
                );
            }
        }
        let context = Cast_NativeContext_Context_Tagged(
            Self::NewContextInternal(
                this,
                context_map,
                NativeContext::kSize as i32,
                Context::NATIVE_CONTEXT_SLOTS as i32,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Map::set_native_context(contextful_meta_map.op_arrow().op_arrow().op_arrow(), context, UPDATE_WRITE_BARRIER);
        Map::set_native_context(context_map.op_arrow().op_arrow().op_arrow(), context, UPDATE_WRITE_BARRIER);
        Context::set_meta_map(context.op_arrow() as *mut Context, contextful_meta_map.op_deref());
        Context::set_scope_info(
            context.op_arrow() as *mut Context,
            FactoryBase_Factory::native_scope_info(this as *mut FactoryBase_Factory).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_previous(context.op_arrow() as *mut Context, Tagged_Context::new(), UPDATE_WRITE_BARRIER);
        Context::set_extension(
            context.op_arrow() as *mut Context,
            FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref().base,
            UPDATE_WRITE_BARRIER,
        );
        Context::set_errors_thrown(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_is_wasm_js_installed(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_is_wasm_jspi_installed(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_math_random_index(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_serialized_objects(
            context.op_arrow() as *mut Context,
            FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref().base,
        );
        NativeContext::init_microtask_queue(
            context.op_arrow(),
            IsolateForPointerCompression::new_Isolate(Self::isolate(this)),
            std::ptr::null_mut::<MicrotaskQueue>(),
        );
        Context::set_retained_maps(
            context.op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::empty_weak_array_list(this as *mut FactoryBase_Factory).op_deref().base.base,
            ),
        );
        handle_NativeContext(context, Self::isolate(this))
    }

    pub unsafe fn NewScriptContext(
        this: *mut Self,
        outer: DirectHandle_NativeContext,
        scope_info: DirectHandle_ScopeInfo,
    ) -> DirectHandle_Context {
        let variadic_part_length = ScopeInfo::ContextLength(scope_info.op_arrow().op_arrow().op_arrow());
        let context = Self::NewContextInternal(
            this,
            direct_handle_Map(
                Context::script_context_map(outer.op_arrow().op_arrow().op_arrow() as *const Context),
                Self::isolate(this),
            ),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kOld,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), UPDATE_WRITE_BARRIER);
        Context::set_previous(
            context.op_arrow(),
            Tagged_Context::new_NativeContext(outer.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        direct_handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewScriptContextTable(this: *mut Self) -> Handle_ScriptContextTable {
        ScriptContextTable::New(
            Self::isolate(this),
            Factory_NewScriptContextTable_kInitialCapacity,
            allocation_type::kYoung,
        )
    }
}

pub const Factory_NewScriptContextTable_kInitialCapacity: u32 = 0;

impl Factory {
    pub unsafe fn NewModuleContext(
        this: *mut Self,
        module: DirectHandle_SourceTextModule,
        outer: DirectHandle_NativeContext,
        scope_info: DirectHandle_ScopeInfo,
    ) -> DirectHandle_Context {
        let variadic_part_length = ScopeInfo::ContextLength(scope_info.op_arrow().op_arrow().op_arrow());
        let context = Self::NewContextInternal(
            this,
            DirectHandle_Map::new_Map(Isolate::module_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kOld,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), UPDATE_WRITE_BARRIER);
        Context::set_previous(
            context.op_arrow(),
            Tagged_Context::new_NativeContext(outer.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context.op_arrow(), module.op_deref().base, UPDATE_WRITE_BARRIER);
        direct_handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewFunctionContext(
        this: *mut Self,
        outer: DirectHandle_Context,
        scope_info: DirectHandle_ScopeInfo,
    ) -> DirectHandle_Context {
        let mut map = DirectHandle_Map::new();
        match ScopeInfo::scope_type(scope_info.op_arrow().op_arrow().op_arrow()) as i32 {
            2 /* EVAL_SCOPE */ => {
                map = DirectHandle_Map::new_Map(Isolate::eval_context_map(Self::isolate(this)));
            }
            5 /* FUNCTION_SCOPE */ => {
                map = DirectHandle_Map::new_Map(Isolate::function_context_map(Self::isolate(this)));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let variadic_part_length = ScopeInfo::ContextLength(scope_info.op_arrow().op_arrow().op_arrow());
        let context = Self::NewContextInternal(
            this,
            map,
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), UPDATE_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), outer.op_deref(), UPDATE_WRITE_BARRIER);
        direct_handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewCatchContext(
        this: *mut Self,
        previous: DirectHandle_Context,
        scope_info: DirectHandle_ScopeInfo,
        thrown_object: DirectHandle_Object,
    ) -> DirectHandle_Context {
        // TODO(ishell): Take the details from CatchContext class.
        let variadic_part_length: i32 = Context::MIN_CONTEXT_SLOTS as i32 + 1;
        let context = Self::NewContextInternal(
            this,
            DirectHandle_Map::new_Map(Isolate::catch_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.op_deref(), SKIP_WRITE_BARRIER);
        Context::SetNoCell(
            context.op_arrow(),
            Context::THROWN_OBJECT_INDEX as i32,
            thrown_object.op_deref(),
            SKIP_WRITE_BARRIER,
        );
        direct_handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewDebugEvaluateContext(
        this: *mut Self,
        previous: DirectHandle_Context,
        scope_info: DirectHandle_ScopeInfo,
        extension: DirectHandle_JSReceiver,
        wrapped: DirectHandle_Context,
    ) -> Handle_Context {
        let ext: DirectHandle_HeapObject = if extension.is_null() {
            DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Undefined_Handle(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory),
                SourceLocation::CurrentIfDebug(),
            ))
        } else {
            Cast_HeapObject_1098(extension, SourceLocation::CurrentIfDebug())
        };
        // TODO(ishell): Take the details from DebugEvaluateContextContext class.
        let variadic_part_length: i32 = Context::MIN_CONTEXT_EXTENDED_SLOTS as i32 + 1;
        let context = Self::NewContextInternal(
            this,
            DirectHandle_Map::new_Map(Isolate::debug_evaluate_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.op_deref(), SKIP_WRITE_BARRIER);
        Context::set_extension(context.op_arrow(), ext.op_deref(), SKIP_WRITE_BARRIER);
        if !wrapped.is_null() {
            Context::SetNoCell(
                context.op_arrow(),
                Context::WRAPPED_CONTEXT_INDEX as i32,
                Tagged_Object::new_TaggedImpl_1_usize(wrapped.op_deref().base.base),
                SKIP_WRITE_BARRIER,
            );
        }
        handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewWithContext(
        this: *mut Self,
        previous: DirectHandle_Context,
        scope_info: DirectHandle_ScopeInfo,
        extension: DirectHandle_JSReceiver,
    ) -> Handle_Context {
        // TODO(ishell): Take the details from WithContext class.
        let variadic_part_length = Context::MIN_CONTEXT_EXTENDED_SLOTS as i32;
        let context = Self::NewContextInternal(
            this,
            DirectHandle_Map::new_Map(Isolate::with_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.op_deref(), SKIP_WRITE_BARRIER);
        Context::set_extension(context.op_arrow(), extension.op_deref().base, SKIP_WRITE_BARRIER);
        handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewBlockContext(
        this: *mut Self,
        previous: DirectHandle_Context,
        scope_info: DirectHandle_ScopeInfo,
    ) -> DirectHandle_Context {
        let variadic_part_length = ScopeInfo::ContextLength(scope_info.op_arrow().op_arrow().op_arrow());
        let context = Self::NewContextInternal(
            this,
            DirectHandle_Map::new_Map(Isolate::block_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.op_deref(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.op_deref(), SKIP_WRITE_BARRIER);
        direct_handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewBuiltinContext(
        this: *mut Self,
        native_context: DirectHandle_NativeContext,
        variadic_part_length: i32,
    ) -> DirectHandle_Context {
        let context = Self::NewContextInternal(
            this,
            DirectHandle_Map::new_Map(Isolate::function_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(
            context.op_arrow(),
            Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(Self::read_only_roots(this).empty_scope_info()),
            SKIP_WRITE_BARRIER,
        );
        Context::set_previous(
            context.op_arrow(),
            Tagged_Context::new_NativeContext(native_context.op_deref()),
            SKIP_WRITE_BARRIER,
        );
        direct_handle_Context(context, Self::isolate(this))
    }

    pub unsafe fn NewContextCell(
        this: *mut Self,
        value: DirectHandle_JSAny,
        allocation_type: AllocationType,
    ) -> DirectHandle_ContextCell {
        let cell = Cast_ContextCell_HeapObject_Tagged(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::context_cell_map(this as *mut FactoryBase_Factory)),
                allocation_type,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        ContextCell::set_tagged_value(cell.op_arrow(), value.op_deref(), SKIP_WRITE_BARRIER);
        ContextCell::set_dependent_code(
            cell.op_arrow(),
            DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this))),
            SKIP_WRITE_BARRIER,
        );
        ContextCell::set_float64_value(cell.op_arrow(), 0.0);
        ContextCell::set_state(cell.op_arrow(), ContextCell::kConst);
        direct_handle_ContextCell(cell, Self::isolate(this))
    }

    pub unsafe fn NewAliasedArgumentsEntry(
        this: *mut Self,
        mut aliased_context_slot: i32,
    ) -> DirectHandle_AliasedArgumentsEntry {
        FactoryBase_Factory::New_AliasedArgumentsEntry_0_i32_ref(
            this as *mut FactoryBase_Factory,
            &raw mut aliased_context_slot,
        )
    }

    pub unsafe fn NewAccessorInfo(this: *mut Self) -> DirectHandle_AccessorInfo {
        let info = Cast_AccessorInfo_HeapObject_Tagged(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::accessor_info_map(this as *mut FactoryBase_Factory)),
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        AccessorInfo::set_data(
            info.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref().base.base,
            ),
            SKIP_WRITE_BARRIER,
        );
        AccessorInfo::set_name(
            info.op_arrow(),
            Tagged_Name::new_InternalizedString(
                FactoryBase_Factory::empty_string(this as *mut FactoryBase_Factory).op_deref(),
            ),
            SKIP_WRITE_BARRIER,
        );
        // Must clear the flags, it was initialized as undefined.
        AccessorInfo::set_flags(info.op_arrow(), AccessorInfo_Flags::new());
        AccessorInfo::set_is_sloppy(info.op_arrow(), true);
        AccessorInfo::set_initial_property_attributes(info.op_arrow(), NONE);
        AccessorInfo::init_getter(info.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), kNullAddress);
        AccessorInfo::init_setter(info.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), kNullAddress);
        AccessorInfo::clear_padding(info.op_arrow());
        direct_handle_AccessorInfo(info, Self::isolate(this))
    }

    pub unsafe fn NewAccessCheckInfo(this: *mut Self) -> DirectHandle_AccessCheckInfo {
        FactoryBase_Factory::New_AccessCheckInfo_1(this as *mut FactoryBase_Factory)
    }

    pub unsafe fn NewInterceptorInfo(
        this: *mut Self,
        kind: InterceptorKind,
        allocation: AllocationType,
    ) -> DirectHandle_InterceptorInfo {
        let info = Cast_InterceptorInfo_77c6(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::interceptor_info_map(this as *mut FactoryBase_Factory)),
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        InterceptorInfo::set_data(
            info.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        InterceptorInfo::set_flags(
            info.op_arrow(),
            InterceptorInfo_Flags::new().with_named(kind == interceptor_kind::kNamed),
        );
        InterceptorInfo::clear_padding(info.op_arrow());
        InterceptorInfo::init_named_getter(info.op_arrow());
        InterceptorInfo::init_named_setter(info.op_arrow());
        InterceptorInfo::init_named_query(info.op_arrow());
        InterceptorInfo::init_named_descriptor(info.op_arrow());
        InterceptorInfo::init_named_deleter(info.op_arrow());
        InterceptorInfo::init_named_enumerator(info.op_arrow());
        InterceptorInfo::init_named_definer(info.op_arrow());
        InterceptorInfo::init_indexed_index_of(info.op_arrow());
        InterceptorInfo::init_indexed_iterable_to_list(info.op_arrow());
        direct_handle_InterceptorInfo(info, Self::isolate(this))
    }

    pub unsafe fn NewErrorStackData(
        this: *mut Self,
        mut raw_data_for_call_site_infos_or_formatted_stack: DirectHandle_f31b,
        mut stack_trace: DirectHandle_StackTraceInfo,
    ) -> DirectHandle_ErrorStackData {
        FactoryBase_Factory::New_ErrorStackData_0_d1b3(
            this as *mut FactoryBase_Factory,
            &raw mut raw_data_for_call_site_infos_or_formatted_stack,
            &raw mut stack_trace,
        )
    }

    pub unsafe fn ProcessNewScript(this: *mut Self, script: DirectHandle_Script, script_event_type: ScriptEventType) {
        let script_id = Script::id(script.op_arrow().op_arrow().op_arrow());
        if script_id != Script::kTemporaryScriptId {
            let mut scripts = DirectHandle_WeakArrayList::new_WeakArrayList(Self::script_list(this));
            scripts = WeakArrayList::Append(
                Self::isolate(this),
                scripts,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Script_DirectHandle_Script(script)),
                allocation_type::kOld,
            );
            Heap::set_script_list(Isolate::heap(Self::isolate(this)), scripts.op_deref());
        }
        if IsString_Tagged_HeapObject(Script::source(script.op_arrow().op_arrow().op_arrow()).base)
            && Isolate::NeedsSourcePositions(Self::isolate(this))
        {
            Script::InitLineEnds(Self::isolate(this), script);
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::ScriptEvent(Isolate::v8_file_logger(Self::isolate(this)), script_event_type, script_id);
        }
    }

    pub unsafe fn CloneScript(
        this: *mut Self,
        mut script: DirectHandle_Script,
        mut source: DirectHandle_String_,
    ) -> Handle_Script {
        let mut script_id = Isolate::GetNextScriptId(Self::isolate(this));
        let new_script_handle = indirect_handle_Script(
            FactoryBase_Factory::New_Script_1_8b4b(
                this as *mut FactoryBase_Factory,
                &raw mut script,
                &raw mut source,
                &raw mut script_id,
            ),
            Self::isolate(this),
        );
        Self::ProcessNewScript(this, DirectHandle_Script::new_Script(new_script_handle), script_event_type::kCreate);
        new_script_handle
    }

    pub unsafe fn NewCallableTask(
        this: *mut Self,
        mut callable: DirectHandle_JSReceiver,
        mut context: DirectHandle_NativeContext,
    ) -> DirectHandle_CallableTask {
        FactoryBase_Factory::New_CallableTask_0_2da2(
            this as *mut FactoryBase_Factory,
            &raw mut callable,
            &raw mut context,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data(Self::isolate(this))),
        )
    }

    pub unsafe fn NewCallbackTask(
        this: *mut Self,
        mut callback: DirectHandle_Foreign,
        mut data: DirectHandle_Object,
    ) -> DirectHandle_CallbackTask {
        FactoryBase_Factory::New_CallbackTask_0_2e50(
            this as *mut FactoryBase_Factory,
            &raw mut callback,
            &raw mut data,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data(Self::isolate(this))),
        )
    }

    pub unsafe fn NewPromiseResolveThenableJobTask(
        this: *mut Self,
        mut promise_to_resolve: DirectHandle_JSPromise,
        mut thenable: DirectHandle_JSReceiver,
        mut then: DirectHandle_JSReceiver,
        mut context: DirectHandle_Context,
    ) -> DirectHandle_PromiseResolveThenableJobTask {
        FactoryBase_Factory::New_4b2a(
            this as *mut FactoryBase_Factory,
            &raw mut promise_to_resolve,
            &raw mut thenable,
            &raw mut then,
            &raw mut context,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data(Self::isolate(this))),
        )
    }

    pub unsafe fn NewWasmTrustedInstanceData(this: *mut Self) -> DirectHandle_WasmTrustedInstanceData {
        let result = TrustedCast_e47e(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                WasmTrustedInstanceData::kSize as i32,
                allocation_type::kTrusted,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).wasm_trusted_instance_data_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Published after fields are initialized on the caller side.
        ExposedTrustedObject::InitDontPublish(result.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        let mut begin_1 = array_u16_13::begin(WasmTrustedInstanceData_kTaggedFieldOffsets.p());
        let end_1 = array_u16_13::end(WasmTrustedInstanceData_kTaggedFieldOffsets.p());
        while !__Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc(begin_1, end_1) {
            let offset = *begin_1.op_deref() as i32;
            HeapObject::RawField(&raw const (*result.op_arrow()).base.base.base, offset).store(
                Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).undefined_value().base.base.base),
            );
            __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = array_u16_8::begin(WasmTrustedInstanceData_kProtectedFieldOffsets.p());
        let end_2 = array_u16_8::end(WasmTrustedInstanceData_kProtectedFieldOffsets.p());
        while !__Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc(begin_2, end_2) {
            let offset = *begin_2.op_deref() as i32;
            TrustedObject::ClearProtectedPointerField(&raw mut (*result.op_arrow()).base.base, offset);
            __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut begin_2);
        }
        direct_handle_WasmTrustedInstanceData(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmDispatchTable(
        this: *mut Self,
        length: i32,
        table_type: CanonicalValueType,
    ) -> DirectHandle_WasmDispatchTable {
        let _cmp = CmpLEImpl_i32_i32(length, WasmDispatchTable::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= WasmDispatchTable::kMaxLength");
        let mut offheap_data = DirectHandle_0426::new();
        if length > 0 {
            // TODO(jkummerow): Any chance to get a better estimate?
            let estimated_offheap_size: usize = 0;
            offheap_data = TrustedManaged_WasmDispatchTableData::From(
                Self::isolate(this),
                estimated_offheap_size,
                make_shared_WasmDispatchTableData_0(),
            );
        }
        let bytes = WasmDispatchTable::SizeFor(length);
        let result = UncheckedCast_WasmDispatchTable_HeapObject_Tagged_HeapObject(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                bytes,
                allocation_type::kTrusted,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).wasm_dispatch_table_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
        );
        HeapObject::WriteField_i32(
            &raw const (*result.op_arrow()).base.base.base,
            WasmDispatchTable::kLengthOffset,
            length,
        );
        HeapObject::WriteField_i32(
            &raw const (*result.op_arrow()).base.base.base,
            WasmDispatchTable::kCapacityOffset,
            length,
        );
        if length > 0 {
            WasmDispatchTable::set_protected_offheap_data(
                result.op_arrow(),
                offheap_data.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            WasmDispatchTable::clear_protected_offheap_data(result.op_arrow());
        }
        WasmDispatchTable::set_protected_uses(
            result.op_arrow(),
            Self::empty_protected_weak_fixed_array(this).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmDispatchTable::set_table_type(result.op_arrow(), table_type);
        for i in 0..length {
            WasmDispatchTable::Clear(result.op_arrow(), i, WasmDispatchTable::kNewEntry);
        }
        ExposedTrustedObject::InitAndPublish(result.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        direct_handle_WasmDispatchTable(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmDispatchTableForImports(
        this: *mut Self,
        length: i32,
    ) -> DirectHandle_WasmDispatchTableForImports {
        let _cmp = CmpLEImpl_i32_i32(length, WasmDispatchTableForImports::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= WasmDispatchTableForImports::kMaxLength");
        // Very rough estimate: half the imports need wrappers, each wrapper needs
        // an entry in a std::unordered_map<int, std::shared_ptr<...>>, the map
        // is probably about half full.
        let kPerEntrySize: usize =
            size_of::<i32>() + size_of::<shared_ptr_WasmWrapperHandle>() + 2 * size_of::<*mut rt::c_void>();
        let estimated_offheap_size: usize = (length as usize).wrapping_mul(kPerEntrySize);
        let offheap_data = TrustedManaged_WasmDispatchTableData::From(
            Self::isolate(this),
            estimated_offheap_size,
            make_shared_WasmDispatchTableData_0(),
        );
        let bytes = WasmDispatchTableForImports::SizeFor(length);
        let result = UncheckedCast_61b5(FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            bytes,
            allocation_type::kTrusted,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).wasm_dispatch_table_for_imports_map()),
            kTaggedAligned,
            AllocationHint::new(),
        ));
        HeapObject::WriteField_i32(
            &raw const (*result.op_arrow()).base.base,
            WasmDispatchTableForImports::kLengthOffset,
            length,
        );
        WasmDispatchTableForImports::set_protected_offheap_data(
            result.op_arrow(),
            offheap_data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        for i in 0..length {
            WasmDispatchTableForImports::Clear(result.op_arrow(), i, WasmDispatchTable::kNewEntry);
        }
        direct_handle_WasmDispatchTableForImports(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmTypeInfo(
        this: *mut Self,
        type_: CanonicalValueType,
        element_type: CanonicalValueType,
        opt_parent: DirectHandle_Map,
        num_supertypes: i32,
        shared: SharedFlag,
    ) -> DirectHandle_WasmTypeInfo {
        // We allocate WasmTypeInfo objects in old space for two reasons:
        // (1) They are referenced by Maps, which are assumed to be long-lived,
        //     so allocating the WTI in old space is a bit more efficient.
        // (2) The object visitors need to read the WasmTypeInfo to find tagged
        //     fields in Wasm structs; in the middle of a GC cycle that's only
        //     safe to do if the WTI is in old space.
        //
        // We round up the requested number of supertypes to
        // kMinimumSupertypeArraySize, so that generated code can skip the bounds
        // check when the index is statically known to be sufficiently small.
        // {num_supertypes-1} supertypes will be copied from {opt_parent}'s
        // supertypes list, then {opt_parent} is appended.
        let min_supertypes = kMinimumSupertypeArraySize as i32;
        let actual_supertypes: i32 = min_supertypes.max(num_supertypes);
        let map: Tagged_Map = FactoryBase_Factory::wasm_type_info_map(this as *mut FactoryBase_Factory).op_deref();
        let result = Cast_WasmTypeInfo_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                WasmTypeInfo::SizeFor(actual_supertypes),
                if *SharedFlag::to_bool_ref(&raw const shared) {
                    allocation_type::kSharedOld
                } else {
                    allocation_type::kOld
                },
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.base, shared));
        WasmTypeInfo::set_supertypes_length(result.op_arrow(), actual_supertypes);
        let mut i: i32 = 0;
        if !opt_parent.is_null() {
            let parent_type_info = Map::wasm_type_info(opt_parent.op_arrow().op_arrow().op_arrow());
            while i < num_supertypes.wrapping_sub(1) {
                WasmTypeInfo::set_supertypes(
                    result.op_arrow(),
                    i,
                    WasmTypeInfo::supertypes_i32(parent_type_info.op_arrow(), i),
                    UPDATE_WRITE_BARRIER,
                );
                i = i.wrapping_add(1);
            }
            WasmTypeInfo::set_supertypes(
                result.op_arrow(),
                i,
                Tagged_Object::new_TaggedImpl_1_usize(opt_parent.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        while i < actual_supertypes {
            WasmTypeInfo::set_supertypes(
                result.op_arrow(),
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref().base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        WasmTypeInfo::set_canonical_type(result.op_arrow(), type_.base.raw_bit_field());
        WasmTypeInfo::set_canonical_element_type(result.op_arrow(), element_type.base.raw_bit_field());
        direct_handle_WasmTypeInfo(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmImportData(
        this: *mut Self,
        callable: DirectHandle_HeapObject,
        suspend: Suspend,
        importing_instance_data: MaybeDirectHandle_WasmTrustedInstanceData,
        sig: *const CanonicalSig,
    ) -> DirectHandle_WasmImportData {
        let wrapper_budget_cell = DirectHandle_Cell::new_Cell(Self::NewCell_Tagged_Smi(
            this,
            Smi::FromInt((*v8_flags.p()).wasm_wrapper_tiering_budget.to_i32()),
        ));
        let map: Tagged_Map = FactoryBase_Factory::wasm_import_data_map(this as *mut FactoryBase_Factory).op_deref();
        let result = TrustedCast_WasmImportData_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WasmImportData::set_native_context(
            result.op_arrow(),
            Isolate::native_context(Self::isolate(this)).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_callable(
            result.op_arrow(),
            Tagged_Union_JSReceiver_Undefined::new_Union_Undefined_JSReceiver(Cast_b645(
                callable.op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_suspend(result.op_arrow(), suspend);
        if importing_instance_data.is_null() {
            WasmImportData::clear_importing_instance_data(result.op_arrow());
        } else {
            WasmImportData::set_importing_instance_data(
                result.op_arrow(),
                importing_instance_data.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        WasmImportData::set_wrapper_budget(result.op_arrow(), wrapper_budget_cell.op_deref(), UPDATE_WRITE_BARRIER);
        WasmImportData::set_sig(result.op_arrow(), sig);
        direct_handle_WasmImportData(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmFastApiCallData(
        this: *mut Self,
        signature: DirectHandle_HeapObject,
        callback_data: DirectHandle_Object,
    ) -> DirectHandle_WasmFastApiCallData {
        let map: Tagged_Map =
            FactoryBase_Factory::wasm_fast_api_call_data_map(this as *mut FactoryBase_Factory).op_deref();
        let result = Cast_685a(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kOld,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WasmFastApiCallData::set_signature(result.op_arrow(), signature.op_deref(), UPDATE_WRITE_BARRIER);
        WasmFastApiCallData::set_callback_data(result.op_arrow(), callback_data.op_deref(), UPDATE_WRITE_BARRIER);
        WasmFastApiCallData::set_cached_map(
            result.op_arrow(),
            Tagged_Union_Null_Weak_Map::new_ReadOnly_Null(Self::read_only_roots(this).null_value()),
            UPDATE_WRITE_BARRIER,
        );
        direct_handle_WasmFastApiCallData(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmInternalFunction(
        this: *mut Self,
        implicit_arg: DirectHandle_TrustedObject,
        mut function_index: i32,
        mut call_target: WasmCodePointer,
        mut sig: *const CanonicalSig,
    ) -> DirectHandle_WasmInternalFunction {
        FactoryBase_Factory::New_3bec(
            this as *mut FactoryBase_Factory,
            &mut Self::isolate(this),
            &mut TrustedCast_6af8(implicit_arg, SourceLocation::CurrentIfDebug()),
            &raw mut function_index,
            &raw mut call_target,
            &raw mut sig,
        )
    }

    pub unsafe fn NewWasmFuncRef(
        this: *mut Self,
        mut internal_function: DirectHandle_WasmInternalFunction,
        mut rtt: DirectHandle_Map,
    ) -> DirectHandle_WasmFuncRef {
        FactoryBase_Factory::New_WasmFuncRef_1_bca0(
            this as *mut FactoryBase_Factory,
            &raw mut internal_function,
            &raw mut rtt,
        )
    }

    pub unsafe fn NewWasmResumeData(
        this: *mut Self,
        suspender: DirectHandle_WasmSuspenderObject,
        on_resume: OnResume,
    ) -> DirectHandle_WasmResumeData {
        let map: Tagged_Map = FactoryBase_Factory::wasm_resume_data_map(this as *mut FactoryBase_Factory).op_deref();
        let result = Cast_WasmResumeData_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kOld,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WasmResumeData::set_trusted_suspender(result.op_arrow(), suspender.op_deref(), UPDATE_WRITE_BARRIER);
        WasmResumeData::set_on_resume(result.op_arrow(), on_resume);
        direct_handle_WasmResumeData(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmSuspenderObject(this: *mut Self) -> DirectHandle_WasmSuspenderObject {
        let map: Tagged_Map =
            FactoryBase_Factory::wasm_suspender_object_map(this as *mut FactoryBase_Factory).op_deref();
        let suspender = TrustedCast_42fe(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WasmSuspenderObject::set_stack(suspender.op_arrow(), std::ptr::null_mut::<StackMemory>());
        WasmSuspenderObject::clear_parent(suspender.op_arrow());
        WasmSuspenderObject::set_promise(
            suspender.op_arrow(),
            Tagged_Union_JSPromise_Undefined::new_Undefined(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_resume(
            suspender.op_arrow(),
            Tagged_JSObjectOrUndefined::new_Undefined(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_reject(
            suspender.op_arrow(),
            Tagged_JSObjectOrUndefined::new_Undefined(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::InitAndPublish(suspender.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        direct_handle_WasmSuspenderObject(suspender, Self::isolate(this))
    }

    pub unsafe fn NewWasmSuspenderObjectInitialized(this: *mut Self) -> DirectHandle_WasmSuspenderObject {
        let promise = DirectHandle_JSPromise::new_JSPromise(Self::NewJSPromise(this, DirectHandle_Object::new()));
        let suspender = Self::NewWasmSuspenderObject(this);
        WasmSuspenderObject::set_promise(
            suspender.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_JSPromise_Undefined::new_JSPromise(promise.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // Instantiate the callable object which resumes this Suspender. This will be
        // used implicitly as the onFulfilled callback of the returned JS promise.
        let resume_data = Self::NewWasmResumeData(this, suspender, on_resume::kContinue);
        let resume_sfi = Self::NewSharedFunctionInfoForWasmResume(this, resume_data);
        let context = DirectHandle_Context::new_NativeContext(Isolate::native_context(Self::isolate(this)));
        let resume: DirectHandle_JSObject = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, Self::isolate(this), resume_sfi, context);
            DirectHandle_JSObject::new_JSFunction(Factory_JSFunctionBuilder::Build(t_1))
        };
        let reject_data = Self::NewWasmResumeData(Isolate::factory(Self::isolate(this)), suspender, on_resume::kThrow);
        let reject_sfi = Self::NewSharedFunctionInfoForWasmResume(Isolate::factory(Self::isolate(this)), reject_data);
        let reject: DirectHandle_JSObject = {
            rt::local!(t_2, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_2, Self::isolate(this), reject_sfi, context);
            DirectHandle_JSObject::new_JSFunction(Factory_JSFunctionBuilder::Build(t_2))
        };
        WasmSuspenderObject::set_resume(
            suspender.op_arrow().op_arrow().op_arrow(),
            Tagged_JSObjectOrUndefined::new_JSObject(resume.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_reject(
            suspender.op_arrow().op_arrow().op_arrow(),
            Tagged_JSObjectOrUndefined::new_JSObject(reject.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        suspender
    }

    pub unsafe fn NewWasmContinuationObject(
        this: *mut Self,
        stack_obj: DirectHandle_WasmStackObject,
    ) -> DirectHandle_WasmContinuationObject {
        let map: Tagged_Map =
            FactoryBase_Factory::wasm_continuation_object_map(this as *mut FactoryBase_Factory).op_deref();
        let obj = Cast_b1b3(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kYoung,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let cont = DirectHandle_WasmContinuationObject::new(obj, Self::isolate(this));
        WasmContinuationObject::set_stack_obj(
            cont.op_arrow().op_arrow().op_arrow(),
            stack_obj.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        cont
    }

    pub unsafe fn NewWasmStackObject(this: *mut Self, stack: *mut StackMemory) -> DirectHandle_WasmStackObject {
        let map: Tagged_Map = FactoryBase_Factory::wasm_stack_object_map(this as *mut FactoryBase_Factory).op_deref();
        let obj = Cast_WasmStackObject_5782(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kYoung,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let result = DirectHandle_WasmStackObject::new(obj, Self::isolate(this));
        WasmStackObject::init_stack(
            result.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            stack,
        );
        result
    }

    pub unsafe fn NewWasmExportedFunctionData(
        this: *mut Self,
        instance_data: DirectHandle_WasmTrustedInstanceData,
        func_ref: DirectHandle_WasmFuncRef,
        internal_function: DirectHandle_WasmInternalFunction,
        wrapper_budget: i32,
        promise: Promise,
    ) -> DirectHandle_WasmExportedFunctionData {
        let func_index = WasmInternalFunction::function_index(internal_function.op_arrow().op_arrow().op_arrow());
        let wrapper_budget_cell =
            DirectHandle_Cell::new_Cell(Self::NewCell_Tagged_Smi(this, Smi::FromInt(wrapper_budget)));
        let map: Tagged_Map =
            FactoryBase_Factory::wasm_exported_function_data_map(this as *mut FactoryBase_Factory).op_deref();
        let result = TrustedCast_1b07(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WasmFunctionData::set_func_ref(
            result.op_arrow() as *mut WasmFunctionData,
            func_ref.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_internal(
            result.op_arrow() as *mut WasmFunctionData,
            internal_function.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_instance_data(result.op_arrow(), instance_data.op_deref(), UPDATE_WRITE_BARRIER);
        WasmExportedFunctionData::set_function_index(result.op_arrow(), func_index);
        WasmExportedFunctionData::set_wrapper_budget(
            result.op_arrow(),
            wrapper_budget_cell.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // We can't skip the write barrier because Code objects are not immovable.
        WasmExportedFunctionData::set_c_wrapper_code(
            result.op_arrow(),
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), builtin::Illegal).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_packed_args_size(result.op_arrow(), 0);
        WasmFunctionData::set_js_promise_flags(
            result.op_arrow() as *mut WasmFunctionData,
            (BitField_Suspend_0_1::encode(kNoSuspend) | BitField_Promise_1_1::encode(promise)) as i32,
        );
        ExposedTrustedObject::InitAndPublish(&raw mut (*result.op_arrow()).base.base, Self::isolate(this));
        direct_handle_WasmExportedFunctionData(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmCapiFunctionData(
        this: *mut Self,
        call_target: usize,
        embedder_data: DirectHandle_CppGCManagedBase,
        rtt: DirectHandle_Map,
        sig: *const CanonicalSig,
    ) -> DirectHandle_WasmCapiFunctionData {
        let import_data = Self::NewWasmImportData(
            this,
            DirectHandle_HeapObject::new_Undefined(FactoryBase_Factory::undefined_value(
                this as *mut FactoryBase_Factory,
            )),
            kNoSuspend,
            MaybeDirectHandle_WasmTrustedInstanceData::new_WasmTrustedInstanceData(
                DirectHandle_WasmTrustedInstanceData::new(),
            ),
            sig,
        );
        let internal = Self::NewWasmInternalFunction(
            this,
            DirectHandle_TrustedObject::new_WasmImportData(import_data),
            -1,
            WasmCodePointerTable::GetOrCreateHandleForNativeFunction(GetProcessWideWasmCodePointerTable(), call_target),
            sig,
        );
        let func_ref = Self::NewWasmFuncRef(this, internal, rtt);
        // We have no generic wrappers for C-API functions, so we don't need to
        // set any call origin on {import_data}.
        let map: Tagged_Map =
            FactoryBase_Factory::wasm_capi_function_data_map(this as *mut FactoryBase_Factory).op_deref();
        let result = TrustedCast_0b97(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        WasmFunctionData::set_func_ref(
            result.op_arrow() as *mut WasmFunctionData,
            func_ref.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_internal(
            result.op_arrow() as *mut WasmFunctionData,
            internal.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmCapiFunctionData::set_embedder_data(result.op_arrow(), embedder_data.op_deref(), UPDATE_WRITE_BARRIER);
        WasmFunctionData::set_js_promise_flags(
            result.op_arrow() as *mut WasmFunctionData,
            (BitField_Suspend_0_1::encode(kNoSuspend) | BitField_Promise_1_1::encode(kNoPromise)) as i32,
        );
        ExposedTrustedObject::InitAndPublish(&raw mut (*result.op_arrow()).base.base, Self::isolate(this));
        direct_handle_WasmCapiFunctionData(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmArrayUninitialized(
        this: *mut Self,
        length: u32,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> Tagged_WasmArray {
        let element_size = WasmArray::DecodeElementSizeFromMap(map.op_deref());
        let is_shared: bool = allocation == allocation_type::kSharedOld;
        let raw = Self::AllocateRaw(
            this,
            WasmArray::SizeFor_i32(element_size, length as i32, SharedFlag::base_new_bool_ref_a8397(is_shared)),
            allocation,
            if is_shared { kDoubleAligned } else { kTaggedAligned },
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            raw.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let result = Cast_WasmArray_HeapObject_Tagged(raw, SourceLocation::CurrentIfDebug());
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            &raw mut (*result.op_arrow()).base.base,
            Tagged_1f9b::new_FixedArray(
                FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
            ),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        WasmArray::set_length(result.op_arrow(), length);
        result
    }

    pub unsafe fn NewWasmArray(
        this: *mut Self,
        element_type: ValueType,
        length: u32,
        mut initial_value: WasmValue,
        map: DirectHandle_Map,
        allocation: AllocationType,
        write_barrier: WriteBarrierMode,
    ) -> DirectHandle_WasmArray {
        let result = Self::NewWasmArrayUninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.base, allocation));
        if element_type.base.is_numeric() {
            if WasmValue::zero_byte_representation(&raw mut initial_value) {
                rt::memset(
                    WasmArray::ElementAddress(result.op_arrow(), 0) as *mut rt::c_void,
                    0i32,
                    length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize,
                );
            } else {
                let packed = WasmValue::Packed(&raw const initial_value, element_type);
                for i in 0..length {
                    let address = WasmArray::ElementAddress(result.op_arrow(), i);
                    WasmValue::CopyTo(&raw const packed, address as *mut u8);
                }
            }
        } else {
            for i in 0..length {
                WasmArray::SetTaggedElement(
                    result.op_arrow(),
                    i,
                    WasmValue::to_ref(&raw const initial_value),
                    write_barrier,
                );
            }
        }
        direct_handle_WasmArray(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmArrayFromElements(
        this: *mut Self,
        type_: *const ArrayType,
        elements: Vector_WasmValue,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> DirectHandle_WasmArray {
        let length = elements.size() as u32;
        let result = Self::NewWasmArrayUninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.base, allocation));
        if (*type_).element_type().base.is_numeric() {
            for i in 0..length {
                let address = WasmArray::ElementAddress(result.op_arrow(), i);
                WasmValue::CopyTo(
                    &WasmValue::Packed(elements.op_index(i as usize), (*type_).element_type()),
                    address as *mut u8,
                );
            }
        } else {
            for i in 0..length {
                WasmArray::SetTaggedElement(
                    result.op_arrow(),
                    i,
                    WasmValue::to_ref(elements.op_index(i as usize)),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        direct_handle_WasmArray(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmArrayFromMemory(
        this: *mut Self,
        length: u32,
        map: DirectHandle_Map,
        allocation: AllocationType,
        element_type: CanonicalValueType,
        source: Vector_const_u8,
    ) -> DirectHandle_WasmArray {
        let result = Self::NewWasmArrayUninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.base, allocation));
        let byte_length = length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize;
        MemCopy(
            WasmArray::ElementAddress(result.op_arrow(), 0) as *mut rt::c_void,
            source.data() as *const rt::c_void,
            byte_length,
        );
        direct_handle_WasmArray(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmArrayFromElementSegment(
        this: *mut Self,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        segment_index: u32,
        start_offset: u32,
        length: u32,
        map: DirectHandle_Map,
        allocation: AllocationType,
        element_type: CanonicalValueType,
    ) -> DirectHandle_Object {
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let mut opt_error =
            InitializeElementSegment(Self::isolate(this), trusted_instance_data, segment_index, kOnlyInternalFunction);
        if opt_error.base.base.base.base.base.has_value() {
            return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromEnum_MessageTemplate(*optional_MessageTemplate::value(&raw mut opt_error)),
                Self::isolate(this),
            ));
        }
        let elements = direct_handle_FixedArray(
            Cast_FixedArray_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    WasmTrustedInstanceData::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    segment_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let result = Self::NewWasmArrayUninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.base, allocation));
        if length > 0 {
            let mut wb_mode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
            if allocation == allocation_type::kYoung {
                wb_mode = SKIP_WRITE_BARRIER;
            }
            Heap::CopyRange_CompressedObjectSlot(
                Isolate::heap(Self::isolate(this)),
                result.base,
                WasmArray::ElementSlot(result.op_arrow(), 0),
                TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    start_offset,
                ),
                length,
                wb_mode,
            );
        }
        DirectHandle_Object::new_WasmArray(direct_handle_WasmArray(result, Self::isolate(this)))
    }

    pub unsafe fn NewWasmStructUninitialized(
        this: *mut Self,
        type_: *const StructType,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> Handle_WasmStruct {
        let alignment: AllocationAlignment =
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                kDoubleAligned
            } else {
                kTaggedAligned
            };
        let raw = Self::AllocateRaw(this, WasmStruct::Size(type_), allocation, alignment, AllocationHint::new());
        HeapObject::set_map_after_allocation_Isolate(
            raw.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let result = Cast_WasmStruct_HeapObject_Tagged(raw, SourceLocation::CurrentIfDebug());
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            &raw mut (*result.op_arrow()).base.base,
            Tagged_1f9b::new_FixedArray(
                FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
            ),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        handle_WasmStruct(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmCustomMapUninitialized(
        this: *mut Self,
        descriptor: *const StructType,
        described_index: CanonicalTypeIndex,
        described_size: i32,
        described_instance_type: InstanceType,
        rtt_parent: DirectHandle_Map,
        num_supertypes: i32,
        map: DirectHandle_Map,
    ) -> Handle_WasmCustomMap {
        let shared = StructTypeBase::is_shared(descriptor as *const StructTypeBase);
        let no_array_element: CanonicalValueType = kWasmBottom.base.to_CanonicalValueType();
        // If we had a CanonicalHeapType, we could use that here.
        let heaptype = CanonicalValueType::Ref(described_index, shared, ref_type_kind::kStruct);
        let type_info = Self::NewWasmTypeInfo(this, heaptype, no_array_element, rtt_parent, num_supertypes, shared);
        // Allocate in old space because we expect descriptors to be long-lived.
        let allocation: AllocationType = if *SharedFlag::to_bool_ref(&raw const shared) {
            allocation_type::kSharedOld
        } else {
            allocation_type::kOld
        };
        let alignment: AllocationAlignment =
            if *SharedFlag::to_bool_ref(&raw const shared) { kDoubleAligned } else { kTaggedAligned };
        let descriptor_size = WasmCustomMap::Size(descriptor);
        let raw = Self::AllocateRaw(this, descriptor_size, allocation, alignment, AllocationHint::new());
        HeapObject::set_map_after_allocation_Isolate(
            raw.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let result = Cast_WasmCustomMap_HeapObject_Tagged(raw, SourceLocation::CurrentIfDebug());
        let inobject_properties: i32 = 0;
        // If NO_ELEMENTS were supported, we could use that here.
        let elements_kind: ElementsKind = TERMINAL_FAST_ELEMENTS_KIND;
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        Self::InitializeMap(
            this,
            Tagged_Map::new_WasmCustomMap(result),
            described_instance_type,
            kVariableSizeSentinel,
            elements_kind,
            inobject_properties,
            roots,
            false,
        );
        WasmCustomMap::set_native_context_for_wrapper(
            result.op_arrow(),
            Isolate::raw_native_context(Self::isolate(this)),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_wasm_type_info(result.op_arrow() as *mut Map, type_info.op_deref(), UPDATE_WRITE_BARRIER);
        Map::set_is_extensible(result.op_arrow() as *mut Map, false);
        Map::set_immediate_supertype_map(result.op_arrow() as *mut Map, rtt_parent.op_deref(), UPDATE_WRITE_BARRIER);
        WasmCustomMap::set_js_wrapper(
            result.op_arrow(),
            Tagged_Union_WasmCustomMapWrapper_Null::new_Null(
                FactoryBase_Factory::null_value(this as *mut FactoryBase_Factory).op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmStruct::EncodeInstanceSizeInMap(described_size, Tagged_Map::new_WasmCustomMap(result));
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_WasmCustomMap(result, Self::isolate(this))
    }

    // TODO(jkummerow): Replace with ...Uninitialized variant.
    pub unsafe fn NewWasmStruct(
        this: *mut Self,
        type_: *const StructType,
        args: *mut WasmValue,
        map: DirectHandle_Map,
    ) -> DirectHandle_WasmStruct {
        let alignment: AllocationAlignment =
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                kDoubleAligned
            } else {
                kTaggedAligned
            };
        let raw = Self::AllocateRaw(
            this,
            WasmStruct::Size(type_),
            if *SharedFlag::to_bool_ref(&StructTypeBase::is_shared(type_ as *const StructTypeBase)) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kYoung
            },
            alignment,
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation_Isolate(
            raw.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let result = Cast_WasmStruct_HeapObject_Tagged(raw, SourceLocation::CurrentIfDebug());
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            &raw mut (*result.op_arrow()).base.base,
            Tagged_1f9b::new_FixedArray(
                FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
            ),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
            result.base,
            StructTypeBase::is_shared(type_ as *const StructTypeBase),
        ));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let mut offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if StructType::field(type_, i).base.is_numeric() {
                let address = WasmStruct::RawFieldAddress(result.op_arrow(), offset);
                WasmValue::CopyTo(
                    &WasmValue::Packed(args.offset(i as isize), StructType::field(type_, i)),
                    address as *mut u8,
                );
            } else {
                offset = offset.wrapping_add(WasmStruct::kHeaderSize);
                TaggedField_Object::store(result.base, offset, WasmValue::to_ref(args.offset(i as isize)).op_deref());
            }
            i = i.wrapping_add(1);
        }
        direct_handle_WasmStruct(result, Self::isolate(this))
    }

    pub unsafe fn NewSharedFunctionInfoForWasmExportedFunction(
        this: *mut Self,
        name: DirectHandle_String_,
        data: DirectHandle_WasmExportedFunctionData,
        len: i32,
        adapt: AdaptArguments,
    ) -> DirectHandle_SharedFunctionInfo {
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FactoryBase_Factory::NewSharedFunctionInfo_MaybeDirectHandle_String_(
                this as *mut FactoryBase_Factory,
                MaybeDirectHandle_String_::new_String__DirectHandle_String_(name),
                MaybeDirectHandle_HeapObject::new_WasmExportedFunctionData(data),
                builtin::NoBuiltinId,
                len,
                adapt,
                function_kind::kNormalFunction,
            ),
        )
    }

    pub unsafe fn NewSharedFunctionInfoForWasmResume(
        this: *mut Self,
        data: DirectHandle_WasmResumeData,
    ) -> DirectHandle_SharedFunctionInfo {
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FactoryBase_Factory::NewSharedFunctionInfo_MaybeDirectHandle_String_(
                this as *mut FactoryBase_Factory,
                MaybeDirectHandle_String_::new(),
                MaybeDirectHandle_HeapObject::new_WasmResumeData(data),
                builtin::NoBuiltinId,
                1,
                kAdapt,
                function_kind::kNormalFunction,
            ),
        )
    }

    pub unsafe fn NewSharedFunctionInfoForWasmCapiFunction(
        this: *mut Self,
        data: DirectHandle_WasmCapiFunctionData,
    ) -> DirectHandle_SharedFunctionInfo {
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            FactoryBase_Factory::NewSharedFunctionInfo_MaybeDirectHandle_String_(
                this as *mut FactoryBase_Factory,
                MaybeDirectHandle_String_::new(),
                MaybeDirectHandle_HeapObject::new_WasmCapiFunctionData(data),
                builtin::NoBuiltinId,
                0,
                kDontAdapt,
                function_kind::kConciseMethod,
            ),
        )
    }

    pub unsafe fn NewCell_Tagged_Smi(this: *mut Self, mut value: Tagged_Smi) -> Handle_Cell {
        indirect_handle_Cell(
            FactoryBase_Factory::New_Cell_1_Tagged_Smi_ref(this as *mut FactoryBase_Factory, &raw mut value),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewCell(this: *mut Self) -> Handle_Cell {
        indirect_handle_Cell(FactoryBase_Factory::New_Cell_1(this as *mut FactoryBase_Factory), Self::isolate(this))
    }

    pub unsafe fn NewNoClosuresCell(this: *mut Self) -> DirectHandle_FeedbackCell {
        FactoryBase_Factory::New_FeedbackCell_1_905d(
            this as *mut FactoryBase_Factory,
            &mut Self::read_only_roots(this).no_closures_cell_map(),
        )
    }

    pub unsafe fn NewOneClosureCell(
        this: *mut Self,
        mut value: DirectHandle_ClosureFeedbackCellArray,
    ) -> DirectHandle_FeedbackCell {
        FactoryBase_Factory::New_FeedbackCell_1_0e5d(
            this as *mut FactoryBase_Factory,
            &mut Self::read_only_roots(this).one_closure_cell_map(),
            &raw mut value,
        )
    }

    pub unsafe fn NewManyClosuresCell(this: *mut Self, allocation: AllocationType) -> DirectHandle_FeedbackCell {
        FactoryBase_Factory::New_FeedbackCell_Tagged_ReadOnly_Map(
            this as *mut FactoryBase_Factory,
            allocation,
            &mut Self::read_only_roots(this).many_closures_cell_map(),
        )
    }

    pub unsafe fn NewPropertyCell(
        this: *mut Self,
        name: DirectHandle_Name,
        details: PropertyDetails,
        value: DirectHandle_Object,
        allocation: AllocationType,
    ) -> Handle_PropertyCell {
        let cell = Cast_PropertyCell_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size_of::<PropertyCell>() as i32,
                allocation,
                FactoryBase_Factory::global_property_cell_map(this as *mut FactoryBase_Factory).op_deref(),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        PropertyCell::set_dependent_code(
            cell.op_arrow(),
            DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this))),
            SKIP_WRITE_BARRIER,
        );
        let mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        PropertyCell::set_name(cell.op_arrow(), name.op_deref(), mode);
        PropertyCell::set_value(cell.op_arrow(), value.op_deref(), mode);
        PropertyCell::set_property_details_raw(cell.op_arrow(), details.AsSmi(), SKIP_WRITE_BARRIER);
        handle_PropertyCell(cell, Self::isolate(this))
    }

    pub unsafe fn NewProtector(this: *mut Self) -> DirectHandle_PropertyCell {
        DirectHandle_PropertyCell::new_PropertyCell(Self::NewPropertyCell(
            this,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::empty_string(
                this as *mut FactoryBase_Factory,
            )),
            PropertyDetails::Empty(property_cell_type::kConstantType),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(Protectors::kProtectorValid),
                Self::isolate(this),
            )),
            allocation_type::kOld,
        ))
    }

    pub unsafe fn NewTransitionArray(
        this: *mut Self,
        number_of_transitions: u32,
        slack: u32,
    ) -> DirectHandle_TransitionArray {
        let capacity = TransitionArray::LengthFor(number_of_transitions.wrapping_add(slack) as i32) as u32;
        let array = DirectHandle_TransitionArray::new_TransitionArray(Cast_TransitionArray_3cd3(
            FactoryBase_Factory::NewWeakFixedArrayWithMap(
                this as *mut FactoryBase_Factory,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).transition_array_map()),
                capacity,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        // Transition arrays are AllocationType::kOld. When black allocation is on we
        // have to add the transition array to the list of
        // encountered_transition_arrays.
        let heap = Isolate::heap(Self::isolate(this));
        if IncrementalMarking::black_allocation(Heap::incremental_marking(heap)) {
            MarkCompactCollector::AddTransitionArray(Heap::mark_compact_collector(heap), array.op_deref());
        }
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            TransitionArray::kPrototypeTransitionsIndex as u32,
            Smi::zero(),
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            TransitionArray::kSideStepTransitionsIndex as u32,
            Smi::zero(),
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            TransitionArray::kTransitionLengthIndex as u32,
            Smi::FromUInt(number_of_transitions),
        );
        array
    }

    pub unsafe fn NewAllocationSite(this: *mut Self) -> Handle_AllocationSite {
        let site = Handle_AllocationSite::new_Tagged_AllocationSite(
            Cast_AllocationSite_HeapObject_Tagged(
                Self::New(
                    this,
                    DirectHandle_Map::new_Map(FactoryBase_Factory::allocation_site_map(
                        this as *mut FactoryBase_Factory,
                    )),
                    allocation_type::kOld,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        AllocationSite::Initialize(site.op_arrow().op_arrow());
        site
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_00e80(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewMap_Lambda,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewMap_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_fd8a1(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewMapWithMetaMap_Lambda,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewMapWithMetaMap_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_efb10(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewExtendedMapWithMetaMap_Lambda,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewExtendedMapWithMetaMap_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_77bd0(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewContextfulMap_Lambda_2758,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewContextfulMap_Lambda_2758::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_205e3(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewContextfulMap_Lambda_2781,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewContextfulMap_Lambda_2781::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_d0bd1(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewContextfulMapForCurrentContext_Lambda,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewContextfulMapForCurrentContext_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_e72f8(
        this: *mut Self,
        meta_map_provider: *mut Factory_NewContextlessMap_Lambda,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let result = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Tagged_Map::new_ReadOnly_Map(Factory_NewContextlessMap_Lambda::call(meta_map_provider)),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionScheme::CompressObject(result.base.ptr()) > kNonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        handle_Map(
            Self::InitializeMap(
                this,
                Cast_Map_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()),
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                roots,
                false,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn InitializeMap(
        this: *mut Self,
        map: Tagged_Map,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        roots: ReadOnlyRoots,
        during_bootstrap: bool,
    ) -> Tagged_Map {
        Map::set_bit_field(map.op_arrow(), Map_Bits1::new(0));
        Map::set_bit_field2(map.op_arrow(), Map_Bits2::new_u8(BitField_bool_0_1_u8::encode(true)));
        let bit_field3 = (BitField_i32_0_10::encode(kInvalidEnumCacheSentinel)
            | BitField_bool_22_1::encode(true)
            | BitField_i32_29_3::encode(Map::kNoSlackTracking)
            | BitField_bool_27_1::encode(true)) as i32;
        Map::set_bit_field3(map.op_arrow(), Map_Bits3::new_u32(bit_field3 as u32));
        Map::set_instance_type(map.op_arrow(), type_);
        if during_bootstrap {
            Map::init_prototype_and_constructor_or_back_pointer_during_bootstrap(map.op_arrow(), roots);
        } else {
            Map::init_prototype_and_constructor_or_back_pointer(map.op_arrow(), roots);
        }
        Map::set_instance_size(map.op_arrow(), instance_size);
        if IsJSObject_InstanceType(type_) {
            Map::SetInObjectPropertiesStartInWords_i32(
                map.op_arrow(),
                (instance_size / kTaggedSize).wrapping_sub(inobject_properties),
            );
            Map::set_prototype_validity_cell(
                map.op_arrow(),
                Tagged_Union_Smi_Cell::new_ReadOnly_Cell(roots.invalid_prototype_validity_cell()),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Map::set_inobject_properties_start_or_constructor_function_index(map.op_arrow(), 0);
            Map::set_prototype_validity_cell(
                map.op_arrow(),
                Tagged_Union_Smi_Cell::new_Smi(Map::kNoValidityCellSentinel),
                kRelaxedStore,
                SKIP_WRITE_BARRIER,
            );
        }
        Map::set_dependent_code(
            map.op_arrow(),
            DependentCode::empty_dependent_code(&raw const roots),
            SKIP_WRITE_BARRIER,
        );
        Map::set_raw_transitions(map.op_arrow(), Tagged_9f24::new_Smi(Smi::zero()), SKIP_WRITE_BARRIER);
        Map::SetInObjectUnusedPropertyFields(map.op_arrow(), inobject_properties);
        Map::SetInstanceDescriptors(
            map.op_arrow(),
            Tagged_DescriptorArray::new_ReadOnly_DescriptorArray(roots.empty_descriptor_array()),
            0,
            SKIP_WRITE_BARRIER,
        );
        // Must be called only after |instance_type| and |instance_size| are set.
        Map::set_visitor_id(map.op_arrow(), Map::GetVisitorId(map));
        Map::set_elements_kind(map.op_arrow(), elements_kind);
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapCreate(Isolate::v8_file_logger(Self::isolate(this)), map);
            }
        }
        map
    }

    pub unsafe fn NewMap(
        this: *mut Self,
        meta_map_holder: DirectHandle_HeapObject,
        map_size: i32,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let mut meta_map_provider = Factory_NewMap_Lambda { meta_map_holder };
        let map = Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_00e80(
            this,
            &raw mut meta_map_provider,
            map_size,
            instance_type,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewMap_Lambda {
    pub meta_map_holder: DirectHandle_HeapObject,
}

impl Factory_NewMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_Map {
        // Tie new map to the same native context as given |meta_map_holder| object.
        let meta_map = HeapObject::map((*this).meta_map_holder.op_arrow().op_arrow().op_arrow());
        meta_map
    }
}

impl Factory {
    pub unsafe fn NewMapWithMetaMap_i32(
        this: *mut Self,
        meta_map: DirectHandle_Map,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle_Map {
        let mut meta_map_provider = Factory_NewMapWithMetaMap_Lambda { meta_map };
        let map = DirectHandle_Map::new_Map(
            Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_fd8a1(
                this,
                &raw mut meta_map_provider,
                map_size,
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                allocation_type,
            ),
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewMapWithMetaMap_Lambda {
    pub meta_map: DirectHandle_Map,
}

impl Factory_NewMapWithMetaMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_Map {
        // Use given meta map.
        (*this).meta_map.op_deref()
    }
}

impl Factory {
    pub unsafe fn NewExtendedMapWithMetaMap(
        this: *mut Self,
        meta_map: DirectHandle_Map,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle_ExtendedMap {
        let map_size = ExtendedMapSizeForKind(map_kind);
        let mut meta_map_provider = Factory_NewExtendedMapWithMetaMap_Lambda { meta_map };
        let map = DirectHandle_ExtendedMap::new_ExtendedMap(UncheckedCast_ExtendedMap_Map(
            Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_efb10(
                this,
                &raw mut meta_map_provider,
                map_size,
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                allocation_type,
            ),
        ));
        Map::set_is_extended_map(map.op_arrow().op_arrow().op_arrow() as *mut Map, true);
        ExtendedMap::set_map_kind_and_size(map.op_arrow().op_arrow().op_arrow(), map_kind, map_size);
        // Factory methods must initialize all tagged fields.
        let fields_count: i32 = map_size.wrapping_sub(ExtendedMap::kStartOfStrongExtendedFieldsOffset) / kTaggedSize;
        if fields_count > 0 {
            MemsetTagged_CompressedObjectSlot(
                HeapObject::RawField(
                    map.op_arrow().op_arrow().op_arrow() as *const HeapObject,
                    ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                )
                .base,
                Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
                fields_count as usize,
            );
        }
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewExtendedMapWithMetaMap_Lambda {
    pub meta_map: DirectHandle_Map,
}

impl Factory_NewExtendedMapWithMetaMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_Map {
        // Use given meta map.
        (*this).meta_map.op_deref()
    }
}

impl Factory {
    pub unsafe fn NewContextfulMap(
        this: *mut Self,
        creation_context_holder: DirectHandle_JSReceiver,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle_Map {
        // TODO(ishell): There should probably be a DCHECK(IsNCSpecific(type)) here.
        let mut meta_map_provider = Factory_NewContextfulMap_Lambda_2758 { creation_context_holder };
        let map = DirectHandle_Map::new_Map(
            Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_77bd0(
                this,
                &raw mut meta_map_provider,
                Map::kSize,
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                allocation_type,
            ),
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewContextfulMap_Lambda_2758 {
    pub creation_context_holder: DirectHandle_JSReceiver,
}

impl Factory_NewContextfulMap_Lambda_2758 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_Map {
        // Tie new map to the creation context of given |creation_context_holder|
        // object.
        let meta_map = HeapObject::map(
            HeapObject::map((*this).creation_context_holder.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                .op_arrow() as *const HeapObject,
        );
        meta_map
    }
}

impl Factory {
    pub unsafe fn NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
        this: *mut Self,
        native_context: DirectHandle_NativeContext,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle_Map {
        let mut meta_map_provider = Factory_NewContextfulMap_Lambda_2781 { native_context };
        let map = DirectHandle_Map::new_Map(
            Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_205e3(
                this,
                &raw mut meta_map_provider,
                Map::kSize,
                type_,
                instance_size,
                elements_kind,
                inobject_properties,
                allocation_type,
            ),
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewContextfulMap_Lambda_2781 {
    pub native_context: DirectHandle_NativeContext,
}

impl Factory_NewContextfulMap_Lambda_2781 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_Map {
        // Tie new map to given native context.
        Context::meta_map((*this).native_context.op_arrow().op_arrow().op_arrow() as *const Context)
    }
}

impl Factory {
    pub unsafe fn NewContextfulMap_DirectHandle_NativeContext_ExtendedMapKind_Inst(
        this: *mut Self,
        native_context: DirectHandle_NativeContext,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle_ExtendedMap {
        let meta_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::meta_map(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewExtendedMapWithMetaMap(
            this,
            meta_map,
            map_kind,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        )
    }

    pub unsafe fn NewContextfulMapForCurrentContext(
        this: *mut Self,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let mut meta_map_provider = Factory_NewContextfulMapForCurrentContext_Lambda { this_: this };
        let map = Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_d0bd1(
            this,
            &raw mut meta_map_provider,
            Map::kSize,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewContextfulMapForCurrentContext_Lambda {
    pub this_: *mut Factory,
}

impl Factory_NewContextfulMapForCurrentContext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_Map {
        // Tie new map to current native context.
        Context::meta_map(Isolate::raw_native_context(Factory::isolate((*this).this_)).op_arrow() as *const Context)
    }
}

impl Factory {
    pub unsafe fn NewContextlessMap(
        this: *mut Self,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle_Map {
        let mut meta_map_provider = Factory_NewContextlessMap_Lambda { this_: this };
        let map = Self::internal_NewMapImpl_Lambda_ref_Lambda_ref_i32_InstanceType_i32_ElementsKind_i3_e72f8(
            this,
            &raw mut meta_map_provider,
            Map::kSize,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewContextlessMap_Lambda {
    pub this_: *mut Factory,
}

impl Factory_NewContextlessMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_ReadOnly_Map {
        // The new map is not tied to any context.
        ReadOnlyRoots::new_Isolate_ptr(Factory::isolate((*this).this_)).meta_map()
    }
}

impl Factory {
    pub unsafe fn CopyJSObject(this: *mut Self, source: DirectHandle_JSObject) -> Handle_JSObject {
        Self::CopyJSObjectWithAllocationSite(this, source, DirectHandle_AllocationSite::new())
    }
}

// We can only clone regexps, normal objects, api objects, errors or arrays.
// Copying anything else will break invariants.
#[inline]
pub unsafe fn IsCloneable(instance_type: InstanceType) -> bool {
    if IsJSApiObject_InstanceType(instance_type) {
        return true;
    }
    match instance_type {
        JS_OBJECT_TYPE
        | JS_ARRAY_TYPE
        | JS_REG_EXP_TYPE
        | JS_ERROR_TYPE
        | JS_SPECIAL_API_OBJECT_TYPE
        | WASM_GLOBAL_OBJECT_TYPE
        | WASM_INSTANCE_OBJECT_TYPE
        | WASM_MEMORY_OBJECT_TYPE
        | WASM_MODULE_OBJECT_TYPE
        | WASM_TABLE_OBJECT_TYPE => true,
        _ => false,
    }
}

impl Factory {
    pub unsafe fn CopyJSObjectWithAllocationSite(
        this: *mut Self,
        source: DirectHandle_JSObject,
        site: DirectHandle_AllocationSite,
    ) -> Handle_JSObject {
        let raw_map = HeapObject::map(&raw const (*source.op_arrow().op_arrow().op_arrow()).base.base);
        let instance_type = Map::instance_type(raw_map.op_arrow());
        rt::check!(IsCloneable(instance_type), V8_Fatal, c"IsCloneable(instance_type)");
        let object_size = Map::instance_size(raw_map.op_arrow());
        let raw_clone = HeapAllocator::AllocateRawWith_1(
            Self::allocator(this),
            object_size,
            allocation_type::kYoung,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        Heap::CopyBlock(
            raw_clone.address(),
            HeapObject::address(&raw const (*source.op_arrow().op_arrow().op_arrow()).base.base),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(object_size as u32),
        );
        let clone = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            Cast_JSObject_HeapObject_Tagged(raw_clone, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        );
        let elements = JSObject::elements(source.op_arrow().op_arrow().op_arrow());
        // Update elements if necessary.
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(elements.op_arrow())) > 0 {
            let mut elem = Tagged_FixedArrayBase::new();
            if HeapObject::map(elements.op_arrow() as *const HeapObject).base.base.op_eq_1_usize(
                FactoryBase_Factory::fixed_cow_array_map(this as *mut FactoryBase_Factory).op_deref().base.base,
            ) {
                elem = elements;
            } else if JSObject::HasDoubleElements(source.op_arrow().op_arrow().op_arrow()) {
                Tagged_FixedArrayBase::op_assign_FixedDoubleArray(
                    &raw mut elem,
                    Self::CopyFixedDoubleArray(
                        this,
                        handle_FixedDoubleArray(
                            Cast_FixedDoubleArray_e8c4(elements, SourceLocation::CurrentIfDebug()),
                            Self::isolate(this),
                        ),
                    )
                    .op_deref(),
                );
            } else {
                Tagged_FixedArrayBase::op_assign_FixedArray(
                    &raw mut elem,
                    Self::CopyFixedArray(
                        this,
                        handle_FixedArray(
                            Cast_FixedArray_FixedArrayBase_Tagged(elements, SourceLocation::CurrentIfDebug()),
                            Self::isolate(this),
                        ),
                    )
                    .op_deref(),
                );
            }
            JSObject::set_elements(clone.op_arrow().op_arrow(), elem, UPDATE_WRITE_BARRIER);
        }
        // Update properties if necessary.
        if JSReceiver::HasFastProperties(source.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            let properties = JSReceiver::property_array(source.op_arrow().op_arrow().op_arrow() as *const JSReceiver);
            if *SafeHeapObjectSize::base_value_a903e(&mut PropertyArray::length(properties.op_arrow())) > 0 {
                // TODO(gsathya): Do not copy hash code.
                let prop = DirectHandle_PropertyArray::new_PropertyArray(Self::CopyArrayWithMap_PropertyArray(
                    this,
                    direct_handle_PropertyArray(properties, Self::isolate(this)),
                    direct_handle_Map(HeapObject::map(properties.op_arrow() as *const HeapObject), Self::isolate(this)),
                    allocation_type::kYoung,
                ));
                JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
                    clone.op_arrow().op_arrow() as *mut JSReceiver,
                    UncheckedCast_5019(prop.op_deref()),
                    kRelaxedStore,
                    UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            let mut copied_properties = DirectHandle_Object::new();
            copied_properties = DirectHandle_Object::new_FixedArray(Self::CopyFixedArray(
                this,
                Handle_FixedArray::new_NameDictionary(handle_NameDictionary(
                    JSReceiver::property_dictionary(source.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                    Self::isolate(this),
                )),
            ));
            JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
                clone.op_arrow().op_arrow() as *mut JSReceiver,
                UncheckedCast_487d(copied_properties.op_deref()),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if !site.is_null() {
            AllocationSiteCache::Update(
                Isolate::allocation_site_cache(Self::isolate(this)),
                Cast_JSArray_JSObject_Tagged(clone.op_deref(), SourceLocation::CurrentIfDebug()),
                site.op_deref(),
            );
        }
        clone
    }
}

pub unsafe fn initialize_length_FixedArray(array: Tagged_FixedArray, length: u32) {
    FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
}

pub unsafe fn initialize_length_TrustedFixedArray(array: Tagged_TrustedFixedArray, length: u32) {
    TrustedFixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
}

pub unsafe fn initialize_length_WeakFixedArray(array: Tagged_WeakFixedArray, length: u32) {
    FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
}

pub unsafe fn initialize_length_PropertyArray(array: Tagged_PropertyArray, length: u32) {
    PropertyArray::initialize_length(array.op_arrow(), length);
}

#[inline]
pub unsafe fn InitEmbedderFields(obj: Tagged_JSObject, initial_value: Tagged_Object) {
    let mut i: i32 = 0;
    while i < JSObject::GetEmbedderFieldCount(obj.op_arrow()) {
        EmbedderDataSlot::Initialize(&mut EmbedderDataSlot::new(obj, i), initial_value);
        i = i.wrapping_add(1);
    }
}

impl Factory {
    pub unsafe fn CopyArrayWithMap_FixedArray(
        this: *mut Self,
        src: DirectHandle_FixedArray,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*src.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_object = FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let result = Cast_FixedArray_HeapObject_Tagged(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_FixedArray(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_FixedArray_Object::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        handle_FixedArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayWithMap_PropertyArray(
        this: *mut Self,
        src: DirectHandle_PropertyArray,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> Handle_PropertyArray {
        let len =
            *SafeHeapObjectSize::base_value_a903e(&mut PropertyArray::length(src.op_arrow().op_arrow().op_arrow()));
        let new_object = FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let result = Cast_PropertyArray_HeapObject_Tagged(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_PropertyArray(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        PropertyArray::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            len as i32,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        handle_PropertyArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayWithMap_WeakFixedArray(
        this: *mut Self,
        src: DirectHandle_WeakFixedArray,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> Handle_WeakFixedArray {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*src.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_object = FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let result = Cast_WeakFixedArray_HeapObject_Tagged(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_WeakFixedArray(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_WeakFixedArray_MaybeObject::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        handle_WeakFixedArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_FixedArray(
        this: *mut Self,
        src: DirectHandle_FixedArray,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        let old_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*src.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_len: u32 = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(&raw const (*src.op_arrow().op_arrow().op_arrow()).base.base.base),
            SKIP_WRITE_BARRIER,
        );
        let mut result = Tagged_FixedArray::new();
        result = Cast_FixedArray_HeapObject_Tagged(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_FixedArray(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_FixedArray_Object::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                old_len,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle_FixedArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_PropertyArray(
        this: *mut Self,
        src: DirectHandle_PropertyArray,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_PropertyArray {
        let old_len =
            *SafeHeapObjectSize::base_value_a903e(&mut PropertyArray::length(src.op_arrow().op_arrow().op_arrow()));
        let new_len: u32 = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(src.op_arrow().op_arrow().op_arrow() as *const HeapObject),
            SKIP_WRITE_BARRIER,
        );
        let mut result = Tagged_PropertyArray::new();
        result = Cast_PropertyArray_HeapObject_Tagged(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_PropertyArray(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        PropertyArray::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            old_len as i32,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_CompressedObjectSlot(
            PropertyArray::RawFieldOfElementAt(result.op_arrow(), old_len as i32).base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle_PropertyArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_TrustedFixedArray(
        this: *mut Self,
        src: DirectHandle_TrustedFixedArray,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_TrustedFixedArray {
        let old_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*src.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_len: u32 = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(&raw const (*src.op_arrow().op_arrow().op_arrow()).base.base.base.base),
            SKIP_WRITE_BARRIER,
        );
        let mut result = Tagged_TrustedFixedArray::new();
        result = TrustedCast_b60e(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_TrustedFixedArray(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_bb52::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_bb52::RawFieldOfElementAt(result.op_arrow() as *const TaggedArrayBase_bb52, old_len).base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle_TrustedFixedArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_WeakFixedArray(
        this: *mut Self,
        src: DirectHandle_WeakFixedArray,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_WeakFixedArray {
        let old_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*src.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let new_len: u32 = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object =
            FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(&raw const (*src.op_arrow().op_arrow().op_arrow()).base.base.base),
            SKIP_WRITE_BARRIER,
        );
        let mut result = Tagged_WeakFixedArray::new();
        result = Cast_WeakFixedArray_HeapObject_Tagged(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_WeakFixedArray(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_WeakFixedArray_MaybeObject::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.op_deref(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_CompressedObjectSlot(
            CompressedObjectSlot::new_CompressedMaybeObjectSlot(
                TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfElementAt(
                    result.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    old_len,
                )
                .base,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        handle_WeakFixedArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyFixedArrayWithMap(
        this: *mut Self,
        array: DirectHandle_FixedArray,
        map: DirectHandle_Map,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        Self::CopyArrayWithMap_FixedArray(this, array, map, allocation)
    }

    pub unsafe fn NewUninitializedWeakArrayList(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_WeakArrayList {
        if capacity == 0 {
            return FactoryBase_Factory::empty_weak_array_list(this as *mut FactoryBase_Factory);
        }
        let heap_object =
            FactoryBase_Factory::AllocateRawWeakArrayList(this as *mut FactoryBase_Factory, capacity, allocation);
        HeapObject::set_map_after_allocation_Isolate(
            heap_object.op_arrow(),
            Self::isolate(this),
            FactoryBase_Factory::weak_array_list_map(this as *mut FactoryBase_Factory).op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let result = Cast_WeakArrayList_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
        WeakArrayList::set_length(result.op_arrow(), 0);
        TaggedArrayBase_WeakArrayList_c721::set_capacity(
            result.op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
            capacity,
        );
        handle_WeakArrayList(result, Self::isolate(this))
    }

    pub unsafe fn NewWeakArrayList(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle_WeakArrayList {
        let result = DirectHandle_WeakArrayList::new_WeakArrayList(Self::NewUninitializedWeakArrayList(
            this, capacity, allocation,
        ));
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakArrayList_c721::RawFieldOfFirstElement(
                result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            capacity as usize,
        );
        result
    }

    pub unsafe fn CopyFixedArrayAndGrow(
        this: *mut Self,
        array: DirectHandle_FixedArray,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        Self::CopyArrayAndGrow_FixedArray(this, array, grow_by, allocation)
    }

    pub unsafe fn CopyTrustedFixedArrayAndGrow(
        this: *mut Self,
        array: DirectHandle_TrustedFixedArray,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_TrustedFixedArray {
        Self::CopyArrayAndGrow_TrustedFixedArray(this, array, grow_by, allocation)
    }

    pub unsafe fn CopyWeakFixedArray(this: *mut Self, src: DirectHandle_WeakFixedArray) -> DirectHandle_WeakFixedArray {
        DirectHandle_WeakFixedArray::new_WeakFixedArray(Self::CopyArrayWithMap_WeakFixedArray(
            this,
            src,
            DirectHandle_Map::new_Map(FactoryBase_Factory::weak_fixed_array_map(this as *mut FactoryBase_Factory)),
            allocation_type::kOld,
        ))
    }

    pub unsafe fn CopyWeakFixedArrayAndGrow(
        this: *mut Self,
        src: DirectHandle_WeakFixedArray,
        grow_by: u32,
    ) -> DirectHandle_WeakFixedArray {
        DirectHandle_WeakFixedArray::new_WeakFixedArray(Self::CopyArrayAndGrow_WeakFixedArray(
            this,
            src,
            grow_by,
            allocation_type::kOld,
        ))
    }

    pub unsafe fn CopyWeakArrayListAndGrow(
        this: *mut Self,
        src: DirectHandle_WeakArrayList,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle_WeakArrayList {
        let old_capacity =
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::capacity(src.op_arrow().op_arrow().op_arrow()));
        let new_capacity: u32 = old_capacity.wrapping_add(grow_by);
        let result = Self::NewUninitializedWeakArrayList(this, new_capacity, allocation);
        let no_gc = DisallowGarbageCollection::new();
        let raw: Tagged_WeakArrayList = result.op_deref();
        let old_len =
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(src.op_arrow().op_arrow().op_arrow()));
        WeakArrayList::set_length(raw.op_arrow(), old_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*raw.op_arrow()).base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        WeakArrayList::CopyElements(
            raw.op_arrow(),
            Self::isolate(this),
            0,
            src.op_deref(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakArrayList_c721::RawFieldOfElementAt(
                raw.op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                old_len,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            new_capacity.wrapping_sub(old_len) as usize,
        );
        result
    }

    pub unsafe fn CompactWeakArrayList(
        this: *mut Self,
        src: DirectHandle_WeakArrayList,
        new_capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle_WeakArrayList {
        let result = DirectHandle_WeakArrayList::new_WeakArrayList(Self::NewUninitializedWeakArrayList(
            this,
            new_capacity,
            allocation,
        ));
        // Copy the content.
        let no_gc = DisallowGarbageCollection::new();
        let raw_src: Tagged_WeakArrayList = src.op_deref();
        let raw_result: Tagged_WeakArrayList = result.op_deref();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*raw_result.op_arrow()).base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let mut copy_to: u32 = 0;
        let length = *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(raw_src.op_arrow()));
        for i in 0..length {
            let element = WeakArrayList::Get(raw_src.op_arrow(), i);
            if element.base.IsCleared() {
                continue;
            }
            WeakArrayList::Set_Tagged_MaybeObject(
                raw_result.op_arrow(),
                copy_to,
                element,
                WriteBarrierModeScope::op_deref(&raw mut mode),
            );
            copy_to = copy_to.wrapping_add(1);
        }
        WeakArrayList::set_length(raw_result.op_arrow(), copy_to);
        MemsetTagged_CompressedMaybeObjectSlot(
            TaggedArrayBase_WeakArrayList_c721::RawFieldOfElementAt(
                raw_result.op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                copy_to,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            new_capacity.wrapping_sub(copy_to) as usize,
        );
        result
    }

    pub unsafe fn CopyPropertyArrayAndGrow(
        this: *mut Self,
        array: DirectHandle_PropertyArray,
        grow_by: u32,
    ) -> DirectHandle_PropertyArray {
        DirectHandle_PropertyArray::new_PropertyArray(Self::CopyArrayAndGrow_PropertyArray(
            this,
            array,
            grow_by,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn CopyFixedArrayUpTo(
        this: *mut Self,
        array: DirectHandle_FixedArray,
        new_len: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        if new_len == 0 {
            return FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory);
        }
        let heap_object =
            FactoryBase_Factory::AllocateRawFixedArray(this as *mut FactoryBase_Factory, new_len, allocation);
        let no_gc = DisallowGarbageCollection::new();
        HeapObject::set_map_after_allocation_Isolate(
            heap_object.op_arrow(),
            Self::isolate(this),
            FactoryBase_Factory::fixed_array_map(this as *mut FactoryBase_Factory).op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let result = Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*result.op_arrow()).base.base, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        FixedArray::CopyElements(
            result.op_arrow(),
            Self::isolate(this),
            0,
            array.op_deref(),
            0,
            new_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        handle_FixedArray(result, Self::isolate(this))
    }

    pub unsafe fn CopyFixedArray(this: *mut Self, array: Handle_FixedArray) -> Handle_FixedArray {
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow()).base.base,
        )) == 0
        {
            return array;
        }
        Self::CopyArrayWithMap_FixedArray(
            this,
            DirectHandle_FixedArray::new_FixedArray(array),
            direct_handle_Map(
                HeapObject::map(&raw const (*array.op_arrow().op_arrow()).base.base.base),
                Self::isolate(this),
            ),
            allocation_type::kYoung,
        )
    }

    pub unsafe fn CopyFixedDoubleArray(this: *mut Self, array: Handle_FixedDoubleArray) -> Handle_FixedDoubleArray {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow()).base.base,
        ));
        if len == 0 {
            return array;
        }
        let result = Cast_FixedDoubleArray_19de(
            FactoryBase_Factory::NewFixedDoubleArray(this as *mut FactoryBase_Factory, len, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        Heap::CopyBlock(
            HeapObject::address(&raw const (*result.op_arrow().op_arrow()).base.base.base)
                .wrapping_add(offset_of!(FixedDoubleArray, base.base.length_)),
            HeapObject::address(&raw const (*array.op_arrow().op_arrow()).base.base.base)
                .wrapping_add(offset_of!(FixedDoubleArray, base.base.length_)),
            SafeHeapObjectSize::base_new_u32_ref_d5f9d(
                (PrimitiveArrayBase_FixedDoubleArray_f64::SizeFor(len as i32) as usize)
                    .wrapping_sub(offset_of!(FixedDoubleArray, base.base.length_)) as u32,
            ),
        );
        result
    }

    pub unsafe fn NewHeapNumberForCodeAssembler(this: *mut Self, value: f64) -> Handle_HeapNumber {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let num = RootsTable::FindHeapNumber(Isolate::roots_table(Self::isolate(this)), value);
        if !num.base.is_null() {
            return num;
        }
        FactoryBase_Factory::NewHeapNumber_1(this as *mut FactoryBase_Factory, value)
    }

    pub unsafe fn NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let mut scope = HandleScope::new(Self::isolate(this));
        let _scope = rt::guard(&raw mut scope);
        HandleScope::CloseAndEscape_JSObject_Handle(
            &raw mut scope,
            ErrorUtils::MakeGenericError(Self::isolate(this), constructor, template_index, args, SKIP_NONE),
        )
    }

    pub unsafe fn NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        message: DirectHandle_String_,
        mut options: DirectHandle_Object,
    ) -> Handle_JSObject {
        let no_caller = DirectHandle_Object::new();
        if options.is_null() {
            options = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                this as *mut FactoryBase_Factory,
            ));
        }
        ErrorUtils::Construct_FrameSkipMode(
            Self::isolate(this),
            constructor,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(constructor),
            DirectHandle_Object::new_String__DirectHandle_String_(message),
            options,
            SKIP_NONE,
            no_caller,
            error_utils_stack_trace_collection::kEnabled,
        )
        .ToHandleChecked()
    }

    pub unsafe fn ShadowRealmNewTypeErrorCopy(
        this: *mut Self,
        original: DirectHandle_Object,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> DirectHandle_JSObject {
        ErrorUtils::ShadowRealmConstructTypeErrorCopy(Self::isolate(this), original, template_index, args)
    }

    pub unsafe fn NewInvalidStringLengthError(this: *mut Self) -> DirectHandle_Object {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            FatalNoSecurityImpact(c"Aborting on invalid string length".as_ptr(), rt::va!());
        }
        // Invalidate the "string length" protector.
        if Protectors::IsStringLengthOverflowLookupChainIntact(Self::isolate(this)) {
            Protectors::InvalidateStringLengthOverflowLookupChain(Self::isolate(this));
        }
        DirectHandle_Object::new_JSObject(Self::NewRangeError(this, message_template::kInvalidStringLength))
    }

    pub unsafe fn NewSuppressedErrorAtDisposal(
        this: *mut Self,
        isolate: *mut Isolate,
        error: DirectHandle_Object,
        suppressed_error: DirectHandle_Object,
    ) -> DirectHandle_JSObject {
        let err = DirectHandle_JSObject::new_JSObject(Self::NewSuppressedError(
            this,
            message_template::kSuppressedErrorDuringDisposal,
        ));
        JSObject::SetOwnPropertyIgnoreAttributes(
            err,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::error_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            error,
            DONT_ENUM,
        )
        .Assert();
        JSObject::SetOwnPropertyIgnoreAttributes(
            err,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::suppressed_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            suppressed_error,
            DONT_ENUM,
        )
        .Assert();
        err
    }

    pub unsafe fn NewError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewEvalError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::eval_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewRangeError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::range_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewReferenceError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::reference_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewSyntaxError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::syntax_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewSuppressedError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::suppressed_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewTypeError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::type_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmCompileError(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_compile_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmLinkError(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_link_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmSuspendError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_suspend_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmRuntimeError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> Handle_JSObject {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_runtime_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle_JSFunction::new_JSFunction(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewFunctionPrototype(this: *mut Self, function: DirectHandle_JSFunction) -> DirectHandle_JSObject {
        // Make sure to use globals from the function's context, since the function
        // can be from a different context.
        let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
            JSFunction::native_context(function.op_arrow().op_arrow().op_arrow()),
            Self::isolate(this),
        );
        let mut new_map = DirectHandle_Map::new();
        if IsAsyncGeneratorFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )) {
            new_map = direct_handle_Map(
                Context::async_generator_object_prototype_map(
                    native_context.op_arrow().op_arrow().op_arrow() as *const Context
                ),
                Self::isolate(this),
            );
        } else if IsResumableFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )) {
            // Generator and async function prototypes can share maps since they
            // don't have "constructor" properties.
            new_map = direct_handle_Map(
                Context::generator_object_prototype_map(
                    native_context.op_arrow().op_arrow().op_arrow() as *const Context
                ),
                Self::isolate(this),
            );
        } else {
            // Each function prototype gets a fresh map to avoid unwanted sharing of
            // maps between prototypes of different constructors.
            let object_function = DirectHandle_JSFunction::new_Tagged_JSFunction(
                Context::object_function(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
                Self::isolate(this),
            );
            new_map = direct_handle_Map(
                JSFunction::initial_map(object_function.op_arrow().op_arrow().op_arrow()),
                Self::isolate(this),
            );
        }
        let prototype = DirectHandle_JSObject::new_JSObject(Self::NewJSObjectFromMap(
            this,
            new_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if !IsResumableFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )) {
            JSObject::AddProperty_DirectHandle_Name(
                Self::isolate(this),
                prototype,
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(
                    this as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
                DONT_ENUM,
            );
        }
        prototype
    }

    pub unsafe fn NewExternal(
        this: *mut Self,
        value: *mut rt::c_void,
        tag: ExternalPointerTag,
        allocation_type: AllocationType,
    ) -> Handle_JSObject {
        let external = Cast_JSExternalObject_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::external_map(this as *mut FactoryBase_Factory)),
                allocation_type,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSExternalObject::init_value(
            external.op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            tag,
            value,
        );
        Handle_JSObject::new_JSExternalObject(external)
    }

    pub unsafe fn NewCppHeapExternal(this: *mut Self, allocation_type: AllocationType) -> Handle_CppHeapExternalObject {
        let external = Cast_e211(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::cpp_heap_external_map(this as *mut FactoryBase_Factory)),
                allocation_type,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        CppHeapObjectWrapper::InitializeCppHeapWrapper(&mut CppHeapObjectWrapper::new_Tagged_CppHeapExternalObject(
            external,
        ));
        handle_CppHeapExternalObject(external, Self::isolate(this))
    }

    pub unsafe fn NewCppGCManagedBase(this: *mut Self, allocation_type: AllocationType) -> Handle_CppGCManagedBase {
        let managed = Cast_CppGCManagedBase_6f1c(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::cpp_gc_managed_base_map(
                    this as *mut FactoryBase_Factory,
                )),
                allocation_type,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::SetupLazilyInitializedCppHeapPointerField(
            managed.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
        );
        handle_CppGCManagedBase(managed, Self::isolate(this))
    }

    pub unsafe fn NewCodeObjectForEmbeddedBuiltin(
        this: *mut Self,
        code: DirectHandle_Code,
        off_heap_entry: usize,
    ) -> DirectHandle_Code {
        rt::check!(
            !Isolate::embedded_blob_code(Self::isolate(this)).is_null(),
            V8_Fatal,
            c"(isolate()->embedded_blob_code()) != nullptr"
        );
        let _cmp = CmpNEImpl_i32_u32(0, Isolate::embedded_blob_code_size(Self::isolate(this)));
        rt::check!(_cmp, V8_Fatal, c"0 != isolate()->embedded_blob_code_size()");
        rt::check!(
            Builtins::IsIsolateIndependentBuiltin(code.op_deref()),
            V8_Fatal,
            c"Builtins::IsIsolateIndependentBuiltin(*code)"
        );
        let new_code_options = NewCodeOptions {
            kind: Code::kind(code.op_arrow().op_arrow().op_arrow()),
            builtin: Code::builtin_id(code.op_arrow().op_arrow().op_arrow()),
            is_context_specialized: Code::is_context_specialized(code.op_arrow().op_arrow().op_arrow()),
            is_turbofanned: Code::is_turbofanned(code.op_arrow().op_arrow().op_arrow()),
            parameter_count: Code::parameter_count(code.op_arrow().op_arrow().op_arrow()),
            instruction_size: Code::instruction_size(code.op_arrow().op_arrow().op_arrow()),
            metadata_size: Code::metadata_size(code.op_arrow().op_arrow().op_arrow()),
            inlined_bytecode_size: Code::inlined_bytecode_size(code.op_arrow().op_arrow().op_arrow()),
            osr_offset: Code::osr_offset(code.op_arrow().op_arrow().op_arrow()),
            handler_table_offset: Code::handler_table_offset(code.op_arrow().op_arrow().op_arrow()),
            constant_pool_offset: Code::constant_pool_offset(code.op_arrow().op_arrow().op_arrow()),
            code_comments_offset: Code::code_comments_offset(code.op_arrow().op_arrow().op_arrow()),
            jump_table_info_offset: Code::jump_table_info_offset(code.op_arrow().op_arrow().op_arrow()),
            unwinding_info_offset: Code::unwinding_info_offset(code.op_arrow().op_arrow().op_arrow()),
            bytecode_or_interpreter_data: MaybeHandle_3b26::new(),
            deoptimization_data: MaybeHandle_DeoptimizationData::new(),
            bytecode_offset_table: MaybeHandle_TrustedByteArray::new(),
            source_position_table: MaybeHandle_TrustedByteArray::new(),
            instruction_stream: MaybeHandle_InstructionStream::new(),
            instruction_start: off_heap_entry,
        };
        let new_code = FactoryBase_Factory::NewCode(this as *mut FactoryBase_Factory, &raw const new_code_options);
        DirectHandle_Code::new_Code(new_code)
    }

    pub unsafe fn CopyBytecodeArray(this: *mut Self, source: DirectHandle_BytecodeArray) -> DirectHandle_BytecodeArray {
        rt::check!(
            ExposedTrustedObject::IsPublished(
                source.op_arrow().op_arrow().op_arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new_Isolate(Self::isolate(this))
            ),
            V8_Fatal,
            c"source->IsPublished(isolate())"
        );
        let wrapper = FactoryBase_Factory::NewBytecodeWrapper(this as *mut FactoryBase_Factory, allocation_type::kOld);
        let size = BytecodeArray::SizeFor(BytecodeArray::length(source.op_arrow().op_arrow().op_arrow()));
        let copy = TrustedCast_BytecodeArray_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size,
                allocation_type::kTrusted,
                FactoryBase_Factory::bytecode_array_map(this as *mut FactoryBase_Factory).op_deref(),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw_source: Tagged_BytecodeArray = source.op_deref();
        BytecodeArray::set_length(copy.op_arrow(), BytecodeArray::length(raw_source.op_arrow()));
        BytecodeArray::set_frame_size(copy.op_arrow(), BytecodeArray::frame_size(raw_source.op_arrow()));
        BytecodeArray::set_parameter_count(copy.op_arrow(), BytecodeArray::parameter_count(raw_source.op_arrow()));
        BytecodeArray::set_max_arguments(copy.op_arrow(), BytecodeArray::max_arguments(raw_source.op_arrow()));
        BytecodeArray::set_incoming_new_target_or_generator_register(
            copy.op_arrow(),
            BytecodeArray::incoming_new_target_or_generator_register(raw_source.op_arrow()),
        );
        BytecodeArray::set_constant_pool(
            copy.op_arrow(),
            BytecodeArray::constant_pool(raw_source.op_arrow()),
            UPDATE_WRITE_BARRIER,
        );
        BytecodeArray::set_handler_table(
            copy.op_arrow(),
            BytecodeArray::handler_table(raw_source.op_arrow()),
            UPDATE_WRITE_BARRIER,
        );
        BytecodeArray::set_wrapper(copy.op_arrow(), wrapper.op_deref(), UPDATE_WRITE_BARRIER);
        if BytecodeArray::has_source_position_table(raw_source.op_arrow(), kAcquireLoad) {
            BytecodeArray::set_source_position_table(
                copy.op_arrow(),
                BytecodeArray::source_position_table(raw_source.op_arrow(), kAcquireLoad),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            // Initialize the slot before set_source_positions_coverage_flags reads it.
            BytecodeArray::clear_source_position_table(copy.op_arrow(), kReleaseStore);
            BytecodeArray::set_source_positions_coverage_flags(
                copy.op_arrow(),
                BytecodeArray::coverage_enabled_for_source_positions(raw_source.op_arrow()),
                BytecodeArray::block_coverage_enabled_for_source_positions(raw_source.op_arrow()),
            );
        }
        BytecodeArray::CopyBytecodesTo(raw_source.op_arrow(), copy);
        ExposedTrustedObject::InitAndPublish(copy.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        BytecodeWrapper::set_bytecode(wrapper.op_arrow().op_arrow().op_arrow(), copy, UPDATE_WRITE_BARRIER);
        direct_handle_BytecodeArray(copy, Self::isolate(this))
    }

    pub unsafe fn NewJSObject(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        allocation: AllocationType,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_JSObject {
        JSFunction::EnsureHasInitialMap(Self::isolate(this), constructor);
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(constructor.op_arrow().op_arrow().op_arrow()),
            Self::isolate(this),
        );
        Self::NewJSObjectFromMap(
            this,
            map,
            allocation,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type,
        )
    }

    pub unsafe fn NewSlowJSObjectWithNullProto(this: *mut Self) -> Handle_JSObject {
        let result = Self::NewSlowJSObjectFromMap(
            this,
            DirectHandle_Map::new_Map(Isolate::slow_object_with_null_prototype_map(Self::isolate(this))),
        );
        result
    }

    pub unsafe fn NewJSObjectWithNullProto(this: *mut Self) -> Handle_JSObject {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(Isolate::object_function(Self::isolate(this)).op_arrow().op_arrow()),
            Self::isolate(this),
        );
        let map_with_null_proto = DirectHandle_Map::new_Map(Map::TransitionRootMapToPrototypeForNewObject(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_Null(FactoryBase_Factory::null_value(this as *mut FactoryBase_Factory)),
        ));
        Self::NewJSObjectFromMap(
            this,
            map_with_null_proto,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    pub unsafe fn NewJSGlobalObject(this: *mut Self, constructor: DirectHandle_JSFunction) -> Handle_JSGlobalObject {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(constructor.op_arrow().op_arrow().op_arrow()),
            Self::isolate(this),
        );
        // Initial size of the backing store to avoid resize of the storage during
        // bootstrapping. The size differs between the JS global object ad the
        // builtins object.
        let initial_size: i32 = 64;
        // Allocate a dictionary object for backing storage.
        let at_least_space_for: i32 = Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow())
            .wrapping_mul(2)
            .wrapping_add(initial_size);
        let dictionary = BaseNameDictionary_GlobalDictionary_1cb1::New_Isolate(
            Self::isolate(this),
            at_least_space_for,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        );
        // The global object might be created from an object template with accessors.
        // Fill these accessors into the dictionary.
        let descs = DirectHandle_DescriptorArray::new(
            Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
            Self::isolate(this),
        );
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descs.op_arrow().op_arrow().op_arrow(), i);
                let d = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                    property_kind::kAccessor,
                    details.attributes(),
                    property_cell_type::kMutable,
                    0,
                );
                let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                    DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i),
                    Self::isolate(this),
                );
                let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    DescriptorArray::GetStrongValue(descs.op_arrow().op_arrow().op_arrow(), i),
                    Self::isolate(this),
                );
                let cell = DirectHandle_PropertyCell::new_PropertyCell(Self::NewPropertyCell(
                    this,
                    name,
                    d,
                    value,
                    allocation_type::kOld,
                ));
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new_MaybeHandle_GlobalDictionary(&mut BaseNameDictionary_GlobalDictionary_1cb1::Add_Handle(
                        Self::isolate(this),
                        dictionary,
                        name,
                        DirectHandle_Object::new_PropertyCell_DirectHandle_PropertyCell(cell),
                        d,
                        std::ptr::null_mut::<InternalIndex>(),
                    ))];
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Allocate the global object and initialize it with the backing store.
        let global = Handle_JSGlobalObject::new_Tagged_JSGlobalObject(
            Cast_JSGlobalObject_HeapObject_Tagged(
                Self::New(this, map, allocation_type::kOld),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Self::InitializeJSObjectFromMap(
            this,
            map.op_deref(),
            Tagged_JSObject::new_JSGlobalObject(global.op_deref()),
            optional_cd02::new_Tagged_GlobalDictionary_0(dictionary.op_deref()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        // Create a new map for the global object.
        let new_map = DirectHandle_Map::new_Map(Map::CopyDropDescriptors(Self::isolate(this), map));
        let raw_map: Tagged_Map = new_map.op_deref();
        Map::set_may_have_interesting_properties(raw_map.op_arrow(), true);
        Map::set_is_dictionary_map(raw_map.op_arrow(), true);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), raw_map);
        }
        // Set up the global object as a normalized object.
        JSGlobalObject::set_global_dictionary(
            global.op_arrow().op_arrow(),
            dictionary.op_deref(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        HeapObject::set_map_Isolate(
            &raw mut (*global.op_arrow().op_arrow()).base.base.base.base.base,
            Self::isolate(this),
            raw_map,
            kReleaseStore,
        );
        global
    }

    pub unsafe fn InitializeJSObjectFromMap(
        this: *mut Self,
        map: Tagged_Map,
        obj: Tagged_JSObject,
        mut maybe_properties: optional_cd02,
        new_js_object_type: NewJSObjectType,
    ) {
        if !maybe_properties.base.base.base.base.base.has_value() {
            JSReceiver::set_raw_properties_or_hash(
                obj.op_arrow() as *mut JSReceiver,
                Tagged_1f9b::new_FixedArray(
                    FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
                obj.op_arrow() as *mut JSReceiver,
                UncheckedCast_065e(*optional_cd02::value(&raw mut maybe_properties)),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        JSObject::initialize_elements(obj.op_arrow());
        Self::InitializeJSObjectBody(
            this,
            obj,
            map,
            if new_js_object_type == new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper {
                JSAPIObjectWithEmbedderSlots::kHeaderSize
            } else {
                JSObject::kHeaderSize
            },
            new_js_object_type,
        );
        if new_js_object_type == new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper {
            CppHeapObjectWrapper::InitializeCppHeapWrapper(&mut CppHeapObjectWrapper::new(obj));
        }
    }

    pub unsafe fn InitializeJSObjectBody(
        this: *mut Self,
        obj: Tagged_JSObject,
        map: Tagged_Map,
        start_offset: i32,
        new_js_object_type: NewJSObjectType,
    ) {
        if start_offset == Map::instance_size(map.op_arrow()) {
            return;
        }
        // In case of Array subclassing the |map| could already be transitioned
        // to different elements kind from the initial map on which we track slack.
        let in_progress = Map::IsInobjectSlackTrackingInProgress(map.op_arrow());
        JSObject::InitializeBody(obj.op_arrow(), map, start_offset, in_progress, new_js_object_type);
        if in_progress {
            Map::InobjectSlackTrackingStep(Map::FindRootMap(map.op_arrow()).op_arrow(), Self::isolate(this));
        }
    }

    pub unsafe fn NewJSObjectFromMap(
        this: *mut Self,
        map: DirectHandle_Map,
        allocation: AllocationType,
        maybe_allocation_site: MaybeDirectHandle_AllocationSite,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_JSObject {
        let js_obj =
            Cast_JSObject_HeapObject_Tagged(Self::New(this, map, allocation), SourceLocation::CurrentIfDebug());
        let mut allocation_site = DirectHandle_AllocationSite::new();
        if allocation == allocation_type::kYoung && maybe_allocation_site.To_AllocationSite(&raw mut allocation_site) {
            AllocationSiteCache::Update(
                Isolate::allocation_site_cache(Self::isolate(this)),
                Cast_JSArray_JSObject_Tagged(js_obj, SourceLocation::CurrentIfDebug()),
                allocation_site.op_deref(),
            );
        }
        Self::InitializeJSObjectFromMap(this, map.op_deref(), js_obj, optional_cd02::new(), new_js_object_type);
        handle_JSObject(js_obj, Self::isolate(this))
    }

    pub unsafe fn NewSlowJSObjectFromMap_i32(
        this: *mut Self,
        map: DirectHandle_Map,
        capacity: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle_AllocationSite,
        new_js_object_type: NewJSObjectType,
    ) -> Handle_JSObject {
        let mut object_properties = DirectHandle_HeapObject::new();
        object_properties = DirectHandle_HeapObject::new_NameDictionary(NameDictionary::New_Isolate(
            Self::isolate(this),
            capacity,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let js_object = Self::NewJSObjectFromMap(this, map, allocation, allocation_site, new_js_object_type);
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            js_object.op_arrow().op_arrow() as *mut JSReceiver,
            UncheckedCast_b790(object_properties.op_deref()),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        js_object
    }

    pub unsafe fn NewSlowJSObjectFromMap(this: *mut Self, map: DirectHandle_Map) -> Handle_JSObject {
        Self::NewSlowJSObjectFromMap_i32(
            this,
            map,
            NameDictionary::kInitialCapacity,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    pub unsafe fn NewSlowJSObjectWithPropertiesAndElements(
        this: *mut Self,
        prototype: DirectHandle_JSPrototype,
        properties: DirectHandle_HeapObject,
        elements: DirectHandle_FixedArrayBase,
    ) -> DirectHandle_JSObject {
        let mut object_map =
            DirectHandle_Map::new_Map(Isolate::slow_object_with_object_prototype_map(Self::isolate(this)));
        if Map::prototype(object_map.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(prototype.op_deref().base.base)
        {
            object_map = DirectHandle_Map::new_Map(Map::TransitionRootMapToPrototypeForNewObject(
                Self::isolate(this),
                object_map,
                prototype,
            ));
        }
        let object = DirectHandle_JSObject::new_JSObject(Self::NewJSObjectFromMap(
            this,
            object_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSReceiver::set_raw_properties_or_hash(
            object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
            UncheckedCast_b790(properties.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        if elements.op_deref().base.base.op_ne_1_usize(Self::read_only_roots(this).empty_fixed_array().base.base.base) {
            object_map = JSObject::GetElementsTransitionMap(Self::isolate(this), object, DICTIONARY_ELEMENTS);
            JSObject::MigrateToMap(Self::isolate(this), object, object_map, 0);
            JSObject::set_elements(object.op_arrow().op_arrow().op_arrow(), elements.op_deref(), UPDATE_WRITE_BARRIER);
        }
        object
    }

    pub unsafe fn NewJSArray_ElementsKind(
        this: *mut Self,
        elements_kind: ElementsKind,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
        allocation: AllocationType,
    ) -> Handle_JSArray {
        if capacity == 0 {
            return Self::NewJSArrayWithElements_u32(
                this,
                DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                    this as *mut FactoryBase_Factory,
                )),
                elements_kind,
                length,
                allocation,
            );
        }
        let mut inner_scope = HandleScope::new(Self::isolate(this));
        let _inner_scope = rt::guard(&raw mut inner_scope);
        let elms = Self::NewJSArrayStorage(this, elements_kind, capacity, mode);
        HandleScope::CloseAndEscape_JSArray_Handle(
            &raw mut inner_scope,
            Self::NewJSArrayWithUnverifiedElements(this, elms, elements_kind, length, allocation),
        )
    }

    pub unsafe fn NewJSArrayWithElements_u32(
        this: *mut Self,
        elements: DirectHandle_FixedArrayBase,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_JSArray {
        let array = Self::NewJSArrayWithUnverifiedElements(this, elements, elements_kind, length, allocation);
        array
    }

    pub unsafe fn NewJSArrayWithUnverifiedElements(
        this: *mut Self,
        elements: DirectHandle_FixedArrayBase,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_JSArray {
        let native_context = Isolate::raw_native_context(Self::isolate(this));
        let mut map = Context::GetInitialJSArrayMap(native_context.op_arrow() as *const Context, elements_kind);
        if map.base.is_null() {
            let array_function = Context::array_function(native_context.op_arrow() as *const Context);
            map = JSFunction::initial_map(array_function.op_arrow());
        }
        Self::NewJSArrayWithUnverifiedElements_DirectHandle_Map(
            this,
            direct_handle_Map(map, Self::isolate(this)),
            elements,
            length,
            allocation,
        )
    }

    pub unsafe fn NewJSArrayWithUnverifiedElements_DirectHandle_Map(
        this: *mut Self,
        map: DirectHandle_Map,
        elements: DirectHandle_FixedArrayBase,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_JSArray {
        let array = Cast_JSArray_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw: Tagged_JSArray = array.op_deref();
        JSObject::set_elements(raw.op_arrow() as *mut JSObject, elements.op_deref(), UPDATE_WRITE_BARRIER);
        JSArray::set_length(raw.op_arrow(), Smi::FromUInt(length));
        array
    }

    pub unsafe fn NewJSArrayForTemplateLiteralArray(
        this: *mut Self,
        cooked_strings: DirectHandle_FixedArray,
        raw_strings: DirectHandle_FixedArray,
        function_literal_id: i32,
        slot_id: i32,
    ) -> DirectHandle_JSArray {
        let raw_strings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*raw_strings.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let raw_object = DirectHandle_JSArray::new_JSArray(Self::NewJSArrayWithElements_u32(
            this,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(raw_strings),
            PACKED_ELEMENTS,
            raw_strings_len,
            allocation_type::kOld,
        ));
        Maybe_bool::ToChecked(&JSReceiver::SetIntegrityLevel(
            Self::isolate(this),
            DirectHandle_JSReceiver::new_JSArray_DirectHandle_JSArray(raw_object),
            FROZEN,
            kThrowOnError,
        ));
        let native_context =
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(Self::isolate(this)));
        let cooked_strings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*cooked_strings.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let template_object = Cast_947c(
            Self::NewJSArrayWithUnverifiedElements_DirectHandle_Map(
                this,
                direct_handle_Map(
                    Context::js_array_template_literal_object_map(
                        native_context.op_arrow().op_arrow().op_arrow() as *const Context
                    ),
                    Self::isolate(this),
                ),
                DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(cooked_strings),
                cooked_strings_len,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw_template_object: Tagged_TemplateLiteralObject = template_object.op_deref();
        TemplateLiteralObject::set_raw(raw_template_object.op_arrow(), raw_object.op_deref(), UPDATE_WRITE_BARRIER);
        TemplateLiteralObject::set_function_literal_id(raw_template_object.op_arrow(), function_literal_id);
        TemplateLiteralObject::set_slot_id(raw_template_object.op_arrow(), slot_id);
        DirectHandle_JSArray::new_TemplateLiteralObject(template_object)
    }

    pub unsafe fn NewJSArrayStorage_DirectHandle_JSArray(
        this: *mut Self,
        array: DirectHandle_JSArray,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) {
        if capacity == 0 {
            let raw: Tagged_JSArray = array.op_deref();
            JSArray::set_length(raw.op_arrow(), Smi::zero());
            JSObject::set_elements(
                raw.op_arrow() as *mut JSObject,
                Tagged_FixedArrayBase::new_FixedArray(
                    FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let _inner_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let elms = Self::NewJSArrayStorage(
            this,
            JSObject::GetElementsKind(array.op_arrow().op_arrow().op_arrow() as *const JSObject),
            capacity,
            mode,
        );
        let raw: Tagged_JSArray = array.op_deref();
        JSObject::set_elements(raw.op_arrow() as *mut JSObject, elms.op_deref(), UPDATE_WRITE_BARRIER);
        JSArray::set_length(raw.op_arrow(), Smi::FromUInt(length));
    }

    pub unsafe fn NewJSArrayStorage(
        this: *mut Self,
        elements_kind: ElementsKind,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) -> DirectHandle_FixedArrayBase {
        let mut elms = DirectHandle_FixedArrayBase::new();
        if IsDoubleElementsKind(elements_kind) {
            if mode == array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS {
                elms = DirectHandle_FixedArrayBase::new_FixedArrayBase(FactoryBase_Factory::NewFixedDoubleArray(
                    this as *mut FactoryBase_Factory,
                    capacity,
                    allocation_type::kYoung,
                ));
            } else {
                elms = Self::NewFixedDoubleArrayWithHoles(this, capacity);
            }
        } else if mode == array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS {
            elms = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                this as *mut FactoryBase_Factory,
                capacity,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
        } else {
            elms = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
                this as *mut FactoryBase_Factory,
                capacity,
                allocation_type::kYoung,
            ));
        }
        elms
    }

    pub unsafe fn NewJSWeakMap(this: *mut Self) -> Handle_JSWeakMap {
        let native_context = Isolate::raw_native_context(Self::isolate(this));
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(Context::js_weak_map_fun(native_context.op_arrow() as *const Context).op_arrow()),
            Self::isolate(this),
        );
        let weakmap = Handle_JSWeakMap::new_Tagged_JSWeakMap(
            Cast_JSWeakMap_JSObject_Tagged(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                )
                .op_deref(),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        {
            // Do not leak handles for the hash table, it would make entries strong.
            let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            JSWeakCollection::Initialize(DirectHandle_JSWeakCollection::new_JSWeakMap(weakmap), Self::isolate(this));
        }
        weakmap
    }

    pub unsafe fn NewJSModuleNamespace(this: *mut Self) -> DirectHandle_JSModuleNamespace {
        let map = DirectHandle_Map::new_Map(Isolate::js_module_namespace_map(Self::isolate(this)));
        let module_namespace = DirectHandle_JSModuleNamespace::new_JSModuleNamespace(Cast_2cdb(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let index = FieldIndex::ForDescriptor(
            map.op_deref(),
            InternalIndex::new(JSModuleNamespace::kToStringTagIndex as usize),
        );
        JSObject::FastPropertyAtPut(
            &raw mut (*module_namespace.op_arrow().op_arrow().op_arrow()).base.base.base,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).Module_string().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        module_namespace
    }

    pub unsafe fn NewJSDeferredModuleNamespace(this: *mut Self) -> DirectHandle_JSDeferredModuleNamespace {
        let map = DirectHandle_Map::new_Map(Isolate::js_deferred_module_namespace_map(Self::isolate(this)));
        let deferred_namespace = DirectHandle_JSDeferredModuleNamespace::new_JSDeferredModuleNamespace(Cast_0509(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let index = FieldIndex::ForDescriptor(
            map.op_deref(),
            InternalIndex::new(JSModuleNamespace::kToStringTagIndex as usize),
        );
        JSObject::FastPropertyAtPut(
            &raw mut (*deferred_namespace.op_arrow().op_arrow().op_arrow()).base.base.base.base,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).Deferred_Module_string().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        deferred_namespace
    }

    pub unsafe fn NewJSWrappedFunction(
        this: *mut Self,
        creation_context: DirectHandle_NativeContext,
        target: DirectHandle_Object,
    ) -> DirectHandle_JSWrappedFunction {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Cast_Map_Object_Tagged(
                Context::GetNoCell(
                    creation_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                    Context::WRAPPED_FUNCTION_MAP_INDEX as i32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        // 2. Let wrapped be ! MakeBasicObject(internalSlotsList).
        // 3. Set wrapped.[[Prototype]] to
        // callerRealm.[[Intrinsics]].[[%Function->prototype%]].
        // 4. Set wrapped.[[Call]] as described in 2.1.
        let wrapped = DirectHandle_JSWrappedFunction::new_JSWrappedFunction(Cast_795e(
            Self::NewJSObjectFromMap(
                Isolate::factory(Self::isolate(this)),
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        // 5. Set wrapped.[[WrappedTargetFunction]] to Target.
        JSWrappedFunction::set_wrapped_target_function(
            wrapped.op_arrow().op_arrow().op_arrow(),
            Cast_JSCallable_Object_Tagged(target.op_deref(), SourceLocation::CurrentIfDebug()),
            UPDATE_WRITE_BARRIER,
        );
        // 6. Set wrapped.[[Realm]] to callerRealm.
        JSWrappedFunction::set_context(
            wrapped.op_arrow().op_arrow().op_arrow(),
            creation_context.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        wrapped
    }

    pub unsafe fn NewJSGeneratorObject(
        this: *mut Self,
        function: DirectHandle_JSFunction,
    ) -> DirectHandle_JSGeneratorObject {
        JSFunction::EnsureHasInitialMap(Self::isolate(this), function);
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(function.op_arrow().op_arrow().op_arrow()),
            Self::isolate(this),
        );
        DirectHandle_JSGeneratorObject::new_JSGeneratorObject(Cast_48e5(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn NewJSDisposableStackBase(this: *mut Self) -> DirectHandle_JSDisposableStackBase {
        let native_context =
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(Self::isolate(this)));
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::js_disposable_stack_map(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
            Self::isolate(this),
        );
        let disposable_stack = DirectHandle_JSDisposableStackBase::new_JSDisposableStackBase(Cast_027d(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSDisposableStackBase::set_status(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            JSDisposableStackBase_Status::new(0),
        );
        disposable_stack
    }

    pub unsafe fn NewJSSyncDisposableStack(
        this: *mut Self,
        map: DirectHandle_Map,
    ) -> DirectHandle_JSSyncDisposableStack {
        let disposable_stack = DirectHandle_JSSyncDisposableStack::new_JSSyncDisposableStack(Cast_b942(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSDisposableStackBase::set_status(
            disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
            JSDisposableStackBase_Status::new(0),
        );
        disposable_stack
    }

    pub unsafe fn NewJSAsyncDisposableStack(
        this: *mut Self,
        map: DirectHandle_Map,
    ) -> DirectHandle_JSAsyncDisposableStack {
        let disposable_stack = DirectHandle_JSAsyncDisposableStack::new_JSAsyncDisposableStack(Cast_2f62(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSDisposableStackBase::set_status(
            disposable_stack.op_arrow().op_arrow().op_arrow() as *mut JSDisposableStackBase,
            JSDisposableStackBase_Status::new(0),
        );
        disposable_stack
    }

    pub unsafe fn NewSourceTextModule(
        this: *mut Self,
        sfi: DirectHandle_SharedFunctionInfo,
    ) -> DirectHandle_SourceTextModule {
        let module_info = DirectHandle_SourceTextModuleInfo::new_Tagged_SourceTextModuleInfo(
            ScopeInfo::ModuleDescriptorInfo(
                SharedFunctionInfo::scope_info(sfi.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            Self::isolate(this),
        );
        let exports = DirectHandle_ObjectHashTable::new_ObjectHashTable(HashTable_ObjectHashTable_132a::New_Isolate(
            Self::isolate(this),
            SourceTextModuleInfo::RegularExportCount(module_info.op_arrow().op_arrow().op_arrow()),
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let regular_exports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            this as *mut FactoryBase_Factory,
            SourceTextModuleInfo::RegularExportCount(module_info.op_arrow().op_arrow().op_arrow()),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let regular_imports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*SourceTextModuleInfo::regular_imports(module_info.op_arrow().op_arrow().op_arrow())
                .op_arrow())
            .base
            .base,
        ));
        let regular_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            this as *mut FactoryBase_Factory,
            regular_imports_len,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let requested_modules_length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*SourceTextModuleInfo::module_requests(module_info.op_arrow().op_arrow().op_arrow())
                .op_arrow())
            .base
            .base,
        ));
        let requested_modules = DirectHandle_FixedArray::new_FixedArray(if requested_modules_length > 0 {
            FactoryBase_Factory::NewFixedArray(
                this as *mut FactoryBase_Factory,
                requested_modules_length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
        } else {
            FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory)
        });
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let module = Cast_SourceTextModule_4c08(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::source_text_module_map(
                    this as *mut FactoryBase_Factory,
                )),
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        SourceTextModule::set_code(
            module.op_arrow(),
            Tagged_0e25::new_SharedFunctionInfo(sfi.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        Module::set_status(module.op_arrow() as *mut Module, Module::kUnlinked);
        Module::set_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_exports(module.op_arrow() as *mut Module, exports.op_deref(), UPDATE_WRITE_BARRIER);
        SourceTextModule::set_regular_exports(module.op_arrow(), regular_exports.op_deref(), UPDATE_WRITE_BARRIER);
        SourceTextModule::set_regular_imports(module.op_arrow(), regular_imports.op_deref(), UPDATE_WRITE_BARRIER);
        Module::set_hash(
            module.op_arrow() as *mut Module,
            Isolate::GenerateIdentityHash(Self::isolate(this), Smi::kMaxValue as u32),
        );
        SourceTextModule::set_requested_modules(module.op_arrow(), requested_modules.op_deref(), UPDATE_WRITE_BARRIER);
        Module::set_exception(
            module.op_arrow() as *mut Module,
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_import_meta(
            module.op_arrow(),
            Tagged_Union_TheHole_JSObject::new_ReadOnly_TheHole(roots.the_hole_value()),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_dfs_index(module.op_arrow(), -1);
        SourceTextModule::set_dfs_ancestor_index(module.op_arrow(), -1);
        SourceTextModule::set_flags(module.op_arrow(), SourceTextModule_Flags::new(0));
        SourceTextModule::set_has_toplevel_await(
            module.op_arrow(),
            IsModuleWithTopLevelAwait(SharedFunctionInfo::kind(sfi.op_arrow().op_arrow().op_arrow())),
        );
        SourceTextModule::set_async_evaluation_ordinal(module.op_arrow(), SourceTextModule::kNotAsyncEvaluated);
        SourceTextModule::set_cycle_root(
            module.op_arrow(),
            Tagged_Union_SourceTextModule_TheHole::new_ReadOnly_TheHole(roots.the_hole_value()),
            SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_async_parent_modules(
            module.op_arrow(),
            Tagged_ArrayList::new_ReadOnly_ArrayList(roots.empty_array_list()),
            UPDATE_WRITE_BARRIER,
        );
        SourceTextModule::set_pending_async_dependencies(module.op_arrow(), 0);
        direct_handle_SourceTextModule(module, Self::isolate(this))
    }

    pub unsafe fn NewSyntheticModule(
        this: *mut Self,
        module_name: DirectHandle_String_,
        export_names: DirectHandle_FixedArray,
        evaluation_steps: Option<unsafe fn(usize, usize) -> MaybeLocal_Promise>,
        host_defined_options: DirectHandle_Object,
    ) -> Handle_SyntheticModule {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let exports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*export_names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let exports = DirectHandle_ObjectHashTable::new_ObjectHashTable(HashTable_ObjectHashTable_132a::New_Isolate(
            Self::isolate(this),
            exports_len,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let evaluation_steps_foreign = DirectHandle_Foreign::new_Foreign(Self::NewForeign_82(
            this,
            rt::fn_address(evaluation_steps),
            allocation_type::kYoung,
        ));
        let module = Cast_SyntheticModule_995f(
            Self::New(
                this,
                DirectHandle_Map::new_Map(FactoryBase_Factory::synthetic_module_map(this as *mut FactoryBase_Factory)),
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Module::set_hash(
            module.op_arrow() as *mut Module,
            Isolate::GenerateIdentityHash(Self::isolate(this), Smi::kMaxValue as u32),
        );
        Module::set_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_status(module.op_arrow() as *mut Module, Module::kUnlinked);
        Module::set_exception(
            module.op_arrow() as *mut Module,
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        SyntheticModule::set_name(module.op_arrow(), module_name.op_deref(), UPDATE_WRITE_BARRIER);
        SyntheticModule::set_export_names(module.op_arrow(), export_names.op_deref(), UPDATE_WRITE_BARRIER);
        Module::set_exports(module.op_arrow() as *mut Module, exports.op_deref(), UPDATE_WRITE_BARRIER);
        SyntheticModule::set_evaluation_steps(
            module.op_arrow(),
            evaluation_steps_foreign.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        SyntheticModule::set_host_defined_options(
            module.op_arrow(),
            host_defined_options.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        handle_SyntheticModule(module, Self::isolate(this))
    }

    pub unsafe fn NewJSArrayBuffer(
        this: *mut Self,
        mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
        allocation: AllocationType,
    ) -> Handle_JSArrayBuffer {
        let _backing_store = rt::guard(&raw mut backing_store);
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        let mut resizable_by_js = ResizableFlag::new(false);
        if *ResizableFlag::to_bool_ref(&BackingStore::is_resizable_by_js(backing_store.op_arrow())) {
            resizable_by_js = ResizableFlag::new(true);
        }
        let result = Cast_JSArrayBuffer_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSArrayBuffer::Setup(
            result.op_arrow().op_arrow(),
            SharedFlag::base_new_bool_ref_758fd(false),
            resizable_by_js,
            __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut backing_store),
            Self::isolate(this),
            Tagged_MaybeObject::new_Smi(JSArrayBuffer::kNoView),
        );
        result
    }

    pub unsafe fn NewJSArrayBufferAndBackingStore(
        this: *mut Self,
        byte_length: usize,
        initialized: InitializedFlag,
        allocation: AllocationType,
    ) -> MaybeHandle_JSArrayBuffer {
        Self::NewJSArrayBufferAndBackingStore_usize(
            this,
            byte_length,
            byte_length,
            initialized,
            ResizableFlag::new(false),
            allocation,
        )
    }

    pub unsafe fn NewJSArrayBufferAndBackingStore_usize(
        this: *mut Self,
        byte_length: usize,
        max_byte_length: usize,
        initialized: InitializedFlag,
        resizable: ResizableFlag,
        allocation: AllocationType,
    ) -> MaybeHandle_JSArrayBuffer {
        let mut backing_store =
            __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        let _backing_store = rt::guard(&raw mut backing_store);
        if *ResizableFlag::to_bool_ref(&raw const resizable) {
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            if JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                Self::isolate(this),
                byte_length,
                max_byte_length,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            )
            .IsNothing()
            {
                return MaybeHandle_JSArrayBuffer::new();
            }
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::isolate(this),
                    byte_length,
                    max_byte_length,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
            if !backing_store.to_bool() {
                return MaybeHandle_JSArrayBuffer::new();
            }
        } else if byte_length > 0 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::isolate(this),
                    byte_length,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    initialized,
                ))
                .0,
            );
            if !backing_store.to_bool() {
                return MaybeHandle_JSArrayBuffer::new();
            }
        }
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        let array_buffer = Cast_JSArrayBuffer_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSArrayBuffer::Setup(
            array_buffer.op_arrow().op_arrow(),
            SharedFlag::base_new_bool_ref_758fd(false),
            resizable,
            __Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store),
            Self::isolate(this),
            Tagged_MaybeObject::new_Smi(JSArrayBuffer::kNoView),
        );
        MaybeHandle_JSArrayBuffer::new_JSArrayBuffer(array_buffer)
    }

    pub unsafe fn NewJSSharedArrayBuffer(
        this: *mut Self,
        mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
    ) -> Handle_JSArrayBuffer {
        let _backing_store = rt::guard(&raw mut backing_store);
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(
                Context::shared_array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        let result = Cast_JSArrayBuffer_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let resizable: ResizableFlag =
            if *ResizableFlag::to_bool_ref(&BackingStore::is_resizable_by_js(backing_store.op_arrow())) {
                ResizableFlag::new(true)
            } else {
                ResizableFlag::new(false)
            };
        JSArrayBuffer::Setup(
            result.op_arrow().op_arrow(),
            SharedFlag::base_new_bool_ref_758fd(true),
            resizable,
            __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut backing_store),
            Self::isolate(this),
            Tagged_MaybeObject::new_Smi(JSArrayBuffer::kNoView),
        );
        result
    }

    pub unsafe fn NewJSIteratorResult(
        this: *mut Self,
        value: DirectHandle_Object,
        done: bool,
    ) -> DirectHandle_JSIteratorResult {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::iterator_result_map(
                Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let js_iter_result =
            DirectHandle_JSIteratorResult::new_JSIteratorResult(Cast_JSIteratorResult_JSObject_Handle(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        let raw: Tagged_JSIteratorResult = js_iter_result.op_deref();
        JSIteratorResult::set_value(raw.op_arrow(), value.op_deref(), SKIP_WRITE_BARRIER);
        JSIteratorResult::set_done(
            raw.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::ToBoolean(this as *mut FactoryBase_Factory, done).op_deref().base.base,
            ),
            SKIP_WRITE_BARRIER,
        );
        js_iter_result
    }

    pub unsafe fn NewJSAsyncFromSyncIterator(
        this: *mut Self,
        sync_iterator: DirectHandle_JSReceiver,
        next: DirectHandle_Object,
    ) -> DirectHandle_JSAsyncFromSyncIterator {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::async_from_sync_iterator_map(
                Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let iterator = DirectHandle_JSAsyncFromSyncIterator::new_JSAsyncFromSyncIterator(Cast_0e12(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let raw: Tagged_JSAsyncFromSyncIterator = iterator.op_deref();
        JSAsyncFromSyncIterator::set_sync_iterator(raw.op_arrow(), sync_iterator.op_deref(), SKIP_WRITE_BARRIER);
        JSAsyncFromSyncIterator::set_next(raw.op_arrow(), next.op_deref(), SKIP_WRITE_BARRIER);
        iterator
    }

    pub unsafe fn NewJSMap(this: *mut Self) -> DirectHandle_JSMap {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::js_map_map(Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context),
            Self::isolate(this),
        );
        let js_map = DirectHandle_JSMap::new_JSMap(Cast_JSMap_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSMap::Initialize(js_map, Self::isolate(this));
        js_map
    }

    pub unsafe fn NewJSSet(this: *mut Self) -> DirectHandle_JSSet {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::js_set_map(Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context),
            Self::isolate(this),
        );
        let js_set = DirectHandle_JSSet::new_JSSet(Cast_JSSet_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSSet::Initialize(js_set, Self::isolate(this));
        js_set
    }

    pub unsafe fn TypeAndSizeForElementsKind(
        kind: ElementsKind,
        array_type: *mut ExternalArrayType,
        element_size: *mut usize,
    ) {
        match kind {
            UINT8_ELEMENTS => {
                *array_type = kExternalUint8Array;
                *element_size = size_of::<u8>();
            }
            INT8_ELEMENTS => {
                *array_type = kExternalInt8Array;
                *element_size = size_of::<i8>();
            }
            UINT16_ELEMENTS => {
                *array_type = kExternalUint16Array;
                *element_size = size_of::<u16>();
            }
            INT16_ELEMENTS => {
                *array_type = kExternalInt16Array;
                *element_size = size_of::<i16>();
            }
            UINT32_ELEMENTS => {
                *array_type = kExternalUint32Array;
                *element_size = size_of::<u32>();
            }
            INT32_ELEMENTS => {
                *array_type = kExternalInt32Array;
                *element_size = size_of::<i32>();
            }
            BIGUINT64_ELEMENTS => {
                *array_type = kExternalBigUint64Array;
                *element_size = size_of::<usize>();
            }
            BIGINT64_ELEMENTS => {
                *array_type = kExternalBigInt64Array;
                *element_size = size_of::<isize>();
            }
            UINT8_CLAMPED_ELEMENTS => {
                *array_type = kExternalUint8ClampedArray;
                *element_size = size_of::<u8>();
            }
            FLOAT32_ELEMENTS => {
                *array_type = kExternalFloat32Array;
                *element_size = size_of::<f32>();
            }
            FLOAT64_ELEMENTS => {
                *array_type = kExternalFloat64Array;
                *element_size = size_of::<f64>();
            }
            FLOAT16_ELEMENTS => {
                *array_type = kExternalFloat16Array;
                *element_size = size_of::<u16>();
            }
            RAB_GSAB_UINT8_ELEMENTS => {
                *array_type = kExternalUint8Array;
                *element_size = size_of::<u8>();
            }
            RAB_GSAB_INT8_ELEMENTS => {
                *array_type = kExternalInt8Array;
                *element_size = size_of::<i8>();
            }
            RAB_GSAB_UINT16_ELEMENTS => {
                *array_type = kExternalUint16Array;
                *element_size = size_of::<u16>();
            }
            RAB_GSAB_INT16_ELEMENTS => {
                *array_type = kExternalInt16Array;
                *element_size = size_of::<i16>();
            }
            RAB_GSAB_UINT32_ELEMENTS => {
                *array_type = kExternalUint32Array;
                *element_size = size_of::<u32>();
            }
            RAB_GSAB_INT32_ELEMENTS => {
                *array_type = kExternalInt32Array;
                *element_size = size_of::<i32>();
            }
            RAB_GSAB_BIGUINT64_ELEMENTS => {
                *array_type = kExternalBigUint64Array;
                *element_size = size_of::<usize>();
            }
            RAB_GSAB_BIGINT64_ELEMENTS => {
                *array_type = kExternalBigInt64Array;
                *element_size = size_of::<isize>();
            }
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS => {
                *array_type = kExternalUint8ClampedArray;
                *element_size = size_of::<u8>();
            }
            RAB_GSAB_FLOAT32_ELEMENTS => {
                *array_type = kExternalFloat32Array;
                *element_size = size_of::<f32>();
            }
            RAB_GSAB_FLOAT64_ELEMENTS => {
                *array_type = kExternalFloat64Array;
                *element_size = size_of::<f64>();
            }
            RAB_GSAB_FLOAT16_ELEMENTS => {
                *array_type = kExternalFloat16Array;
                *element_size = size_of::<u16>();
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn NewJSArrayBufferView(
        this: *mut Self,
        map: DirectHandle_Map,
        elements: DirectHandle_FixedArrayBase,
        buffer: DirectHandle_JSArrayBuffer,
        byte_offset: usize,
        byte_length: usize,
    ) -> Handle_JSArrayBufferView {
        if !IsRabGsabTypedArrayElementsKind(Map::elements_kind(map.op_arrow().op_arrow().op_arrow())) {
            let _cmp = CmpLEImpl_usize_usize(
                byte_length,
                JSArrayBuffer::GetByteLength(buffer.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"byte_length <= buffer->GetByteLength()");
            let _cmp = CmpLEImpl_usize_usize(
                byte_offset,
                JSArrayBuffer::GetByteLength(buffer.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"byte_offset <= buffer->GetByteLength()");
            let _cmp = CmpLEImpl_usize_usize(
                byte_offset.wrapping_add(byte_length),
                JSArrayBuffer::GetByteLength(buffer.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"byte_offset + byte_length <= buffer->GetByteLength()");
        }
        let array_buffer_view = Cast_ff84(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw: Tagged_JSArrayBufferView = array_buffer_view.op_deref();
        JSObject::set_elements(&raw mut (*raw.op_arrow()).base.base, elements.op_deref(), SKIP_WRITE_BARRIER);
        JSArrayBufferView::set_buffer(raw.op_arrow(), buffer.op_deref(), SKIP_WRITE_BARRIER);
        JSArrayBufferView::set_byte_offset(raw.op_arrow(), byte_offset);
        JSArrayBufferView::set_byte_length(raw.op_arrow(), byte_length);
        JSArrayBufferView::set_bit_field(raw.op_arrow(), JSArrayBufferView_Bits::new(0));
        JSArrayBuffer::AttachView(buffer.op_arrow().op_arrow().op_arrow(), array_buffer_view.op_deref());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        InitEmbedderFields(
            Tagged_JSObject::new_JSArrayBufferView(raw),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
        array_buffer_view
    }

    pub unsafe fn NewJSTypedArray(
        this: *mut Self,
        type_: ExternalArrayType,
        buffer: DirectHandle_JSArrayBuffer,
        byte_offset: usize,
        mut length: usize,
        is_length_tracking: bool,
    ) -> Handle_JSTypedArray {
        let mut element_size: usize = 0;
        let mut elements_kind: ElementsKind = 0;
        JSTypedArray::ForFixedTypedArray(type_, &raw mut element_size, &raw mut elements_kind);
        let is_backed_by_rab: bool =
            *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(buffer.op_arrow().op_arrow().op_arrow()))
                && !*SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow().op_arrow().op_arrow()));
        let mut map = DirectHandle_Map::new();
        if is_backed_by_rab || is_length_tracking {
            map = direct_handle_Map(
                NativeContext::TypedArrayElementsKindToRabGsabCtorMap(
                    Isolate::raw_native_context(Self::isolate(this)).op_arrow(),
                    elements_kind,
                ),
                Self::isolate(this),
            );
        } else {
            map = direct_handle_Map(
                NativeContext::TypedArrayElementsKindToCtorMap(
                    Isolate::raw_native_context(Self::isolate(this)).op_arrow(),
                    elements_kind,
                ),
                Self::isolate(this),
            );
        }
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking TypedArrays have
            // their length and byte_length set to 0.
            length = 0;
        }
        let _cmp = CmpLEImpl_usize_usize(length, rt::div(JSTypedArray::kMaxByteLength, element_size));
        rt::check!(_cmp, V8_Fatal, c"length <= JSTypedArray::kMaxByteLength / element_size");
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(byte_offset, element_size));
        rt::check!(_cmp, V8_Fatal, c"0 == byte_offset % element_size");
        let byte_length: usize = length.wrapping_mul(element_size);
        let typed_array = Cast_JSTypedArray_838a(
            Self::NewJSArrayBufferView(
                this,
                map,
                DirectHandle_FixedArrayBase::new_ByteArray(FactoryBase_Factory::empty_byte_array(
                    this as *mut FactoryBase_Factory,
                )),
                buffer,
                byte_offset,
                byte_length,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw: Tagged_JSTypedArray = typed_array.op_deref();
        JSTypedArray::SetOffHeapDataPtr(
            raw.op_arrow(),
            Self::isolate(this),
            JSArrayBuffer::backing_store(buffer.op_arrow().op_arrow().op_arrow()),
            byte_offset,
        );
        JSArrayBufferView::set_is_length_tracking(raw.op_arrow() as *mut JSArrayBufferView, is_length_tracking);
        JSArrayBufferView::set_is_backed_by_rab(raw.op_arrow() as *mut JSArrayBufferView, is_backed_by_rab);
        typed_array
    }

    pub unsafe fn NewJSDataViewOrRabGsabDataView(
        this: *mut Self,
        buffer: DirectHandle_JSArrayBuffer,
        byte_offset: usize,
        mut byte_length: usize,
        is_length_tracking: bool,
    ) -> Handle_JSDataViewOrRabGsabDataView {
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking DataViews have their
            // byte_length set to 0.
            byte_length = 0;
        }
        let is_backed_by_rab: bool =
            !*SharedFlag::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow().op_arrow().op_arrow()))
                && *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                    buffer.op_arrow().op_arrow().op_arrow(),
                ));
        let mut map = DirectHandle_Map::new();
        if is_backed_by_rab || is_length_tracking {
            map = direct_handle_Map(
                Context::js_rab_gsab_data_view_map(
                    Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
                ),
                Self::isolate(this),
            );
        } else {
            map = direct_handle_Map(
                JSFunction::initial_map(
                    Context::data_view_fun(
                        Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
                    )
                    .op_arrow(),
                ),
                Self::isolate(this),
            );
        }
        let obj = Cast_e832(
            Self::NewJSArrayBufferView(
                this,
                map,
                DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                    this as *mut FactoryBase_Factory,
                )),
                buffer,
                byte_offset,
                byte_length,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSDataViewOrRabGsabDataView::set_data_pointer(
            obj.op_arrow().op_arrow(),
            Self::isolate(this),
            (JSArrayBuffer::backing_store(buffer.op_arrow().op_arrow().op_arrow()) as *mut u8).add(byte_offset)
                as *mut rt::c_void,
        );
        JSArrayBufferView::set_is_length_tracking(
            obj.op_arrow().op_arrow() as *mut JSArrayBufferView,
            is_length_tracking,
        );
        JSArrayBufferView::set_is_backed_by_rab(obj.op_arrow().op_arrow() as *mut JSArrayBufferView, is_backed_by_rab);
        obj
    }

    pub unsafe fn NewJSUint8ArraySetFromResult(
        this: *mut Self,
        read: DirectHandle_Number,
        written: DirectHandle_Number,
    ) -> DirectHandle_JSUint8ArraySetFromResult {
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::set_unit8_array_result_map(
                Isolate::native_context(Self::isolate(this)).op_arrow().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let js_uint8_array_set_from_result =
            DirectHandle_JSUint8ArraySetFromResult::new_JSUint8ArraySetFromResult(Cast_5d6e(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        let raw: Tagged_JSUint8ArraySetFromResult = js_uint8_array_set_from_result.op_deref();
        JSUint8ArraySetFromResult::set_read(raw.op_arrow(), read.op_deref().base, SKIP_WRITE_BARRIER);
        JSUint8ArraySetFromResult::set_written(raw.op_arrow(), written.op_deref().base, SKIP_WRITE_BARRIER);
        js_uint8_array_set_from_result
    }

    pub unsafe fn NewJSBoundFunction(
        this: *mut Self,
        target_function: DirectHandle_JSReceiver,
        bound_this: DirectHandle_JSAny,
        bound_args: Vector_DirectHandle_Object,
        prototype: DirectHandle_JSPrototype,
    ) -> MaybeDirectHandle_JSBoundFunction {
        if bound_args.length() >= Code::kMaxArguments {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Self::NewRangeError(Isolate::factory(isolate__), message_template::kTooManyArguments)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSBoundFunction::new(kNullMaybe);
        }
        rt::local!(save, SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(
            save,
            Self::isolate(this),
            Tagged_Context::new_NativeContext(*optional_Tagged_NativeContext::__Cr_value_51438(
                &mut JSReceiver::GetCreationContext(target_function.op_arrow().op_arrow().op_arrow()),
            )),
        );
        let _save = rt::guard(save);
        // Create the [[BoundArguments]] for the result.
        let mut bound_arguments = DirectHandle_FixedArray::new();
        if bound_args.empty() {
            bound_arguments = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                this as *mut FactoryBase_Factory,
            ));
        } else {
            bound_arguments = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                this as *mut FactoryBase_Factory,
                bound_args.length() as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let mut i: i32 = 0;
            while i < bound_args.length() {
                TaggedArrayBase_FixedArray_Object::set(
                    bound_arguments.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    (*bound_args.op_index(i as usize)).op_deref(),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                i = i.wrapping_add(1);
            }
        }
        // Setup the map for the JSBoundFunction instance.
        let mut map = DirectHandle_Map::new_Map(if IsConstructor_Tagged_HeapObject(target_function.op_deref().base) {
            Isolate::bound_function_with_constructor_map(Self::isolate(this))
        } else {
            Isolate::bound_function_without_constructor_map(Self::isolate(this))
        });
        if Map::prototype(map.op_arrow().op_arrow().op_arrow()).base.base.op_ne_1_usize(prototype.op_deref().base.base)
        {
            map = DirectHandle_Map::new_Map(Map::TransitionRootMapToPrototypeForNewObject(
                Self::isolate(this),
                map,
                prototype,
            ));
        }
        // Setup the JSBoundFunction instance.
        let result = DirectHandle_JSBoundFunction::new_JSBoundFunction(Cast_JSBoundFunction_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        let raw: Tagged_JSBoundFunction = result.op_deref();
        JSBoundFunction::set_bound_target_function(
            raw.op_arrow(),
            Cast_JSCallable_JSReceiver_Tagged(target_function.op_deref(), SourceLocation::CurrentIfDebug()),
            SKIP_WRITE_BARRIER,
        );
        JSBoundFunction::set_bound_this(
            raw.op_arrow(),
            Tagged_accb::new_JSAny(bound_this.op_deref()),
            SKIP_WRITE_BARRIER,
        );
        JSBoundFunction::set_bound_arguments(raw.op_arrow(), bound_arguments.op_deref(), SKIP_WRITE_BARRIER);
        MaybeDirectHandle_JSBoundFunction::new_JSBoundFunction(result)
    }

    // ES6 section 9.5.15 ProxyCreate (target, handler)
    pub unsafe fn NewJSProxy(
        this: *mut Self,
        target: DirectHandle_JSReceiver,
        handler: DirectHandle_JSReceiver,
        revocable: bool,
    ) -> Handle_JSProxy {
        // Allocate the proxy object.
        let map = DirectHandle_Map::new_Map(if IsCallable_Tagged_HeapObject(target.op_deref().base) {
            if IsConstructor_Tagged_HeapObject(target.op_deref().base) {
                Isolate::proxy_constructor_map(Self::isolate(this))
            } else {
                Isolate::proxy_callable_map(Self::isolate(this))
            }
        } else {
            Isolate::proxy_map(Self::isolate(this))
        });
        let result = Cast_JSProxy_HeapObject_Tagged(
            Self::New(this, map, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        JSReceiver::initialize_properties(result.op_arrow() as *mut JSReceiver, Self::isolate(this));
        JSProxy::set_target(
            result.op_arrow(),
            Tagged_JSPrototype::new_JSReceiver(target.op_deref()),
            SKIP_WRITE_BARRIER,
        );
        JSProxy::set_handler(
            result.op_arrow(),
            Tagged_JSPrototype::new_JSReceiver(handler.op_deref()),
            SKIP_WRITE_BARRIER,
        );
        JSProxy::set_flags(result.op_arrow(), BitField_bool_0_1::encode(revocable) as i32);
        handle_JSProxy(result, Self::isolate(this))
    }

    pub unsafe fn NewUninitializedJSGlobalProxy(this: *mut Self, size: i32) -> Handle_JSGlobalProxy {
        // Create an empty shell of a JSGlobalProxy that needs to be reinitialized
        // via ReinitializeJSGlobalProxy later.
        let map = DirectHandle_Map::new_Map(Self::NewContextlessMap(
            this,
            JS_GLOBAL_PROXY_TYPE,
            size,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        // Maintain invariant expected from any JSGlobalProxy.
        let raw: Tagged_Map = map.op_deref();
        Map::set_is_access_check_needed(raw.op_arrow(), true);
        Map::set_may_have_interesting_properties(raw.op_arrow(), true);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), raw);
        }
        let proxy = Cast_JSGlobalProxy_JSObject_Handle(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kOld,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Create identity hash early in case there is any JS collection containing
        // a global proxy key and needs to be rehashed after deserialization.
        JSReceiver::GetOrCreateIdentityHash(
            &raw mut (*proxy.op_arrow().op_arrow()).base.base.base.base,
            Self::isolate(this),
        );
        proxy
    }

    pub unsafe fn ReinitializeJSGlobalProxy(
        this: *mut Self,
        object: DirectHandle_JSGlobalProxy,
        constructor: DirectHandle_JSFunction,
    ) {
        let mut map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(constructor.op_arrow().op_arrow().op_arrow()),
            Self::isolate(this),
        );
        let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base.base.base.base),
            Self::isolate(this),
        );
        // The proxy's hash should be retained across reinitialization.
        let raw_properties_or_hash = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            JSReceiver::raw_properties_or_hash(
                &raw const (*object.op_arrow().op_arrow().op_arrow()).base.base.base.base,
            )
            .base,
            Self::isolate(this),
        );
        if Map::is_prototype_map(old_map.op_arrow().op_arrow().op_arrow()) {
            map = DirectHandle_Map::new_Map(Map::Copy_(
                Self::isolate(this),
                map,
                c"CopyAsPrototypeForJSGlobalProxy".as_ptr(),
                SPECIAL_TRANSITION,
            ));
            Map::set_is_prototype_map(map.op_arrow().op_arrow().op_arrow(), true);
        }
        JSObject::NotifyMapChange(old_map, map, Self::isolate(this));
        Map::NotifyLeafMapLayoutChange(old_map.op_arrow().op_arrow().op_arrow(), Self::isolate(this));
        // In order to keep heap in consistent state there must be no allocations
        // before object re-initialization is finished.
        // Reset the map for the object.
        let raw: Tagged_JSGlobalProxy = object.op_deref();
        HeapObject::set_map_Isolate(
            &raw mut (*raw.op_arrow()).base.base.base.base.base,
            Self::isolate(this),
            map.op_deref(),
            kReleaseStore,
        );
        // Reinitialize the object from the constructor map.
        Self::InitializeJSObjectFromMap(
            this,
            map.op_deref(),
            Tagged_JSObject::new_JSGlobalProxy(raw),
            optional_cd02::new_3c4e(UncheckedCast_487d(raw_properties_or_hash.op_deref())),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
    }

    pub unsafe fn NewJSMessageObject(
        this: *mut Self,
        message: MessageTemplate,
        argument: DirectHandle_Object,
        start_position: i32,
        end_position: i32,
        shared_info: DirectHandle_SharedFunctionInfo,
        bytecode_offset: i32,
        script: DirectHandle_Script,
        stack_trace: DirectHandle_StackTraceInfo,
    ) -> Handle_JSMessageObject {
        let map = DirectHandle_Map::new_Map(FactoryBase_Factory::message_object_map(this as *mut FactoryBase_Factory));
        let message_obj =
            Cast_JSMessageObject_d48e(Self::New(this, map, allocation_type::kYoung), SourceLocation::CurrentIfDebug());
        JSReceiver::set_raw_properties_or_hash(
            &raw mut (*message_obj.op_arrow()).base.base,
            Tagged_1f9b::new_FixedArray(
                FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
            ),
            SKIP_WRITE_BARRIER,
        );
        JSObject::initialize_elements(message_obj.op_arrow() as *mut JSObject);
        JSObject::set_elements(
            message_obj.op_arrow() as *mut JSObject,
            Tagged_FixedArrayBase::new_FixedArray(
                FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
            ),
            SKIP_WRITE_BARRIER,
        );
        JSMessageObject::set_type(message_obj.op_arrow(), message);
        if argument.is_null() {
            JSMessageObject::set_argument(
                message_obj.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    FactoryBase_Factory::the_hole_value(this as *mut FactoryBase_Factory).op_deref().base.base,
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            JSMessageObject::set_argument(message_obj.op_arrow(), argument.op_deref(), SKIP_WRITE_BARRIER);
        }
        JSMessageObject::set_start_position(message_obj.op_arrow(), start_position);
        JSMessageObject::set_end_position(message_obj.op_arrow(), end_position);
        JSMessageObject::set_script(message_obj.op_arrow(), script.op_deref(), SKIP_WRITE_BARRIER);
        if start_position >= 0 {
            // If there's a start_position, then there's no need to store the
            // SharedFunctionInfo as it will never be necessary to regenerate the
            // position.
            JSMessageObject::set_shared_info(
                message_obj.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base),
                UPDATE_WRITE_BARRIER,
            );
            JSMessageObject::set_bytecode_offset(message_obj.op_arrow(), Smi::FromInt(0));
        } else {
            JSMessageObject::set_bytecode_offset(message_obj.op_arrow(), Smi::FromInt(bytecode_offset));
            if shared_info.is_null() {
                JSMessageObject::set_shared_info(
                    message_obj.op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(-1).base),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                JSMessageObject::set_shared_info(
                    message_obj.op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(shared_info.op_deref().base.base),
                    SKIP_WRITE_BARRIER,
                );
            }
        }
        if stack_trace.is_null() {
            JSMessageObject::set_stack_trace(
                message_obj.op_arrow(),
                Tagged_Union_StackTraceInfo_TheHole::new_TheHole(
                    FactoryBase_Factory::the_hole_value(this as *mut FactoryBase_Factory).op_deref(),
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            JSMessageObject::set_stack_trace(
                message_obj.op_arrow(),
                Tagged_Union_StackTraceInfo_TheHole::new_StackTraceInfo(stack_trace.op_deref()),
                SKIP_WRITE_BARRIER,
            );
        }
        JSMessageObject::set_error_level(
            message_obj.op_arrow(),
            crate::include::v8_isolate::Isolate::kMessageError as i32,
        );
        handle_JSMessageObject(message_obj, Self::isolate(this))
    }

    pub unsafe fn NewSharedFunctionInfoForApiFunction(
        this: *mut Self,
        maybe_name: MaybeDirectHandle_String_,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        kind: FunctionKind,
    ) -> Handle_SharedFunctionInfo {
        FactoryBase_Factory::NewSharedFunctionInfo_MaybeDirectHandle_String_(
            this as *mut FactoryBase_Factory,
            maybe_name,
            MaybeDirectHandle_HeapObject::new_FunctionTemplateInfo(function_template_info),
            builtin::NoBuiltinId,
            FunctionTemplateInfo::length(function_template_info.op_arrow().op_arrow().op_arrow()) as i32,
            kDontAdapt,
            kind,
        )
    }

    pub unsafe fn NewSharedFunctionInfoForBuiltin(
        this: *mut Self,
        maybe_name: MaybeDirectHandle_String_,
        builtin: Builtin,
        len: i32,
        adapt: AdaptArguments,
        kind: FunctionKind,
    ) -> Handle_SharedFunctionInfo {
        FactoryBase_Factory::NewSharedFunctionInfo_MaybeDirectHandle_String_(
            this as *mut FactoryBase_Factory,
            maybe_name,
            MaybeDirectHandle_HeapObject::new(),
            builtin,
            len,
            adapt,
            kind,
        )
    }

    pub unsafe fn NewInterpreterData(
        this: *mut Self,
        bytecode_array: DirectHandle_BytecodeArray,
        code: DirectHandle_Code,
    ) -> DirectHandle_InterpreterData {
        let map: Tagged_Map = FactoryBase_Factory::interpreter_data_map(this as *mut FactoryBase_Factory).op_deref();
        let interpreter_data = TrustedCast_InterpreterData_6810(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kTrusted,
                FactoryBase_Factory::interpreter_data_map(this as *mut FactoryBase_Factory).op_deref(),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        InterpreterData::set_bytecode_array(
            interpreter_data.op_arrow(),
            bytecode_array.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        InterpreterData::set_interpreter_trampoline(interpreter_data.op_arrow(), code.op_deref(), UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(
            interpreter_data.op_arrow() as *mut ExposedTrustedObject,
            Self::isolate(this),
        );
        direct_handle_InterpreterData(interpreter_data, Self::isolate(this))
    }

    pub unsafe fn SizeToString(this: *mut Self, value: usize, check_cache: bool) -> Handle_String_ {
        let mut result = Handle_String_::new();
        let cache_mode: NumberCacheMode =
            if check_cache { number_cache_mode::kBoth } else { number_cache_mode::kIgnore };
        if value <= Smi::kMaxValue as usize {
            let int32v = value as i32;
            // SmiToString sets the hash when needed, we can return immediately.
            return FactoryBase_Factory::SmiToString(
                this as *mut FactoryBase_Factory,
                Smi::FromInt(int32v),
                cache_mode,
            );
        } else if value as f64 <= kMaxSafeInteger {
            let double_value = value as f64;
            // The value is already out of Smi range, so canonicalization can't
            // succeed. Skip it.
            result =
                FactoryBase_Factory::DoubleToString(this as *mut FactoryBase_Factory, double_value, false, cache_mode);
        } else {
            rt::local!(arr, [i8; 32]);
            let buffer = Vector_i8::new_i8_ptr(arr as *mut i8, size_of::<[i8; 32]>());
            // Build the string backwards from the least significant digit.
            let mut i: i32 = buffer.length();
            let mut value_copy = value;
            i = i.wrapping_sub(1);
            *buffer.op_index(i as usize) = 0;
            loop {
                i = i.wrapping_sub(1);
                *buffer.op_index(i as usize) = (b'0' as usize).wrapping_add(value_copy % 10) as i8;
                value_copy = value_copy / 10;
                if value_copy <= 0 {
                    break;
                }
            }
            let string: *mut i8 = buffer.begin().offset(i as isize);
            // No way to cache this; we'd need an {Object} to use as key.
            result = FactoryBase_Factory::NewStringFromAsciiChecked(
                this as *mut FactoryBase_Factory,
                string,
                allocation_type::kYoung,
            );
        }
        let raw: Tagged_String_ = result.op_deref();
        if value <= JSArray::kMaxArrayIndex as usize
            && Name::raw_hash_field(raw.op_arrow() as *const Name) == Name::kEmptyHashField as u32
        {
            let raw_hash_field = StringHasher::MakeArrayIndexHash_HashSeed(
                value as u32,
                String_::length(raw.op_arrow()),
                HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)),
            );
            Name::set_raw_hash_field(raw.op_arrow() as *mut Name, raw_hash_field);
        }
        result
    }

    pub unsafe fn NewDebugInfo(this: *mut Self, shared: DirectHandle_SharedFunctionInfo) -> Handle_DebugInfo {
        let debug_info = TrustedCast_DebugInfo_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size_of::<DebugInfo>() as i32,
                allocation_type::kTrusted,
                FactoryBase_Factory::debug_info_map(this as *mut FactoryBase_Factory).op_deref(),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw_shared: Tagged_SharedFunctionInfo = shared.op_deref();
        DebugInfo::set_flags(debug_info.op_arrow(), DebugInfo_Flags::new(DebugInfo::kNone), kRelaxedStore);
        DebugInfo::set_shared(debug_info.op_arrow(), raw_shared, UPDATE_WRITE_BARRIER);
        DebugInfo::set_debugger_hints(debug_info.op_arrow(), DebugInfo_DebuggerHints::new(0));
        DebugInfo::set_break_points(
            debug_info.op_arrow(),
            FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref(),
            SKIP_WRITE_BARRIER,
        );
        DebugInfo::set_coverage_info(
            debug_info.op_arrow(),
            Tagged_Union_CoverageInfo_Undefined::new_Undefined(
                FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory).op_deref(),
            ),
            SKIP_WRITE_BARRIER,
        );
        DebugInfo::clear_original_bytecode_array(debug_info.op_arrow());
        DebugInfo::clear_debug_bytecode_array(debug_info.op_arrow());
        ExposedTrustedObject::InitAndPublish(debug_info.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        handle_DebugInfo(debug_info, Self::isolate(this))
    }

    pub unsafe fn NewBreakPointInfo(this: *mut Self, mut source_position: i32) -> DirectHandle_BreakPointInfo {
        FactoryBase_Factory::New_BreakPointInfo_1_i32_ref(this as *mut FactoryBase_Factory, &raw mut source_position)
    }

    pub unsafe fn NewBreakPoint(
        this: *mut Self,
        mut id: i32,
        mut condition: DirectHandle_String_,
    ) -> Handle_BreakPoint {
        indirect_handle_BreakPoint(
            FactoryBase_Factory::New_BreakPoint_1_6a87(
                this as *mut FactoryBase_Factory,
                &raw mut id,
                &raw mut condition,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewCallSiteInfo(
        this: *mut Self,
        mut receiver_or_instance: DirectHandle_JSAny,
        mut function: DirectHandle_Union_Smi_JSFunction,
        mut code_object: DirectHandle_1ba2,
        mut code_offset_or_source_position: i32,
        mut flags: i32,
    ) -> Handle_CallSiteInfo {
        indirect_handle_CallSiteInfo(
            FactoryBase_Factory::New_CallSiteInfo_0_4b36(
                this as *mut FactoryBase_Factory,
                &raw mut receiver_or_instance,
                &raw mut function,
                &raw mut code_object,
                &raw mut code_offset_or_source_position,
                &raw mut flags,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewStackFrameInfo(
        this: *mut Self,
        mut shared_or_script: DirectHandle_Union_SharedFunctionInfo_Script,
        mut bytecode_offset_or_source_position: i32,
        mut function_name: DirectHandle_String_,
        mut is_constructor: bool,
    ) -> DirectHandle_StackFrameInfo {
        FactoryBase_Factory::New_StackFrameInfo_0_a87e(
            this as *mut FactoryBase_Factory,
            &raw mut shared_or_script,
            &raw mut bytecode_offset_or_source_position,
            &raw mut function_name,
            &raw mut is_constructor,
        )
    }

    pub unsafe fn NewStackTraceInfo(this: *mut Self, mut frames: DirectHandle_FixedArray) -> Handle_StackTraceInfo {
        indirect_handle_StackTraceInfo_Isolate_ptr(
            FactoryBase_Factory::New_StackTraceInfo_0_47d2(
                this as *mut FactoryBase_Factory,
                &mut Heap::NextStackTraceId(Isolate::heap(Self::isolate(this))),
                &raw mut frames,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewDebugScriptScopeInfo(
        this: *mut Self,
        mut numeric_data: DirectHandle_ByteArray,
        mut string_table: DirectHandle_FixedArray,
    ) -> Handle_DebugScriptScopeInfo {
        indirect_handle_DebugScriptScopeInfo(
            FactoryBase_Factory::New_8dba(
                this as *mut FactoryBase_Factory,
                &raw mut numeric_data,
                &raw mut string_table,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewArgumentsObject(this: *mut Self, callee: DirectHandle_JSFunction, length: i32) -> Handle_JSObject {
        let strict_mode_callee: bool = is_strict(SharedFunctionInfo::language_mode(
            JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )) || !SharedFunctionInfo::has_simple_parameters(
            JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        if strict_mode_callee {
            Self::NewStrictArgumentsObject(this, callee, length)
        } else {
            Self::NewSloppyArgumentsObject(this, callee, length)
        }
    }

    pub unsafe fn NewStrictArgumentsObject(
        this: *mut Self,
        callee: DirectHandle_JSFunction,
        length: i32,
    ) -> Handle_JSObject {
        let map = DirectHandle_Map::new_Map(Isolate::strict_arguments_map(Self::isolate(this)));
        let result = Self::NewJSObjectFromMap(
            this,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(length), Self::isolate(this));
        Object::SetProperty_Isolate_ptr(
            Self::isolate(this),
            DirectHandle_JSAny::new_JSObject(result),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                this as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Assert();
        result
    }

    pub unsafe fn NewSloppyArgumentsObject(
        this: *mut Self,
        callee: DirectHandle_JSFunction,
        length: i32,
    ) -> Handle_JSObject {
        let map = DirectHandle_Map::new_Map(Isolate::sloppy_arguments_map(Self::isolate(this)));
        let result = Self::NewJSObjectFromMap(
            this,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(length), Self::isolate(this));
        Object::SetProperty_Isolate_ptr(
            Self::isolate(this),
            DirectHandle_JSAny::new_JSObject(result),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                this as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Assert();
        Object::SetProperty_Isolate_ptr(
            Self::isolate(this),
            DirectHandle_JSAny::new_JSObject(result),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::callee_string(
                this as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(callee),
            store_origin::kMaybeKeyed,
            Just_ShouldThrow_148(kThrowOnError),
        )
        .Assert();
        result
    }

    pub unsafe fn ObjectLiteralMapFromCache(
        this: *mut Self,
        context: DirectHandle_NativeContext,
        number_of_properties: i32,
    ) -> Handle_Map {
        // Use initial slow object proto map for too many properties.
        if number_of_properties >= JSObject::kMapCacheSize {
            return handle_Map(
                Context::slow_object_with_object_prototype_map(
                    context.op_arrow().op_arrow().op_arrow() as *const Context
                ),
                Self::isolate(this),
            );
        }
        let _cmp = CmpLEImpl_i32_i32(0, number_of_properties);
        rt::check!(_cmp, V8_Fatal, c"0 <= number_of_properties");
        let cache = DirectHandle_WeakFixedArray::new_Tagged_WeakFixedArray(
            Cast_WeakFixedArray_Object_Tagged(
                Context::map_cache(context.op_arrow().op_arrow().op_arrow() as *const Context),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        // Check to see whether there is a matching element in the cache.
        let result = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            cache.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            number_of_properties as u32,
        );
        let mut heap_object = Tagged_HeapObject::new();
        if result.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            let map = Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
            return handle_Map(map, Self::isolate(this));
        }
        // Create a new map and add it to the cache.
        let map = Map::Create(Self::isolate(this), number_of_properties);
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            cache.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            number_of_properties as u32,
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(map.op_deref())),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
        map
    }

    pub unsafe fn NewMegaDomHandler(
        this: *mut Self,
        accessor: MaybeObjectDirectHandle,
        context: MaybeObjectDirectHandle,
    ) -> DirectHandle_MegaDomHandler {
        let map =
            DirectHandle_Map::new_Map(FactoryBase_Factory::mega_dom_handler_map(this as *mut FactoryBase_Factory));
        let handler = Cast_MegaDomHandler_HeapObject_Tagged(
            Self::New(this, map, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        MegaDomHandler::set_accessor(handler.op_arrow(), accessor.op_deref(), kReleaseStore, UPDATE_WRITE_BARRIER);
        MegaDomHandler::set_context(handler.op_arrow(), context.op_deref(), UPDATE_WRITE_BARRIER);
        direct_handle_MegaDomHandler(handler, Self::isolate(this))
    }

    pub unsafe fn NewLoadHandler(this: *mut Self, data_count: i32, allocation: AllocationType) -> Handle_LoadHandler {
        let mut map = DirectHandle_Map::new();
        match data_count {
            1 => {
                map =
                    DirectHandle_Map::new_Map(FactoryBase_Factory::load_handler1_map(this as *mut FactoryBase_Factory));
            }
            2 => {
                map =
                    DirectHandle_Map::new_Map(FactoryBase_Factory::load_handler2_map(this as *mut FactoryBase_Factory));
            }
            3 => {
                map =
                    DirectHandle_Map::new_Map(FactoryBase_Factory::load_handler3_map(this as *mut FactoryBase_Factory));
            }
            4 => {
                map =
                    DirectHandle_Map::new_Map(FactoryBase_Factory::load_handler4_map(this as *mut FactoryBase_Factory));
            }
            5 => {
                map =
                    DirectHandle_Map::new_Map(FactoryBase_Factory::load_handler5_map(this as *mut FactoryBase_Factory));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        handle_LoadHandler(
            Cast_LoadHandler_HeapObject_Tagged(Self::New(this, map, allocation), SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewStoreHandler(this: *mut Self, data_count: i32) -> Handle_StoreHandler {
        let mut map = DirectHandle_Map::new();
        match data_count {
            0 => {
                map = DirectHandle_Map::new_Map(FactoryBase_Factory::store_handler0_map(
                    this as *mut FactoryBase_Factory,
                ));
            }
            1 => {
                map = DirectHandle_Map::new_Map(FactoryBase_Factory::store_handler1_map(
                    this as *mut FactoryBase_Factory,
                ));
            }
            2 => {
                map = DirectHandle_Map::new_Map(FactoryBase_Factory::store_handler2_map(
                    this as *mut FactoryBase_Factory,
                ));
            }
            3 => {
                map = DirectHandle_Map::new_Map(FactoryBase_Factory::store_handler3_map(
                    this as *mut FactoryBase_Factory,
                ));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        handle_StoreHandler(
            Cast_StoreHandler_HeapObject_Tagged(
                Self::New(this, map, allocation_type::kOld),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn SetRegExpAtomData(
        this: *mut Self,
        regexp: DirectHandle_JSRegExp,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        pattern: DirectHandle_String_,
    ) {
        let regexp_data = Self::NewAtomRegExpData(this, original_source, escaped_source, flags, pattern);
        JSRegExp::set_data(regexp.op_arrow().op_arrow().op_arrow(), regexp_data.op_deref(), UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn SetRegExpIrregexpData(
        this: *mut Self,
        regexp: DirectHandle_JSRegExp,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle_TrustedFixedArray,
    ) {
        let regexp_data = Self::NewIrRegExpData(
            this,
            original_source,
            escaped_source,
            flags,
            capture_count,
            backtrack_limit,
            bit_field,
            capture_name_map,
        );
        JSRegExp::set_data(regexp.op_arrow().op_arrow().op_arrow(), regexp_data.op_deref(), UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn SetRegExpExperimentalData(
        this: *mut Self,
        regexp: DirectHandle_JSRegExp,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        capture_count: i32,
        capture_name_map: DirectHandle_TrustedFixedArray,
    ) {
        let regexp_data = Self::NewExperimentalRegExpData(
            this,
            original_source,
            escaped_source,
            flags,
            capture_count,
            capture_name_map,
        );
        JSRegExp::set_data(regexp.op_arrow().op_arrow().op_arrow(), regexp_data.op_deref(), UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn NewAtomRegExpData(
        this: *mut Self,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        pattern: DirectHandle_String_,
    ) -> DirectHandle_RegExpData {
        let wrapper = FactoryBase_Factory::NewRegExpDataWrapper(this as *mut FactoryBase_Factory);
        let size = size_of::<AtomRegExpData>() as i32;
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation_type::kTrusted,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).atom_regexp_data_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let instance = TrustedCast_AtomRegExpData_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        RegExpData::set_type_tag(instance.op_arrow() as *mut RegExpData, reg_exp_data_type::ATOM);
        RegExpData::set_original_source(
            instance.op_arrow() as *mut RegExpData,
            original_source.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.op_arrow() as *mut RegExpData,
            escaped_source.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.op_arrow() as *mut RegExpData, flags);
        AtomRegExpData::set_pattern(instance.op_arrow(), pattern.op_deref(), UPDATE_WRITE_BARRIER);
        RegExpData::clear_quick_check(instance.op_arrow() as *mut RegExpData);
        let raw_wrapper: Tagged_RegExpDataWrapper = wrapper.op_deref();
        RegExpData::set_wrapper(instance.op_arrow() as *mut RegExpData, raw_wrapper, UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.op_arrow(),
            Tagged_RegExpData::new_AtomRegExpData(instance),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle_RegExpData::new_AtomRegExpData(direct_handle_AtomRegExpData(instance, Self::isolate(this)))
    }

    pub unsafe fn NewIrRegExpData(
        this: *mut Self,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle_TrustedFixedArray,
    ) -> DirectHandle_RegExpData {
        let wrapper = FactoryBase_Factory::NewRegExpDataWrapper(this as *mut FactoryBase_Factory);
        let size = size_of::<IrRegExpData>() as i32;
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation_type::kTrusted,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).ir_regexp_data_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let instance = TrustedCast_IrRegExpData_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        RegExpData::set_type_tag(instance.op_arrow() as *mut RegExpData, reg_exp_data_type::IRREGEXP);
        RegExpData::set_original_source(
            instance.op_arrow() as *mut RegExpData,
            original_source.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.op_arrow() as *mut RegExpData,
            escaped_source.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.op_arrow() as *mut RegExpData, flags);
        IrRegExpData::clear_latin1_code(instance.op_arrow());
        IrRegExpData::clear_uc16_code(instance.op_arrow());
        IrRegExpData::clear_latin1_bytecode(instance.op_arrow());
        IrRegExpData::clear_uc16_bytecode(instance.op_arrow());
        IrRegExpData::set_capture_name_map(instance.op_arrow(), capture_name_map);
        IrRegExpData::set_max_register_count(instance.op_arrow(), JSRegExp::kUninitializedValue);
        IrRegExpData::set_capture_count(instance.op_arrow(), capture_count);
        let ticks_until_tier_up: i32 = if (*v8_flags.p()).regexp_tier_up.to_bool() {
            (*v8_flags.p()).regexp_tier_up_ticks.to_i32()
        } else {
            JSRegExp::kUninitializedValue
        };
        IrRegExpData::set_ticks_until_tier_up(instance.op_arrow(), ticks_until_tier_up);
        IrRegExpData::set_backtrack_limit(instance.op_arrow(), backtrack_limit as i32);
        IrRegExpData::set_bit_field(instance.op_arrow(), IrRegExpData_Bits::new_u32(bit_field));
        RegExpData::clear_quick_check(instance.op_arrow() as *mut RegExpData);
        let raw_wrapper: Tagged_RegExpDataWrapper = wrapper.op_deref();
        RegExpData::set_wrapper(instance.op_arrow() as *mut RegExpData, raw_wrapper, UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.op_arrow(),
            Tagged_RegExpData::new_IrRegExpData(instance),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle_RegExpData::new_IrRegExpData(direct_handle_IrRegExpData(instance, Self::isolate(this)))
    }

    pub unsafe fn NewExperimentalRegExpData(
        this: *mut Self,
        original_source: DirectHandle_String_,
        escaped_source: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        capture_count: i32,
        capture_name_map: DirectHandle_TrustedFixedArray,
    ) -> DirectHandle_RegExpData {
        let wrapper = FactoryBase_Factory::NewRegExpDataWrapper(this as *mut FactoryBase_Factory);
        let size = size_of::<IrRegExpData>() as i32;
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size,
            allocation_type::kTrusted,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).ir_regexp_data_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let instance = TrustedCast_IrRegExpData_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        // TODO(mbid,v8:10765): At the moment the ExperimentalRegExpData is just an
        // alias of IrRegExpData, with most fields set to some default/uninitialized
        // value. This is because EXPERIMENTAL and IRREGEXP regexps take the same code
        // path in `RegExpExecInternal`, which reads off various fields from this
        // struct. `RegExpExecInternal` should probably distinguish between
        // EXPERIMENTAL and IRREGEXP, and then we can get rid of all the IRREGEXP only
        // fields.
        RegExpData::set_type_tag(instance.op_arrow() as *mut RegExpData, reg_exp_data_type::EXPERIMENTAL);
        RegExpData::set_original_source(
            instance.op_arrow() as *mut RegExpData,
            original_source.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.op_arrow() as *mut RegExpData,
            escaped_source.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.op_arrow() as *mut RegExpData, flags);
        IrRegExpData::clear_latin1_code(instance.op_arrow());
        IrRegExpData::clear_uc16_code(instance.op_arrow());
        IrRegExpData::clear_latin1_bytecode(instance.op_arrow());
        IrRegExpData::clear_uc16_bytecode(instance.op_arrow());
        IrRegExpData::set_capture_name_map(instance.op_arrow(), capture_name_map);
        IrRegExpData::set_max_register_count(instance.op_arrow(), JSRegExp::kUninitializedValue);
        IrRegExpData::set_capture_count(instance.op_arrow(), capture_count);
        IrRegExpData::set_ticks_until_tier_up(instance.op_arrow(), JSRegExp::kUninitializedValue);
        IrRegExpData::set_backtrack_limit(instance.op_arrow(), JSRegExp::kUninitializedValue);
        IrRegExpData::set_bit_field(instance.op_arrow(), IrRegExpData_Bits::new_u32(0));
        RegExpData::clear_quick_check(instance.op_arrow() as *mut RegExpData);
        let raw_wrapper: Tagged_RegExpDataWrapper = wrapper.op_deref();
        RegExpData::set_wrapper(instance.op_arrow() as *mut RegExpData, raw_wrapper, UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.op_arrow(),
            Tagged_RegExpData::new_IrRegExpData(instance),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle_RegExpData::new_IrRegExpData(direct_handle_IrRegExpData(instance, Self::isolate(this)))
    }

    pub unsafe fn GlobalConstantFor(this: *mut Self, name: DirectHandle_Name) -> DirectHandle_Object {
        if Name::Equals_Isolate_ptr(
            Self::isolate(this),
            name,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::undefined_string(
                this as *mut FactoryBase_Factory,
            )),
        ) {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                this as *mut FactoryBase_Factory,
            ));
        }
        if Name::Equals_Isolate_ptr(
            Self::isolate(this),
            name,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::NaN_string(
                this as *mut FactoryBase_Factory,
            )),
        ) {
            return DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::nan_value(
                this as *mut FactoryBase_Factory,
            ));
        }
        if Name::Equals_Isolate_ptr(
            Self::isolate(this),
            name,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::Infinity_string(
                this as *mut FactoryBase_Factory,
            )),
        ) {
            return DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::infinity_value(
                this as *mut FactoryBase_Factory,
            ));
        }
        DirectHandle_Object::new_Object(Handle_Object::null())
    }

    pub unsafe fn ToPrimitiveHintString(this: *mut Self, hint: ToPrimitiveHint) -> DirectHandle_String_ {
        match hint {
            to_primitive_hint::kDefault => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::default_string(
                    this as *mut FactoryBase_Factory,
                ));
            }
            to_primitive_hint::kNumber => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::number_string(
                    this as *mut FactoryBase_Factory,
                ));
            }
            to_primitive_hint::kString => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::string_string(
                    this as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CreateFunctionMap(
        this: *mut Self,
        function_mode: FunctionMode,
        maybe_empty_function: MaybeDirectHandle_JSFunction,
    ) -> DirectHandle_Map {
        let has_prototype = IsFunctionModeWithPrototype(function_mode);
        let mut instance_type: InstanceType = 0;
        let mut header_size: i32 = 0;
        if has_prototype {
            instance_type = JS_FUNCTION_TYPE;
            header_size = JSFunctionWithPrototype::kHeaderSize;
        } else {
            instance_type = JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE;
            header_size = JSFunctionWithoutPrototype::kHeaderSize;
        }
        let descriptors_count: i32 = if has_prototype { 3 } else { 2 };
        let mut inobject_properties_count: i32 = 0;
        if IsFunctionModeWithName(function_mode) {
            inobject_properties_count = inobject_properties_count.wrapping_add(1);
        }
        let map = DirectHandle_Map::new_Map(Self::NewContextfulMapForCurrentContext(
            this,
            instance_type,
            header_size.wrapping_add(inobject_properties_count.wrapping_mul(kTaggedSize)),
            TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties_count,
            allocation_type::kMap,
        ));
        let raw_map: Tagged_Map = map.op_deref();
        Map::set_is_constructor(raw_map.op_arrow(), has_prototype);
        Map::set_is_callable(raw_map.op_arrow(), true);
        let mut empty_function = DirectHandle_JSFunction::new();
        if maybe_empty_function.ToHandle_JSFunction(&raw mut empty_function) {
            // Temporarily set constructor to empty function to calm down map verifier.
            Map::SetConstructor(
                map.op_arrow().op_arrow().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(empty_function.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
            Map::SetPrototype(
                Self::isolate(this),
                map,
                DirectHandle_JSPrototype::new_JSFunction_DirectHandle_JSFunction(empty_function),
                true,
            );
        }
        //
        // Setup descriptors array.
        //
        Map::EnsureDescriptorSlack(Self::isolate(this), map, descriptors_count);
        let ro_attribs = (DONT_ENUM as i32 | DONT_DELETE as i32 | READ_ONLY as i32) as PropertyAttributes;
        let rw_attribs = (DONT_ENUM as i32 | DONT_DELETE as i32) as PropertyAttributes;
        let roc_attribs = (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes;
        let mut field_index: i32 = 0;
        let mut d = Descriptor::AccessorConstant(
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                this as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_AccessorInfo(Self::function_length_accessor(this)),
            roc_attribs,
        );
        Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), Self::isolate(this), &raw mut d);
        if IsFunctionModeWithName(function_mode) {
            // Add name field.
            let name = DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(Isolate::factory(
                Self::isolate(this),
            )
                as *mut FactoryBase_Factory));
            let mut d = Descriptor::DataField(
                Self::isolate(this),
                name,
                Map::GetInObjectPropertyOffset(map.op_arrow().op_arrow().op_arrow(), field_index),
                roc_attribs,
                Representation::Tagged(),
                true,
            );
            field_index = field_index.wrapping_add(1);
            Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), Self::isolate(this), &raw mut d);
        } else {
            // Add name accessor.
            let mut d = Descriptor::AccessorConstant(
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                    this as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_AccessorInfo(Self::function_name_accessor(this)),
                roc_attribs,
            );
            Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), Self::isolate(this), &raw mut d);
        }
        if IsFunctionModeWithPrototype(function_mode) {
            // Add prototype accessor.
            let attribs: PropertyAttributes =
                if IsFunctionModeWithWritablePrototype(function_mode) { rw_attribs } else { ro_attribs };
            let mut d = Descriptor::AccessorConstant(
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::prototype_string(
                    this as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_AccessorInfo(Self::function_prototype_accessor(this)),
                attribs,
            );
            Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), Self::isolate(this), &raw mut d);
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), map.op_deref());
        }
        map
    }

    pub unsafe fn CreateClassFunctionMap(this: *mut Self, empty_function: DirectHandle_JSFunction) -> DirectHandle_Map {
        let map = DirectHandle_Map::new_Map(Self::NewContextfulMapForCurrentContext(
            this,
            JS_CLASS_CONSTRUCTOR_TYPE,
            JSFunctionWithPrototype::kMinSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        let raw_map: Tagged_Map = map.op_deref();
        Map::set_is_constructor(raw_map.op_arrow(), true);
        Map::set_is_prototype_map(raw_map.op_arrow(), true);
        Map::set_is_callable(raw_map.op_arrow(), true);
        // Temporarily set constructor to empty function to calm down map verifier.
        Map::SetConstructor(
            raw_map.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(empty_function.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_JSFunction_DirectHandle_JSFunction(empty_function),
            true,
        );
        //
        // Setup descriptors array.
        //
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 2);
        let ro_attribs = (DONT_ENUM as i32 | DONT_DELETE as i32 | READ_ONLY as i32) as PropertyAttributes;
        let roc_attribs = (DONT_ENUM as i32 | READ_ONLY as i32) as PropertyAttributes;
        let mut d = Descriptor::AccessorConstant(
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                this as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_AccessorInfo(Self::function_length_accessor(this)),
            roc_attribs,
        );
        Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), Self::isolate(this), &raw mut d);
        // Add prototype accessor.
        let mut d = Descriptor::AccessorConstant(
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::prototype_string(
                this as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_AccessorInfo(Self::function_prototype_accessor(this)),
            ro_attribs,
        );
        Map::AppendDescriptor(map.op_arrow().op_arrow().op_arrow(), Self::isolate(this), &raw mut d);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), map.op_deref());
        }
        map
    }

    pub unsafe fn NewJSPromiseWithoutHook(this: *mut Self) -> Handle_JSPromise {
        let promise = Cast_JSPromise_JSObject_Handle(
            Self::NewJSObject(
                this,
                DirectHandle_JSFunction::new_JSFunction(Isolate::promise_function(Self::isolate(this))),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw: Tagged_JSPromise = promise.op_deref();
        JSPromise::set_reactions_or_result(raw.op_arrow(), Tagged_5473::new_Smi(Smi::zero()), SKIP_WRITE_BARRIER);
        JSPromise::set_flags(raw.op_arrow(), JSPromise_Flags::new());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        InitEmbedderFields(
            Tagged_JSObject::new_JSPromise(promise.op_deref()),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
        promise
    }

    pub unsafe fn NewJSPromise(this: *mut Self, parent: DirectHandle_Object) -> Handle_JSPromise {
        let promise = Self::NewJSPromiseWithoutHook(this);
        let hook_parent: DirectHandle_Object = if parent.is_null() {
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(this as *mut FactoryBase_Factory))
        } else {
            parent
        };
        Isolate::RunAllPromiseHooks(
            Self::isolate(this),
            promise_hook_type::kInit,
            DirectHandle_JSPromise::new_JSPromise(promise),
            hook_parent,
        );
        promise
    }

    pub unsafe fn CreatePromiseAllResolveElementContext(
        this: *mut Self,
        capability: DirectHandle_PromiseCapability,
    ) -> DirectHandle_Context {
        let context = Self::NewBuiltinContext(
            Isolate::factory(Self::isolate(this)),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(Self::isolate(this))),
            PromiseBuiltins::kPromiseAllResolveElementLength as i32,
        );
        Context::SetNoCell(
            context.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kPromiseAllResolveElementRemainingSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
            UPDATE_WRITE_BARRIER,
        );
        Context::SetNoCell(
            context.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kPromiseAllResolveElementCapabilitySlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(capability.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::SetNoCell(
            context.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kPromiseAllResolveElementValuesSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::empty_fixed_array(this as *mut FactoryBase_Factory).op_deref().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn CreatePromiseResolvingFunctionsContext(
        this: *mut Self,
        promise: DirectHandle_JSPromise,
    ) -> DirectHandle_Context {
        let context = Self::NewBuiltinContext(
            Isolate::factory(Self::isolate(this)),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(Self::isolate(this))),
            PromiseBuiltins::kPromiseContextLength as i32,
        );
        Context::SetNoCell(
            context.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kPromiseIfNotResolvedSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(promise.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::SetNoCell(
            context.op_arrow().op_arrow().op_arrow(),
            PromiseBuiltins::kDebugEventSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::false_value(this as *mut FactoryBase_Factory).op_deref().base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn CreatePromiseAllResolveElementFunction(
        this: *mut Self,
        context: DirectHandle_Context,
        index: i32,
    ) -> DirectHandle_JSFunction {
        let sfi = direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
            Heap::promise_all_resolve_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        );
        let function: DirectHandle_JSFunction = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, Self::isolate(this), sfi, context);
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(t_1))
        };
        JSReceiver::set_raw_properties_or_hash(
            &raw mut (*function.op_arrow().op_arrow().op_arrow()).base.base.base,
            Tagged_1f9b::new_Smi(Smi::FromInt(index)),
            UPDATE_WRITE_BARRIER,
        );
        function
    }

    pub unsafe fn CreatePromiseCapabilityObject(
        this: *mut Self,
        mut promise: DirectHandle_JSPromise,
        mut resolve: DirectHandle_JSFunction,
        mut reject: DirectHandle_JSFunction,
    ) -> DirectHandle_PromiseCapability {
        FactoryBase_Factory::New_4c59(
            this as *mut FactoryBase_Factory,
            &raw mut promise,
            &raw mut resolve,
            &raw mut reject,
        )
    }

    pub unsafe fn CanAllocateInReadOnlySpace(this: *mut Self) -> bool {
        HeapAllocator::CanAllocateInReadOnlySpace(Self::allocator(this))
    }

    pub unsafe fn EmptyStringRootIsInitialized(this: *mut Self) -> bool {
        *RootsTable::op_index(Isolate::roots_table(Self::isolate(this)), root_index::kempty_string) != kNullAddress
    }

    pub unsafe fn AllocationTypeForInPlaceInternalizableString(this: *mut Self) -> AllocationType {
        Heap::allocation_type_for_in_place_internalizable_strings(Isolate::heap(Self::isolate(this)))
    }

    pub unsafe fn NewFunctionForTesting(this: *mut Self, name: DirectHandle_String_) -> Handle_JSFunction {
        let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Self::NewSharedFunctionInfoForBuiltin(
            this,
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(name),
            builtin::Illegal,
            0,
            kDontAdapt,
            function_kind::kNormalFunction,
        ));
        SharedFunctionInfo::set_language_mode(info.op_arrow().op_arrow().op_arrow(), language_mode::kSloppy);
        {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                Self::isolate(this),
                info,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(Self::isolate(this))),
            );
            Factory_JSFunctionBuilder::Build(t_1)
        }
    }
}

#[inline]
pub unsafe fn InitializeTemplate(that: Tagged_TemplateInfo, is_cacheable: bool) {
    TemplateInfo::set_template_info_flags(that.op_arrow(), TemplateInfo_Flags::new(0));
    TemplateInfo::set_serial_number(that.op_arrow(), TemplateInfo::kUninitializedSerialNumber as u32);
    TemplateInfo::set_is_cacheable(that.op_arrow(), is_cacheable);
}

#[inline]
pub unsafe fn InitializeTemplateWithProperties(
    that: Tagged_TemplateInfoWithProperties,
    roots: ReadOnlyRoots,
    is_cacheable: bool,
) {
    InitializeTemplate(Tagged_TemplateInfo::new_TemplateInfoWithProperties(that), is_cacheable);
    TemplateInfoWithProperties::set_number_of_properties(that.op_arrow(), 0);
    TemplateInfoWithProperties::set_property_list(
        that.op_arrow(),
        Tagged_Union_ArrayList_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
        SKIP_WRITE_BARRIER,
    );
    TemplateInfoWithProperties::set_property_accessors(
        that.op_arrow(),
        Tagged_Union_ArrayList_Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
        SKIP_WRITE_BARRIER,
    );
}

impl Factory {
    pub unsafe fn NewFunctionTemplateInfo(
        this: *mut Self,
        length: i32,
        do_not_cache: bool,
    ) -> DirectHandle_FunctionTemplateInfo {
        let obj = Cast_26ba(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size_of::<FunctionTemplateInfo>() as i32,
                allocation_type::kOld,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).function_template_info_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        InitializeTemplateWithProperties(
            Tagged_TemplateInfoWithProperties::new_FunctionTemplateInfo(raw),
            roots,
            !do_not_cache,
        );
        FunctionTemplateInfo::set_class_name(
            raw.op_arrow(),
            Tagged_Union_String__Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_interface_name(
            raw.op_arrow(),
            Tagged_Union_String__Undefined::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_signature(
            raw.op_arrow(),
            Tagged_24bc::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_rare_data(
            raw.op_arrow(),
            Tagged_17a2::new_ReadOnly_Undefined(roots.undefined_value()),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_shared_function_info(
            raw.op_arrow(),
            Tagged_99d4::new_ReadOnly_Undefined(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_cached_property_name(
            raw.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_flag(raw.op_arrow(), FunctionTemplateInfo_Flags::new(0), kRelaxedStore);
        FunctionTemplateInfo::set_undetectable(raw.op_arrow(), false);
        FunctionTemplateInfo::set_needs_access_check(raw.op_arrow(), false);
        FunctionTemplateInfo::set_accept_any_receiver(raw.op_arrow(), true);
        FunctionTemplateInfo::set_exception_context(raw.op_arrow(), exception_context::kUnknown);
        FunctionTemplateInfo::set_length(raw.op_arrow(), length as i16);
        FunctionTemplateInfo::SetInstanceType(raw.op_arrow(), 0);
        FunctionTemplateInfo::init_callback(
            raw.op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            kNullAddress,
        );
        FunctionTemplateInfo::set_callback_data(
            raw.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
        direct_handle_FunctionTemplateInfo(obj, Self::isolate(this))
    }

    pub unsafe fn NewObjectTemplateInfo(
        this: *mut Self,
        constructor: DirectHandle_FunctionTemplateInfo,
        do_not_cache: bool,
    ) -> DirectHandle_ObjectTemplateInfo {
        let obj = Cast_ee0f(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size_of::<ObjectTemplateInfo>() as i32,
                allocation_type::kOld,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).object_template_info_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        InitializeTemplateWithProperties(
            Tagged_TemplateInfoWithProperties::new_ObjectTemplateInfo(raw),
            roots,
            !do_not_cache,
        );
        if constructor.is_null() {
            ObjectTemplateInfo::set_constructor(
                raw.op_arrow(),
                Tagged_24bc::new_ReadOnly_Undefined(roots.undefined_value()),
                SKIP_WRITE_BARRIER,
            );
        } else {
            ObjectTemplateInfo::set_constructor(
                raw.op_arrow(),
                Tagged_24bc::new_FunctionTemplateInfo(constructor.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        ObjectTemplateInfo::set_data(raw.op_arrow(), ObjectTemplateInfo_Flags::new(0));
        direct_handle_ObjectTemplateInfo(obj, Self::isolate(this))
    }

    pub unsafe fn NewDictionaryTemplateInfo(
        this: *mut Self,
        property_names: DirectHandle_FixedArray,
    ) -> DirectHandle_DictionaryTemplateInfo {
        let map = DirectHandle_Map::new_Map(FactoryBase_Factory::dictionary_template_info_map(
            this as *mut FactoryBase_Factory,
        ));
        let obj = Cast_3233(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                size_of::<DictionaryTemplateInfo>() as i32,
                allocation_type::kOld,
                map.op_deref(),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        InitializeTemplate(Tagged_TemplateInfo::new_DictionaryTemplateInfo(obj), true);
        DictionaryTemplateInfo::set_property_names(obj.op_arrow(), property_names.op_deref(), UPDATE_WRITE_BARRIER);
        direct_handle_DictionaryTemplateInfo(obj, Self::isolate(this))
    }

    pub unsafe fn NewTrustedForeign(this: *mut Self, addr: usize) -> Handle_TrustedForeign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::trusted_foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = TrustedCast_TrustedForeign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        TrustedForeign::set_foreign_address(foreign.op_arrow(), addr);
        handle_TrustedForeign(foreign, Self::isolate(this))
    }
}

impl Factory_JSFunctionBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: DirectHandle_SharedFunctionInfo,
        context: DirectHandle_Context,
    ) {
        (*this).isolate_ = isolate;
        (*this).sfi_ = sfi;
        (*this).context_ = context;
        (*this).maybe_map_ = MaybeDirectHandle_Map::new();
        (*this).maybe_feedback_cell_ = MaybeDirectHandle_FeedbackCell::new();
        (*this).maybe_code_ = MaybeDirectHandle_Code::new();
        (*this).allocation_type_ = allocation_type::kOld;
    }

    pub unsafe fn Build(this: *mut Self) -> Handle_JSFunction {
        let mut code = DirectHandle_Code::new();
        if !(*this).maybe_code_.ToHandle_Code(&raw mut code) {
            code = direct_handle_Code(
                SharedFunctionInfo::GetCode((*this).sfi_.op_arrow().op_arrow().op_arrow(), (*this).isolate_),
                (*this).isolate_,
            );
        }
        // Retain the code across the call to BuildRaw, because it allocates and can
        // trigger code to be flushed. Otherwise the SFI's compiled state and the
        // function's compiled state can diverge, and the call to PostInstantiation
        // below can fail to initialize the feedback vector.
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            (*this).sfi_.op_arrow().op_arrow().op_arrow(),
            (*this).isolate_,
        );
        let result = Self::BuildRaw(this, code);
        if Code::kind(code.op_arrow().op_arrow().op_arrow()) == code_kind::BASELINE {
            JSFunction::EnsureFeedbackVector(
                (*this).isolate_,
                DirectHandle_JSFunction::new_JSFunction(result),
                &raw mut is_compiled_scope,
            );
        }
        Compiler::PostInstantiation(
            (*this).isolate_,
            DirectHandle_JSFunction::new_JSFunction(result),
            &raw mut is_compiled_scope,
        );
        result
    }

    pub unsafe fn BuildRaw(this: *mut Self, code: DirectHandle_Code) -> Handle_JSFunction {
        let isolate = (*this).isolate_;
        let factory = Isolate::factory((*this).isolate_);
        let mut map = DirectHandle_Map::new();
        if !(*this).maybe_map_.ToHandle_Map(&raw mut map) {
            // No specific map requested, use the default.
            map = direct_handle_Map(
                Cast_Map_Object_Tagged(
                    Context::GetNoCell(
                        Context::native_context((*this).context_.op_arrow().op_arrow().op_arrow()).op_arrow()
                            as *mut Context,
                        SharedFunctionInfo::function_map_index((*this).sfi_.op_arrow().op_arrow().op_arrow()),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
        }
        let mut function_handle = Handle_JSFunction::new();
        let mut many_closures_cell: bool = false;
        // Allocation.
        let function = Cast_JSFunction_HeapObject_Tagged(
            Factory::New(factory, map, (*this).allocation_type_),
            SourceLocation::CurrentIfDebug(),
        );
        // Transition the feedback cell after allocating the JSFunction. This is so
        // that the leap-tiering-relevant one-to-many feedback cell mutation below
        // happens atomically with the closure count increase here, without the
        // object verifier potentially observing a many-closures cell with context
        // specialised code.
        let mut feedback_cell = DirectHandle_FeedbackCell::new();
        let mut cell_transition: FeedbackCell_ClosureCountTransition = 0;
        if (*this).maybe_feedback_cell_.ToHandle_FeedbackCell(&raw mut feedback_cell) {
            // Track the newly-created closure.
            cell_transition =
                FeedbackCell::IncrementClosureCount(feedback_cell.op_arrow().op_arrow().op_arrow(), (*this).isolate_);
        } else {
            // Fall back to the many_closures_cell.
            feedback_cell = DirectHandle_FeedbackCell::new_FeedbackCell(FactoryBase_Factory::many_closures_cell(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
            cell_transition = FeedbackCell::kMany;
            many_closures_cell = true;
        }
        let mode: WriteBarrierMode =
            if (*this).allocation_type_ == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        // Header initialization.
        JSReceiver::initialize_properties(&raw mut (*function.op_arrow()).base.base.base, isolate);
        JSObject::initialize_elements(&raw mut (*function.op_arrow()).base.base);
        JSFunction::set_shared(function.op_arrow(), (*this).sfi_.op_deref(), mode);
        JSFunction::set_context_ReleaseStoreTag(function.op_arrow(), (*this).context_.op_deref(), kReleaseStore, mode);
        JSFunction::set_raw_feedback_cell(function.op_arrow(), feedback_cell.op_deref(), mode);
        if !many_closures_cell {
            let dispatch_handle = FeedbackCell::dispatch_handle(feedback_cell.op_arrow().op_arrow().op_arrow());
            let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table((*this).isolate_);
            let old_code = JSDispatchTable::GetCode(jdt, dispatch_handle);
            // TODO(olivf): We should go through the cases where this is still
            // needed and maybe find some alternative to initialize it correctly
            // from the beginning.
            if Code::is_builtin(old_code.op_arrow()) {
                JSDispatchTable::SetCodeKeepTieringRequest(
                    jdt,
                    dispatch_handle,
                    code.op_deref(),
                    function.base,
                    isolate,
                    mode,
                );
                JSFunction::set_dispatch_handle(function.op_arrow(), dispatch_handle, mode);
            } else {
                // On a transition of a feedback cell from one closure to many, make
                // sure that the code on the feedback cell isn't native context
                // specialized, and if it was, eagerly re-optimize.
                if cell_transition == FeedbackCell::kOneToMany && Code::is_context_specialized(old_code.op_arrow()) {
                    JSDispatchTable::SetCodeKeepTieringRequest(
                        jdt,
                        dispatch_handle,
                        code.op_deref(),
                        function.base,
                        isolate,
                        mode,
                    );
                    JSFunction::set_dispatch_handle(function.op_arrow(), dispatch_handle, mode);
                    if !Code::marked_for_deoptimization(old_code.op_arrow()) {
                        JSFunction::RequestOptimization(
                            function.op_arrow(),
                            isolate,
                            Code::kind(old_code.op_arrow()),
                            concurrency_mode::kConcurrent,
                        );
                    }
                } else {
                    JSFunction::set_dispatch_handle(function.op_arrow(), dispatch_handle, mode);
                }
            }
        }
        let mut header_size: i32 = 0;
        if JSFunction::has_prototype_slot(function.op_arrow()) {
            header_size = JSFunctionWithPrototype::kHeaderSize;
            JSFunction::set_prototype_or_initial_map(
                function.op_arrow(),
                Tagged_5e7b::new_ReadOnly_TheHole(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value()),
                kReleaseStore,
                SKIP_WRITE_BARRIER,
            );
        } else {
            header_size = JSFunctionWithoutPrototype::kHeaderSize;
        }
        // Potentially body initialization.
        Factory::InitializeJSObjectBody(
            factory,
            Tagged_JSObject::new_JSFunction(function),
            map.op_deref(),
            header_size,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        function_handle = handle_JSFunction(function, (*this).isolate_);
        // If the FeedbackCell doesn't have a dispatch handle, we need to allocate a
        // dispatch entry now. This should only be the case for functions using the
        // generic many_closures_cell (for example builtin functions), and only for
        // functions using certain kinds of code.
        if many_closures_cell {
            // TODO(saelo): in the future, we probably want to use
            // code->parameter_count() here instead, but not all Code objects know
            // their parameter count yet.
            JSFunction::clear_dispatch_handle(function_handle.op_arrow().op_arrow());
            JSFunction::AllocateDispatchHandle(
                DirectHandle_JSFunction::new_JSFunction(function_handle),
                isolate,
                SharedFunctionInfo::internal_formal_parameter_count_with_receiver(
                    (*this).sfi_.op_arrow().op_arrow().op_arrow(),
                ),
                code,
                UPDATE_WRITE_BARRIER,
            );
        }
        function_handle
    }
}

impl Factory {
    pub unsafe fn NewHashSeedWrapper(this: *mut Self) -> Handle_HashSeedWrapper {
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).hash_seed_wrapper_map());
        let data_offset: usize = offset_of!(HashSeedWrapper, data_);
        let alignment: AllocationAlignment = if data_offset == 4 { kDoubleUnaligned } else { kDoubleAligned };
        let result = FactoryBase_Factory::AllocateRawWithImmortalMap(
            this as *mut FactoryBase_Factory,
            size_of::<HashSeedWrapper>() as i32,
            allocation_type::kReadOnly,
            map,
            alignment,
            AllocationHint::new(),
        );
        handle_HashSeedWrapper(Cast_HashSeedWrapper_4279(result, SourceLocation::CurrentIfDebug()), Self::isolate(this))
    }

    pub unsafe fn NewJSDispatchHandle(
        this: *mut Self,
        parameter_count: u16,
        code: DirectHandle_Code,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) -> JSDispatchHandle {
        let gc_interval = Heap::dispatch_table_gc_interval(Isolate::heap(Self::isolate(this)));
        if gc_interval > 0 {
            if rt::rem(Heap::increment_dispatch_table_allocations(Isolate::heap(Self::isolate(this))), gc_interval) == 0
            {
                Heap::CollectAllGarbage(
                    Isolate::heap(Self::isolate(this)),
                    GCFlags::new_GCFlag(gc_flag::kNoFlags),
                    garbage_collection_reason::kTesting,
                    kNoGCCallbackFlags,
                    PerformHeapLimitCheck::new(true),
                );
            }
        }
        FactoryBase_Factory::NewJSDispatchHandle(this as *mut FactoryBase_Factory, parameter_count, code, space)
    }
}

pub type FunctionMode = u32;
pub const kWithNameBit: FunctionMode = 1 << 0;
pub const kWithWritablePrototypeBit: FunctionMode = 1 << 1;
pub const kWithReadonlyPrototypeBit: FunctionMode = 1 << 2;
pub const kWithPrototypeBits: FunctionMode = kWithWritablePrototypeBit | kWithReadonlyPrototypeBit;
pub const FUNCTION_WITHOUT_PROTOTYPE: FunctionMode = 0;
pub const METHOD_WITH_NAME: FunctionMode = kWithNameBit;
pub const FUNCTION_WITH_WRITEABLE_PROTOTYPE: FunctionMode = kWithWritablePrototypeBit;
pub const FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE: FunctionMode = kWithWritablePrototypeBit | kWithNameBit;
pub const FUNCTION_WITH_READONLY_PROTOTYPE: FunctionMode = kWithReadonlyPrototypeBit;
pub const FUNCTION_WITH_NAME_AND_READONLY_PROTOTYPE: FunctionMode = kWithReadonlyPrototypeBit | kWithNameBit;

#[inline]
pub unsafe fn IsFunctionModeWithPrototype(function_mode: FunctionMode) -> bool {
    (function_mode as i32 & kWithPrototypeBits as i32) != 0
}

#[inline]
pub unsafe fn IsFunctionModeWithWritablePrototype(function_mode: FunctionMode) -> bool {
    (function_mode as i32 & kWithWritablePrototypeBit as i32) != 0
}

#[inline]
pub unsafe fn IsFunctionModeWithName(function_mode: FunctionMode) -> bool {
    (function_mode as i32 & kWithNameBit as i32) != 0
}

pub type ArrayStorageAllocationMode = i32;
pub mod array_storage_allocation_mode {
    pub const DONT_INITIALIZE_ARRAY_ELEMENTS: i32 = 0;
    pub const INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE: i32 = 1;
}

// Interface for handle based allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory {
    pub _empty: u8,
}

impl Factory {
    #[inline]
    pub unsafe fn NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
        this: *mut Self,
        str_: Vector_const_u8,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        Self::NewStringFromUtf8_Vector_const_u8_UnicodeConfig_AllocationType(
            this,
            str_,
            UnicodeConfig::new_Utf8Variant(utf8_variant),
            allocation,
        )
    }

    #[inline]
    pub unsafe fn NewMapWithMetaMap(
        this: *mut Self,
        meta_map: DirectHandle_Map,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle_Map {
        Self::NewMapWithMetaMap_i32(
            this,
            meta_map,
            Map::kSize,
            type_,
            instance_size,
            elements_kind,
            inobject_properties,
            allocation_type,
        )
    }

    #[inline]
    pub unsafe fn NewJSArray(
        this: *mut Self,
        capacity: i32,
        mut elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle_JSArray {
        if capacity != 0 {
            elements_kind = GetHoleyElementsKind(elements_kind);
        }
        Self::NewJSArray_ElementsKind(
            this,
            elements_kind,
            0,
            capacity as u32,
            array_storage_allocation_mode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            allocation,
        )
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_JSFunction_MessageTemplate_1052(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        ))
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_JSArrayBuffer(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: DirectHandle_JSArrayBuffer,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSArrayBuffer_DirectHandle_JSArrayBuffer(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_JSObject(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: DirectHandle_JSObject,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSObject_DirectHandle_JSObject(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_JSReceiver(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: DirectHandle_JSReceiver,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_String__DirectHandle_JSFunction(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn NewError_Handle_Object_DirectHandle_JSFunction(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: Handle_Object,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Object(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn NewError_Handle_String_(
        this: *mut Self,
        constructor: DirectHandle_JSFunction,
        template_index: MessageTemplate,
        args: Handle_String_,
    ) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            constructor,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        ))
    }

    #[inline]
    pub unsafe fn ShadowRealmNewTypeErrorCopy_DirectHandle_String_(
        this: *mut Self,
        original: DirectHandle_Object,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> DirectHandle_JSObject {
        Self::ShadowRealmNewTypeErrorCopy(
            this,
            original,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Object(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewError_Handle_String__Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_String_(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewEvalError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewEvalError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewEvalError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewEvalError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Object(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewEvalError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewEvalError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_76d3(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
        args_3: Handle_String_,
        args_4: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    args,
                    DirectHandle_Object::new_String_(args_3),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[args] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_5e7b(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_String_,
        args_4: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_DirectHandle_Number(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Number,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Number_DirectHandle_Number(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_92a8(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
        args_3: DirectHandle_JSReceiver,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_InternalizedString(args),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_3487(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_InternalizedString(args), args_3]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_b341(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
        args_3: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_InternalizedString(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_InternalizedString(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_InternalizedString(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__3742(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_Object(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__b82b(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_String_,
        args_4: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_String_(args_3),
                    DirectHandle_Object::new_Object(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_String_(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_Number(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Number,
    ) -> Handle_JSObject {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Number(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError_DirectHandle_Name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
    ) -> Handle_JSObject {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Name_DirectHandle_Name(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError_Handle_Name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Name,
    ) -> Handle_JSObject {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Name(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Object(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSuppressedError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewSuppressedError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_5d75(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_String_,
        args_4: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_d5f4(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_cd22(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_Handle_String__cee4(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_HeapObject(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_HeapObject,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_JSObject(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSObject,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSObject_DirectHandle_JSObject(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_JSReceiver(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSReceiver,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_JSTemporalPlainDate(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSTemporalPlainDate,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSTemporalPlainDate(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_2125(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSTemporalPlainMonthDay,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSTemporalPlainMonthDay(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_JSTemporalPlainTime(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSTemporalPlainTime,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSTemporalPlainTime(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_3a99(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSTemporalPlainYearMonth,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSTemporalPlainYearMonth(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_ad08(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
        args_3: DirectHandle_JSObject,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Name_DirectHandle_Name(args),
                    DirectHandle_Object::new_JSObject_DirectHandle_JSObject(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_f520(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Name_DirectHandle_Name(args), args_3]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_87de(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
        args_3: DirectHandle_JSAny,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Name_DirectHandle_Name(args),
                    DirectHandle_Object::new_JSAny_DirectHandle_JSAny(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_19ee(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
        args_3: Handle_String_,
        args_4: DirectHandle_JSModuleNamespace,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Name_DirectHandle_Name(args),
                    DirectHandle_Object::new_String_(args_3),
                    DirectHandle_Object::new_JSModuleNamespace(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_2ab9(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
        args_3: Handle_String_,
        args_4: DirectHandle_JSReceiver,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Name_DirectHandle_Name(args),
                    DirectHandle_Object::new_String_(args_3),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_254d(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
        args_3: Handle_JSAny,
        args_4: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Name_DirectHandle_Name(args),
                    DirectHandle_Object::new_JSAny(args_3),
                    args_4,
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_Name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Name,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Name_DirectHandle_Name(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_a673(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
        args_3: DirectHandle_Name,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[args, DirectHandle_Object::new_Name_DirectHandle_Name(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_f36f(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[args, args_3] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_71f0(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
        args_3: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[args, DirectHandle_Object::new_String__DirectHandle_String_(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_1e0f(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
        args_3: Handle_String_,
        args_4: DirectHandle_JSAny,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    args,
                    DirectHandle_Object::new_String_(args_3),
                    DirectHandle_Object::new_JSAny_DirectHandle_JSAny(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[args] as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_4f55(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_Name,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_Name_DirectHandle_Name(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_30a7(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args), args_3]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_d8f2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_String_,
        args_4: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                    args_4,
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_5731(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: DirectHandle_Symbol,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_Symbol_DirectHandle_Symbol(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_9a41(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
        args_3: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String__DirectHandle_String_(args),
                    DirectHandle_Object::new_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String__DirectHandle_String_(args)]
                    as *const [DirectHandle_Object; 1] as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_9c42(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSAny,
        args_3: DirectHandle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_JSAny_DirectHandle_JSAny(args),
                    DirectHandle_Object::new_String__DirectHandle_String_(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_JSAny(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle_JSAny,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSAny_DirectHandle_JSAny(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Boolean(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Boolean,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Boolean(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_HeapObject(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_HeapObject,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_HeapObject(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_6122(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_InternalizedString(args), args_3]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_32ef(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
        args_3: Handle_String_,
        args_4: DirectHandle_JSArray,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_InternalizedString(args),
                    DirectHandle_Object::new_String_(args_3),
                    DirectHandle_Object::new_JSArray_DirectHandle_JSArray(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_InternalizedString(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_InternalizedString,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_InternalizedString(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Name(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Name,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Name(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Null_c83b(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Null,
        args_3: Handle_InternalizedString,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Null(args), DirectHandle_Object::new_InternalizedString(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Object_4c1c(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Object,
        args_3: DirectHandle_Name,
        args_4: DirectHandle_JSReceiver,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Object(args),
                    DirectHandle_Object::new_Name_DirectHandle_Name(args_3),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Object_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Object,
        args_3: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Object(args), DirectHandle_Object::new_Object(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Object(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__979d(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_JSArrayBuffer,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_JSArrayBuffer_DirectHandle_JSArrayBuffer(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__21f2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_JSReceiver,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__39c3(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_JSTypedArray,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_JSTypedArray_DirectHandle_JSTypedArray(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__a25e(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), args_3] as *const [DirectHandle_Object; 2]
                    as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__aec3(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: DirectHandle_JSAny,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_JSAny_DirectHandle_JSAny(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__6550(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_InternalizedString,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_InternalizedString(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__5668(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_JSArrayBuffer,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_JSArrayBuffer(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__Handle_JSObject(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_JSObject,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_JSObject(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__Handle_JSReceiver(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_JSReceiver,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_JSReceiver(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__ae2f(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_Object,
        args_4: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_String_(args),
                    DirectHandle_Object::new_Object(args_3),
                    DirectHandle_Object::new_String_(args_4),
                ] as *const [DirectHandle_Object; 3] as *const DirectHandle_Object,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_Object(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_String_(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__Handle_JSAny(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
        args_3: Handle_JSAny,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args), DirectHandle_Object::new_JSAny(args_3)]
                    as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_String_,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_String_(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Symbol(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Symbol,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Symbol(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_JSAny(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_JSAny,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_JSAny(args)] as *const [DirectHandle_Object; 1]
                    as *const DirectHandle_Object,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Number_3af2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Number,
        args_3: DirectHandle_JSArray,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[
                    DirectHandle_Object::new_Number(args),
                    DirectHandle_Object::new_JSArray_DirectHandle_JSArray(args_3),
                ] as *const [DirectHandle_Object; 2] as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Number_be32(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle_Number,
        args_3: DirectHandle_Object,
    ) -> Handle_JSObject {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                __begin_: &[DirectHandle_Object::new_Number(args), args_3] as *const [DirectHandle_Object; 2]
                    as *const DirectHandle_Object,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewWasmSuspendError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewWasmSuspendError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn NewWasmRuntimeError(this: *mut Self, template_index: MessageTemplate) -> Handle_JSObject {
        Self::NewWasmRuntimeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object::new()),
        )
    }

    #[inline]
    pub unsafe fn Uint32ToString(this: *mut Self, value: u32, check_cache: bool) -> DirectHandle_String_ {
        DirectHandle_String_::new_String_(Self::SizeToString(this, value as usize, check_cache))
    }

    #[inline]
    pub unsafe fn NewForTest(this: *mut Self, map: DirectHandle_Map, allocation: AllocationType) -> Tagged_HeapObject {
        Self::New(this, map, allocation)
    }
}

// Helper class for creating JSFunction objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_JSFunctionBuilder {
    pub isolate_: *mut Isolate,
    pub sfi_: DirectHandle_SharedFunctionInfo,
    pub context_: DirectHandle_Context,
    pub maybe_map_: MaybeDirectHandle_Map,
    pub maybe_feedback_cell_: MaybeDirectHandle_FeedbackCell,
    pub maybe_code_: MaybeDirectHandle_Code,
    pub allocation_type_: AllocationType,
}

impl Factory_JSFunctionBuilder {
    #[inline]
    pub unsafe fn set_map(this: *mut Self, v: DirectHandle_Map) -> *mut Self {
        (*this).maybe_map_ = MaybeDirectHandle_Map::new_Map_DirectHandle_Map(v);
        this
    }

    #[inline]
    pub unsafe fn set_allocation_type(this: *mut Self, v: AllocationType) -> *mut Self {
        (*this).allocation_type_ = v;
        this
    }

    #[inline]
    pub unsafe fn set_feedback_cell(this: *mut Self, v: DirectHandle_FeedbackCell) -> *mut Self {
        (*this).maybe_feedback_cell_ = MaybeDirectHandle_FeedbackCell::new_FeedbackCell(v);
        this
    }

    // Explicitly sets the initial Code object installed into the
    // JSDispatchTable instead of querying SharedFunctionInfo::GetCode.
    #[inline]
    pub unsafe fn set_code(this: *mut Self, v: DirectHandle_Code) -> *mut Self {
        (*this).maybe_code_ = MaybeDirectHandle_Code::new_Code_DirectHandle_Code(v);
        this
    }
}

// Allows creation of InstructionStream objects. It provides two build
// methods, one of which tries to gracefully handle allocation failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_CodeBuilder {
    pub isolate_: *mut Isolate,
    pub local_isolate_: *mut LocalIsolate,
    pub code_desc_: *const CodeDesc,
    pub kind_: CodeKind,
    pub self_reference_: MaybeHandle_Object,
    pub builtin_: Builtin,
    pub inlined_bytecode_size_: u32,
    pub osr_offset_: BytecodeOffset,
    pub bytecode_offset_table_: MaybeHandle_TrustedByteArray,
    pub source_position_table_: MaybeHandle_TrustedByteArray,
    pub deoptimization_data_: MaybeHandle_DeoptimizationData,
    pub interpreter_data_: MaybeHandle_3b26,
    pub profiler_data_: *mut BasicBlockProfilerData,
    pub is_context_specialized_: bool,
    pub is_turbofanned_: bool,
    pub stack_slots_: u32,
    pub parameter_count_: u16,
}

impl Factory_CodeBuilder {
    // Sets the self-reference object in which a reference to the code object is
    // stored. This allows generated code to reference its own InstructionStream
    // object by using this handle.
    #[inline]
    pub unsafe fn set_self_reference(this: *mut Self, self_reference: Handle_Object) -> *mut Self {
        (*this).self_reference_ = MaybeHandle_Object::new_Object(self_reference);
        this
    }

    #[inline]
    pub unsafe fn set_builtin(this: *mut Self, builtin: Builtin) -> *mut Self {
        (*this).builtin_ = builtin;
        this
    }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(this: *mut Self, size: u32) -> *mut Self {
        (*this).inlined_bytecode_size_ = size;
        this
    }

    #[inline]
    pub unsafe fn set_osr_offset(this: *mut Self, offset: BytecodeOffset) -> *mut Self {
        (*this).osr_offset_ = offset;
        this
    }

    #[inline]
    pub unsafe fn set_source_position_table(this: *mut Self, table: Handle_TrustedByteArray) -> *mut Self {
        (*this).source_position_table_ = MaybeHandle_TrustedByteArray::new_TrustedByteArray(table);
        this
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_table(this: *mut Self, table: Handle_TrustedByteArray) -> *mut Self {
        (*this).bytecode_offset_table_ = MaybeHandle_TrustedByteArray::new_TrustedByteArray(table);
        this
    }

    #[inline]
    pub unsafe fn set_deoptimization_data(this: *mut Self, deopt_data: Handle_DeoptimizationData) -> *mut Self {
        (*this).deoptimization_data_ = MaybeHandle_DeoptimizationData::new_DeoptimizationData(deopt_data);
        this
    }

    #[inline]
    pub unsafe fn set_is_context_specialized(this: *mut Self) -> *mut Self {
        (*this).is_context_specialized_ = true;
        this
    }

    #[inline]
    pub unsafe fn set_is_turbofanned(this: *mut Self) -> *mut Self {
        (*this).is_turbofanned_ = true;
        this
    }

    #[inline]
    pub unsafe fn set_stack_slots(this: *mut Self, stack_slots: i32) -> *mut Self {
        (*this).stack_slots_ = stack_slots as u32;
        this
    }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, parameter_count: u16) -> *mut Self {
        (*this).parameter_count_ = parameter_count;
        this
    }

    #[inline]
    pub unsafe fn set_profiler_data(this: *mut Self, profiler_data: *mut BasicBlockProfilerData) -> *mut Self {
        (*this).profiler_data_ = profiler_data;
        this
    }
}

impl Factory {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        // Downcast to the privately inherited sub-class using c-style casts to
        // avoid undefined behavior (as static_cast cannot cast across private
        // bases).
        // NOLINTNEXTLINE (google-readability-casting)
        this as *mut Isolate
    }
}
