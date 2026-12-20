// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h, src/heap/factory.cc, src/heap/factory.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_exception::exception_context;
use crate::include::v8_internal::{ExternalPointerTag, kNullAddress};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalOneByteStringResource_vtable,
    String__ExternalStringResource, String__ExternalStringResourceBase, String__ExternalStringResourceBase_vtable,
    String__ExternalStringResource_vtable,
};
use crate::include::v8_promise::promise_hook_type;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_BackingStore_43bf7, unique_ptr_u16_array, unique_ptr_u8_array};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_Tagged_NativeContext, optional_cd02};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{
    AdaptArgumentsTag, ClearFreedMemoryModeTag, HasGuardRegionsTag, HeapObjectSizeTag, InitializedFlagTag,
    JSDispatchHandleAliasTag, PerformHeapLimitCheckTag, ResizableFlagTag, SharedFlagTag,
};
use crate::src::base::atomicops::{Relaxed_Load_i16, Relaxed_Memcpy, Relaxed_Store_i16};
use crate::src::base::bit_field::{
    BitField_DisposableStackState_0_1, BitField_bool_0_1, BitField_bool_0_1_u8, BitField_bool_22_1, BitField_bool_27_1,
    BitField_i32_0_10, BitField_i32_29_3, BitField_u32_2_30, DisposeHintBit, base_kShift_185f4, base_kShift_41d33,
    base_kShift_445f6, base_kShift_5b854, base_kShift_a1b38,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, CmpNEImpl_usize_i32, FatalNoSecurityImpact, V8_Fatal,
};
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    OneByteVector_usize, StaticOneByteVector, VectorOf_265, base_Vector_02473, base_Vector_d161b,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::Compiler;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, EVAL_SCOPE, ExtendedMapKind, ExternalArrayType,
    FUNCTION_SCOPE, InterceptorKind, NewJSObjectType, RelaxedStoreTag, ScriptEventType, ShouldThrow,
    StringTransitionStrategy, ToPrimitiveHint, USE_DEFAULT_MINIMUM_CAPACITY, WasmCodePointer, allocation_type,
    concurrency_mode, garbage_collection_reason, interceptor_kind, is_strict, kAcquireLoad, kAdapt,
    kContiguousReadOnlySpaceMask, kDontAdapt, kDontThrow, kDoubleAligned, kDoubleUnaligned, kExternalBigInt64Array,
    kExternalBigUint64Array, kExternalFloat16Array, kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array,
    kExternalInt32Array, kExternalInt8Array, kExternalUint16Array, kExternalUint32Array, kExternalUint8Array,
    kExternalUint8ClampedArray, kMaxInt, kMaxSafeInteger, kRelaxedStore, kReleaseStore, kTaggedAligned, kTaggedSize,
    kThrowOnError, language_mode, new_js_object_type, script_event_type, store_origin, string_transition_strategy,
    to_primitive_hint,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::logging::CmpNEImpl_i32_u32;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_WasmDispatchTableData_0;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation, SKIP_NONE, error_utils_stack_trace_collection};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_FixedInt32Array, DirectHandle_FixedUInt32Array, DirectHandle_JSPrototype,
    DirectHandle_Number, DirectHandle_Union_SharedFunctionInfo_Script, DirectHandle_Union_Smi_JSFunction, Handle,
    HandleScope, Handle_30dd, UncheckedCast, direct_handle_Smi, handle_87, handle_T_LocalIsolate_ptr_77,
    indirect_handle_Isolate_ptr, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeHandle, MaybeHandle_3b26, MaybeObjectDirectHandle, kNullMaybeHandle,
};
use crate::src::heap::allocation_result::{AllocationOrigin, allocation_origin};
use crate::src::heap::factory_base::{
    FactoryBase, NewCodeOptions, NumberCacheMode, kNumberToStringBufferSize, number_cache_mode,
};
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::{
    AccessCheckInfo, AccessorInfo, AccessorInfo_Flags, InterceptorInfo, InterceptorInfo_Flags,
};
use crate::src::objects::arguments::AliasedArgumentsEntry;
use crate::src::objects::backing_store::{BackingStore, wasm_memory_flag};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    TrustedCast_Tagged_HeapObject, internal_Cast_T_SourceLocation_520_1039d, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_4cb01, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
    internal_TrustedCast_T_SourceLocation_390_5e17d, internal_UncheckedCast_T_244_4cac1,
    internal_UncheckedCast_T_244_e8afd, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67, internal_UncheckedCast_Tagged_Object_244_822fb,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, ContextCell, NativeContext, ScriptContextTable};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, DebugInfo, DebugInfo_DebuggerHints, DebugInfo_Flags, DebugScriptScopeInfo,
    ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary};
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
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase_FixedArray_Object,
    TaggedArrayBase_WeakArrayList_c721, TaggedArrayBase_WeakFixedArray_MaybeObject, TaggedArrayBase_bb52,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, kDefaultMode,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, FixedIntegerArrayBase, PrimitiveArrayBase_ByteArray_u8,
    PrimitiveArrayBase_FixedDoubleArray_f64, TrustedByteArray,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::function_kind::{
    FunctionKind, IsAsyncGeneratorFunction, IsModuleWithTopLevelAwait, IsResumableFunction, function_kind,
};
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    HashTable, ObjectHashTable, ObjectHashTableShape, RegisteredSymbolTable, internal_kMaxCapacity_4b0f4,
    kElementsStartIndex, kEntrySize,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsInternalizedString_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject,
    IsString_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::instance_type::{
    InstanceType, IsInternalizedString, IsJSApiObject_InstanceType, IsJSObject_InstanceType, IsJSReceiver_InstanceType,
    IsOneByteString, IsSharedString_InstanceType,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::{JSArray, TemplateLiteralObject};
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSArrayBufferView_Bits, JSDataViewOrRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_collection::{JSMap, JSSet, JSWeakCollection, JSWeakMap};
use crate::src::objects::js_disposable_stack::{
    JSAsyncDisposableStack, JSDisposableStackBase, JSDisposableStackBase_Status, JSSyncDisposableStack,
};
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype, JSWrappedFunction,
};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSAsyncFromSyncIterator, JSExternalObject, JSGlobalObject, JSGlobalProxy,
    JSIteratorResult, JSMessageObject, JSObject, JSReceiver, JSStringIterator, JSUint8ArraySetFromResult,
};
use crate::src::objects::js_promise::{JSPromise, JSPromise_Flags};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, IrRegExpData_Bits, JSRegExp, RegExpData, RegExpDataWrapper, reg_exp_data_type,
};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::managed::{CppGCManagedBase, TrustedManaged};
use crate::src::objects::map::{ExtendedMap, ExtendedMapSizeForKind, Map, Map_Bits1, Map_Bits2, Map_Bits3};
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{CallableTask, CallbackTask};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::{
    IsUniqueName, Name, PrivateSymbolKind, Symbol, Symbol_Flags, name_hash_field_type, private_symbol_kind,
};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{
    IsCallable_Tagged_HeapObject, IsConstructor_Tagged_HeapObject, Object, SKIP_WRITE_BARRIER, SPECIAL_TRANSITION,
    SharedObjectConditionalSafePublishGuard, UPDATE_WRITE_BARRIER, WriteBarrierMode, kVariableSizeSentinel,
};
use crate::src::objects::oddball::{Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, SmallOrderedHashMap, SmallOrderedHashSet, SmallOrderedHashTable,
    SmallOrderedHashTableImpl, SmallOrderedNameDictionary, kInitialCapacity,
};
use crate::src::objects::pod_array::PodArray_pair_i32_i32;
use crate::src::objects::promise::{PromiseCapability, PromiseResolveThenableJobTask};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FROZEN, NONE, PropertyAttributes, PropertyDetails, READ_ONLY, Representation,
    kInvalidEnumCacheSentinel, property_cell_type, property_kind,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{InterpreterData, OnHeapBasicBlockProfilerData, SharedFunctionInfo};
use crate::src::objects::slots::{MemsetTagged_T, internal_kSlotDataSize_4d82c};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModuleInfo, SourceTextModule_Flags};
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, ExternalStringResourceWrapper, ExternalTwoByteString, InternalizedString,
    SeqOneByteString, SeqSubStringKey, SeqTwoByteString, SharedStringAccessGuardIfNeeded, SlicedString, String_,
    String__FlatContent, ThinString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::{ForInEnumeratorHolder, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_17a2, Tagged_24bc, Tagged_99d4, Tagged_9f24, Tagged_HeapObject, Tagged_JSObjectOrUndefined,
    Tagged_JSPrototype, Tagged_MaybeObject, Tagged_Object, Tagged_ReadOnly_Map, Tagged_Smi,
    Tagged_Union_ArrayList_Undefined, Tagged_Union_Cell_Undefined, Tagged_Union_CoverageInfo_Undefined,
    Tagged_Union_JSPromise_Undefined, Tagged_Union_JSReceiver_Undefined, Tagged_Union_Null_Weak_Map,
    Tagged_Union_Smi_Cell, Tagged_Union_SourceTextModule_TheHole, Tagged_Union_StackTraceInfo_TheHole,
    Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject, Tagged_Union_WasmCustomMapWrapper_Null,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedField_Object, TaggedMember_Union_String__Undefined};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{
    DictionaryTemplateInfo, FunctionTemplateInfo, FunctionTemplateInfo_Flags, ObjectTemplateInfo,
    ObjectTemplateInfo_Flags, TemplateInfo, TemplateInfoWithProperties, TemplateInfo_Flags,
};
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{
    TurbofanBitsetType, TurbofanHeapConstantType, TurbofanOtherNumberConstantType, TurbofanRangeType, TurbofanType,
    TurbofanTypeHighBits, TurbofanTypeLowBits, TurbofanUnionType,
};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftFloat64Type, TurboshaftFloatSpecialValues,
    TurboshaftWord32RangeType, TurboshaftWord32SetType, TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::objects::union::{
    JSAny, JSCallable, Union_1fd9, Union_Code_BytecodeArray_Undefined, Union_JSReceiver_Map_Tuple2_TheHole,
    Union_Smi_79d6, Union_Smi_HeapNumber_391e, Union_Smi_HeapNumber_66d4, Union_Smi_b316, internal_Union_e13b5,
};
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, root_index};
use crate::src::sandbox::external_entity_table::ExternalEntityTable_Space;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant, utf8_variant};
use crate::src::strings::unicode_decoder::{
    DecoderTraits_StrictUtf8Decoder, DecoderTraits_Utf8Decoder, StrictUtf8Decoder, Utf8Decoder, Utf8DecoderBase,
    Wtf8Decoder,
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
    WasmDispatchTableData, WasmDispatchTableForImports, WasmExportedFunctionData, WasmFastApiCallData, WasmFuncRef,
    WasmFunctionData, WasmImportData, WasmInternalFunction, WasmResumeData, WasmStackObject, WasmStruct,
    WasmSuspenderObject, WasmTrustedInstanceData, WasmTrustedInstanceData_kProtectedFieldOffsets,
    WasmTrustedInstanceData_kTaggedFieldOffsets, WasmTypeInfo, on_resume,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl Factory {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Handle<RegisteredSymbolTable> {
        Handle::<RegisteredSymbolTable>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kApiPrivateSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Handle<RegisteredSymbolTable> {
        Handle::<RegisteredSymbolTable>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kApiSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArgumentsIteratorAccessor,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayBufferDetachingProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayBufferMutableProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncArrayLikeOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncArrayLikeOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncIterableOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayFromAsyncIterableOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArrayLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kArraySpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncDisposableStackOnFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncDisposableStackOnRejectedSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncDisposeFromSyncDisposeSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncFunctionAwaitRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncFunctionAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorAwaitRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorReturnResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kAsyncIteratorValueUnwrapSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Handle<ArrayList> {
        Handle::<ArrayList>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBasicBlockProfilingData,
        ))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBoundFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBoundFunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kBuiltinsConstantsTable,
        ))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kCachedBigIntDivisor,
        ))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kConstructStubCreateDeoptPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kConstructStubInvokeDeoptPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kCurrentMicrotask,
        ))
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDeoptPCOffsetAfterAdaptShadowStack,
        ))
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Handle<WeakArrayList> {
        Handle::<WeakArrayList>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDetachedContexts,
        ))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Handle<DoubleStringCache> {
        Handle::<DoubleStringCache>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDoubleStringCache,
        ))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Handle<ProtectedFixedArray> {
        Handle::<ProtectedFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyProtectedFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Handle<ProtectedWeakFixedArray> {
        Handle::<ProtectedWeakFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyProtectedWeakFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Handle<Script> {
        Handle::<Script>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyScript,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Handle<TrustedByteArray> {
        Handle::<TrustedByteArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyTrustedByteArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Handle<TrustedFixedArray> {
        Handle::<TrustedFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyTrustedFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Handle<TrustedWeakFixedArray> {
        Handle::<TrustedWeakFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyTrustedWeakFixedArray,
        ))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Handle<WasmDispatchTable> {
        Handle::<WasmDispatchTable>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kEmptyWasmDispatchTable,
        ))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Handle<FunctionTemplateInfo> {
        Handle::<FunctionTemplateInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kErrorStackGetterSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Handle<FunctionTemplateInfo> {
        Handle::<FunctionTemplateInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kErrorStackSetterSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFeedbackVectorsForProfilingTools,
        ))
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionNameAccessor,
        ))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionPrototypeAccessor,
        ))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionsMarkedForDisabledEagerInlining,
        ))
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kFunctionsMarkedForManualOptimization,
        ))
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kInterpreterEntryReturnPCOffset,
        ))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kIsConcatSpreadableProtector,
        ))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Handle<ProtectedWeakFixedArray> {
        Handle::<ProtectedWeakFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kJSToWasmWrappers,
        ))
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kLastDebuggingId,
        ))
    }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kLastScriptId,
        ))
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kLastStackTraceId,
        ))
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kInstantiateLazyClosureAccessor,
        ))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kDebugLocalsBlockListCache,
        ))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMapIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMaterializedObjects,
        ))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMegaDOMProtector,
        ))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Handle<ArrayList> {
        Handle::<ArrayList>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kMessageListeners,
        ))
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kModuleNamespaceEntryAccessor,
        ))
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNextCachedBigIntDivisor,
        ))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Handle<Smi> {
        Handle::<Smi>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNextTemplateSerialNumber,
        ))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoDateTimeConfigurationChangeProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoElementsProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoProfilingProtector,
        ))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNoUndetectableObjectsProtector,
        ))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kNumberStringNotRegexpLikeProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAllResolveElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAllSettledRejectElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAllSettledResolveElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseAnyRejectElementClosureSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseCapabilityDefaultRejectSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseCapabilityDefaultResolveSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseCatchFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseGetCapabilitiesExecutorSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseHookProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseResolveProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseSpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseThenFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseThenProtector,
        ))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseThrowerFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPromiseValueThunkFinallySharedFun,
        ))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kProxyRevokeSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Handle<RegisteredSymbolTable> {
        Handle::<RegisteredSymbolTable>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kPublicSymbolTable,
        ))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpMatchGlobalAtomCache,
        ))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpMultipleCache,
        ))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpSpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kRegExpSplitCache,
        ))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Handle<WeakArrayList> {
        Handle::<WeakArrayList>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kScriptList,
        ))
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSerializedGlobalProxySizes,
        ))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSerializedObjects,
        ))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSetIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kShadowRealmImportValueFulfilledSharedFun,
        ))
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Handle<WeakArrayList> {
        Handle::<WeakArrayList>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSharedWasmMemories,
        ))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Handle<SmiStringCache> {
        Handle::<SmiStringCache>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSmiStringCache,
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSourceTextModuleExecuteAsyncModuleFulfilledSFI,
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kSourceTextModuleExecuteAsyncModuleRejectedSFI,
        ))
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringIteratorProtector,
        ))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringLengthProtector,
        ))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringSplitCache,
        ))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kStringWrapperToPrimitiveProtector,
        ))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kTypedArraySpeciesProtector,
        ))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kValueUnavailableAccessor,
        ))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Handle<WeakFixedArray> {
        Handle::<WeakFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWasmCanonicalRtts,
        ))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Handle<WeakFixedArray> {
        Handle::<WeakFixedArray>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWasmSharedCanonicalRtts,
        ))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWeakRefsKeepDuringJob,
        ))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWrappedFunctionLengthAccessor,
        ))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr(RootsTable::op_index(
            Isolate::roots_table(Self::isolate(this)),
            root_index::kWrappedFunctionNameAccessor,
        ))
    }

    /// Internalized strings are created in the old generation (data space).
    /// TODO(b/42203211): InternalizeString and InternalizeName are templatized so
    /// that passing a Handle<T> is not ambiguous when T is a subtype of String or
    /// Name (it could be implicitly converted both to Handle<String> and to
    /// DirectHandle<String>). Here, T should be a subtype of String, which is
    /// enforced by the second template argument and the similar restriction on
    /// Handle's constructor. When the migration to DirectHandle is complete,
    /// these functions can accept simply a DirectHandle<String> or
    /// DirectHandle<Name>.
    #[inline]
    pub unsafe fn InternalizeString<T: Copy>(this: *mut Self, string: Handle<T>) -> Handle<String_> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base) {
            return Handle::<String_>::new_T_172::<T>(string);
        }
        Handle::<String_>::new_T_172::<InternalizedString>(indirect_handle_Isolate_ptr::<InternalizedString>(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String_>::internal_new_T_674_84c5b::<T>(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_58<T: Copy>(this: *mut Self, string: DirectHandle<T>) -> DirectHandle<String_> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base) {
            return DirectHandle::<String_>::new_T_669::<T>(string);
        }
        DirectHandle::<String_>::new_T_669::<InternalizedString>(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            DirectHandle::<String_>::new_T_669::<T>(string),
        ))
    }

    /// String creation functions.  Most of the string creation functions take
    /// an AllocationType argument to optionally request that they be
    /// allocated in the old generation. Otherwise the default is
    /// AllocationType::kYoung.
    ///
    /// Creates a new String object.  There are two String encodings: one-byte and
    /// two-byte.  One should choose between the three string factory functions
    /// based on the encoding of the string buffer that the string is
    /// initialized from.
    ///   - ...FromOneByte (defined in FactoryBase) initializes the string from a
    ///     buffer that is Latin1 encoded (it does not check that the buffer is
    ///     Latin1 encoded) and the result will be Latin1 encoded.
    ///   - ...FromUtf8 initializes the string from a buffer that is UTF-8
    ///     encoded.  If the characters are all ASCII characters, the result
    ///     will be Latin1 encoded, otherwise it will converted to two-byte.
    ///   - ...FromTwoByte initializes the string from a buffer that is two-byte
    ///     encoded.  If the characters are all Latin1 characters, the result
    ///     will be converted to Latin1, otherwise it will be left as two-byte.
    ///
    /// One-byte strings are allocated in old space when used as keys in the
    /// SourceCodeCache.
    #[inline]
    pub unsafe fn NewStringFromStaticChars<const N: usize>(
        this: *mut Self,
        str_: *const [i8; N],
        allocation: AllocationType,
    ) -> Handle<String_> {
        FactoryBase::<Self>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            this as *mut FactoryBase<Self>,
            StaticOneByteVector::<N>(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    /// Foreign objects are allocated in old space when allocated by the
    /// bootstrapper.
    pub unsafe fn NewForeign<const TAG: u16>(
        this: *mut Self,
        addr: usize,
        allocation_type: AllocationType,
    ) -> Handle<Foreign> {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map = FactoryBase::<Self>::internal_foreign_map_f97b3(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let foreign = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Foreign>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        Foreign::init_foreign_address::<TAG>(
            foreign.op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            addr,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<Foreign>(foreign, Self::isolate(this))
    }

    /// Creates an internalized copy of an external string. |string| must be
    /// of type StringClass.
    pub unsafe fn InternalizeExternalString<StringClass: Copy>(
        this: *mut Self,
        string: DirectHandle<String_>,
    ) -> DirectHandle<InternalizedString> {
        let map = FactoryBase::<Self>::internal_GetInPlaceInternalizedStringMap_Tagged_Map_264a9(
            this as *mut FactoryBase<Self>,
            HeapObject::map(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        )
        .ToHandleChecked();
        let external_string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<StringClass>(
            Self::New(this, map, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        ExternalString::InitPointerTableFields(external_string.op_arrow() as *mut ExternalString, Self::isolate(this));
        let cast_string = internal_Cast_T_SourceLocation_520_d1ea1::<String_, StringClass>(
            string.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        String_::set_length(
            external_string.op_arrow() as *mut String_,
            String_::length(cast_string.op_arrow() as *const String_),
        );
        Name::set_raw_hash_field(
            external_string.op_arrow() as *mut Name,
            Name::raw_hash_field(cast_string.op_arrow() as *const Name),
        );
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<StringClass>(
                external_string,
            ),
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
            internal_Cast_T_SourceLocation_520_d1ea1::<StringClass, InternalizedString>(
                external_string,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_JSFunction_MessageTemplate_T_1052<T: Copy>(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
                this,
                constructor,
                template_index,
                VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                    __begin_: &[DirectHandle::<Object>::new_T_669::<T>(args)] as *const [DirectHandle<Object>; 1]
                        as *const DirectHandle<Object>,
                    __size_: 1,
                }),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_NewRangeError_MessageTemplate_T_1090_42837<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<T>(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_MessageTemplate_T_T_1090<T: Copy, U: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
        args_3: DirectHandle<U>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args),
                    DirectHandle::<Object>::new_T_669::<U>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewRangeError_MessageTemplate_T_1090_54cc1<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewReferenceError_MessageTemplate_T_1091_d8bc3<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
    ) -> Handle<JSObject> {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<T>(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewReferenceError_MessageTemplate_T_1091_dac85<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
    ) -> Handle<JSObject> {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_1094_aa12d<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<T>(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_T_1094_de769<T: Copy, U: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
        args_3: DirectHandle<U>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<T>(args),
                    DirectHandle::<Object>::new_T_669::<U>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_db1dd<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<T>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<T>(args), args_3] as *const [DirectHandle<Object>; 2]
                    as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_Name<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_3: Handle<String_>,
        args_4: DirectHandle<T>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<Name>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                    DirectHandle::<Object>::new_T_669::<T>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_MessageTemplate_DirectHandle_Object_T_1094<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: DirectHandle<T>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[args, DirectHandle::<Object>::new_T_669::<T>(args_3)] as *const [DirectHandle<Object>; 2]
                    as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_1094_7a845<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb<T: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args), args_3]
                    as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_T_1094_dbab7<T: Copy, U: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
        args_3: Handle<U>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<U>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn internal_NewTypeError_MessageTemplate_T_T_1094_12479<T: Copy, U: Copy>(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<T>,
        args_3: DirectHandle<U>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args),
                    DirectHandle::<Object>::new_T_669::<U>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn InternalizeString_String_(this: *mut Self, string: Handle<String_>) -> Handle<String_> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base) {
            return string;
        }
        Handle::<String_>::new_T_172::<InternalizedString>(indirect_handle_Isolate_ptr::<InternalizedString>(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String_>::internal_new_T_674_f08ef(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeName_Name(this: *mut Self, name: Handle<Name>) -> Handle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if IsUniqueName(name.internal_op_deref_const_a21ff()) {
            return name;
        }
        Handle::<Name>::new_T_172::<InternalizedString>(indirect_handle_Isolate_ptr::<InternalizedString>(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    Name,
                    String_,
                >(
                    name, SourceLocation::CurrentIfDebug()
                )),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_String__DirectHandle_String_(
        this: *mut Self,
        string: DirectHandle<String_>,
    ) -> DirectHandle<String_> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base) {
            return string;
        }
        DirectHandle::<String_>::new_T_669::<InternalizedString>(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            string,
        ))
    }

    #[inline]
    pub unsafe fn InternalizeName_Name_DirectHandle_Name(
        this: *mut Self,
        name: DirectHandle<Name>,
    ) -> DirectHandle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if IsUniqueName(name.internal_op_deref_const_6bcd5()) {
            return name;
        }
        DirectHandle::<Name>::new_T_669::<InternalizedString>(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
        ))
    }

    /// Create a new string object which holds a substring of a string.
    #[inline]
    pub unsafe fn NewSubString_String__DirectHandle(
        this: *mut Self,
        str_: DirectHandle<String_>,
        begin: u32,
        end: u32,
    ) -> DirectHandle<String_> {
        if begin == 0 && end == String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return str_;
        }
        DirectHandle::<String_>::internal_new_T_674_f08ef(Self::NewProperSubString(this, str_, begin, end))
    }

    #[inline]
    pub unsafe fn NewSubString_String__Handle(
        this: *mut Self,
        str_: Handle<String_>,
        begin: u32,
        end: u32,
    ) -> Handle<String_> {
        if begin == 0 && end == String_::length(str_.internal_op_arrow_const_e867b().op_arrow()) {
            return str_;
        }
        Self::NewProperSubString(this, DirectHandle::<String_>::internal_new_T_674_f08ef(str_), begin, end)
    }

    #[inline]
    pub unsafe fn NewJSArrayWithElements(
        this: *mut Self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        Self::NewJSArrayWithElements_u32(
            this,
            elements,
            elements_kind,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
            allocation,
        )
    }

    /// Calls NewJSObjectFromMap or NewSlowJSObjectFromMap depending on whether the
    /// map is a dictionary map.
    #[inline]
    pub unsafe fn NewFastOrSlowJSObjectFromMap_i32(
        this: *mut Self,
        map: DirectHandle<Map>,
        number_of_slow_properties: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        let js_object: Handle<JSObject> =
            if Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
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
    pub unsafe fn NewFastOrSlowJSObjectFromMap(this: *mut Self, map: DirectHandle<Map>) -> Handle<JSObject> {
        Self::NewFastOrSlowJSObjectFromMap_i32(
            this,
            map,
            NameDictionary::kInitialCapacity,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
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
        // This DCHECK requires this function to be in -inl.h.
        (*this).interpreter_data_ =
            MaybeHandle_3b26::new_T_39::<internal_Union_e13b5<BytecodeArray, InterpreterData>>(interpreter_data);
        this
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, desc: *const CodeDesc, kind: CodeKind) {
        (*this).isolate_ = isolate;
        (*this).local_isolate_ = Isolate::main_thread_local_isolate((*this).isolate_);
        (*this).code_desc_ = desc;
        (*this).kind_ = kind;
        (*this).self_reference_ = MaybeHandle::<Object>::new();
        (*this).builtin_ = builtin::NoBuiltinId;
        (*this).inlined_bytecode_size_ = 0;
        (*this).osr_offset_ = BytecodeOffset::None_();
        (*this).bytecode_offset_table_ = MaybeHandle::<TrustedByteArray>::new();
        (*this).source_position_table_ = MaybeHandle::<TrustedByteArray>::new();
        (*this).deoptimization_data_ = MaybeHandle::<DeoptimizationData>::new();
        (*this).interpreter_data_ = MaybeHandle_3b26::new();
        (*this).profiler_data_ = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).is_context_specialized_ = false;
        (*this).is_turbofanned_ = false;
        (*this).stack_slots_ = 0;
        (*this).parameter_count_ = 0;
    }

    /// TODO(victorgomes): Remove Isolate dependency from CodeBuilder.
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
        (*this).self_reference_ = MaybeHandle::<Object>::new();
        (*this).builtin_ = builtin::NoBuiltinId;
        (*this).inlined_bytecode_size_ = 0;
        (*this).osr_offset_ = BytecodeOffset::None_();
        (*this).bytecode_offset_table_ = MaybeHandle::<TrustedByteArray>::new();
        (*this).source_position_table_ = MaybeHandle::<TrustedByteArray>::new();
        (*this).deoptimization_data_ = MaybeHandle::<DeoptimizationData>::new();
        (*this).interpreter_data_ = MaybeHandle_3b26::new();
        (*this).profiler_data_ = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).is_context_specialized_ = false;
        (*this).is_turbofanned_ = false;
        (*this).stack_slots_ = 0;
        (*this).parameter_count_ = 0;
    }

    pub unsafe fn NewTrustedByteArray(this: *mut Self, length: u32) -> DirectHandle<TrustedByteArray> {
        DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewTrustedByteArray_u32_AllocationType_dcfcd(
                LocalIsolate::factory((*this).local_isolate_) as *mut FactoryBase<LocalFactory>,
                length,
                allocation_type::kTrusted,
            ),
        )
    }

    pub unsafe fn NewCode(this: *mut Self, options: *const NewCodeOptions) -> Handle<Code> {
        FactoryBase::<LocalFactory>::internal_NewCode_NewCodeOptions_ref_742a3(
            LocalIsolate::factory((*this).local_isolate_) as *mut FactoryBase<LocalFactory>,
            options,
        )
    }

    pub unsafe fn BuildInternal(this: *mut Self, retry_allocation_or_fail: bool) -> MaybeHandle<Code> {
        let reloc_info = Self::NewTrustedByteArray(this, (*(*this).code_desc_).reloc_size as u32);
        // Basic block profiling data for builtins is stored in the JS heap rather
        // than in separately-allocated C++ objects. Allocate that data now if
        // appropriate.
        let mut on_heap_profiler_data = DirectHandle::<OnHeapBasicBlockProfilerData>::new();
        if !(*this).profiler_data_.is_null() && Isolate::IsGeneratingEmbeddedBuiltins((*this).isolate_) {
            on_heap_profiler_data = BasicBlockProfilerData::CopyToJSHeap((*this).profiler_data_, (*this).isolate_);
            // Add the on-heap data to a global list, which keeps it alive and allows
            // iteration.
            let list = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
                Heap::basic_block_profiling_data(Isolate::heap((*this).isolate_)),
                (*this).isolate_,
            );
            let new_list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
                (*this).isolate_,
                list,
                DirectHandle::<Object>::new_T_669::<OnHeapBasicBlockProfilerData>(on_heap_profiler_data),
                allocation_type::kOld,
            );
            Heap::SetBasicBlockProfilingData(Isolate::heap((*this).isolate_), new_list);
        }
        let istream_allocation = Self::AllocateUninitializedInstructionStream(this, retry_allocation_or_fail);
        if istream_allocation.is_null() {
            return MaybeHandle::<Code>::new();
        }
        // The InstructionStream object has not been fully initialized yet. We
        // rely on the fact that no allocation will happen from this point on.
        let raw_istream = InstructionStream::Initialize(
            istream_allocation,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new_LocalIsolate_ptr((*this).local_isolate_).instruction_stream_map(),
            ),
            CodeDesc::body_size((*this).code_desc_) as u32,
            (*(*this).code_desc_).constant_pool_offset,
            reloc_info.internal_op_deref_const_6bcd5(),
        );
        let istream = handle_T_LocalIsolate_ptr_77::<InstructionStream>(raw_istream, (*this).local_isolate_);
        // instruction_start=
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
            instruction_stream: MaybeHandle::<InstructionStream>::new_T_39::<InstructionStream>(istream),
            instruction_start: kNullAddress,
        };
        let code = Self::NewCode(this, &raw const new_code_options);
        let raw_istream = istream.internal_op_deref_const_a21ff();
        // Allow self references to created code object by patching the handle to
        // point to the newly allocated InstructionStream object.
        let mut self_reference = Handle::<Object>::new();
        if (*this).self_reference_.internal_ToHandle_T_const_64_1503d(&raw mut self_reference) {
            if Isolate::IsGeneratingEmbeddedBuiltins((*this).isolate_) {
                BuiltinsConstantsTableBuilder::PatchSelfReference(
                    Isolate::builtins_constants_table_builder((*this).isolate_),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(self_reference),
                    istream,
                );
            }
            Handle::<Object>::PatchValue_Tagged_Object(
                &raw mut self_reference,
                Tagged_Object::new_TaggedImpl_1_usize(raw_istream.base.base),
            );
        }
        // Likewise, any references to the basic block counters marker need to be
        // updated to point to the newly-allocated counters array.
        if !on_heap_profiler_data.is_null() {
            BuiltinsConstantsTableBuilder::PatchBasicBlockCountersReference(
                Isolate::builtins_constants_table_builder((*this).isolate_),
                internal_handle_T_Isolate_ptr_72_3c72b::<ByteArray>(
                    OnHeapBasicBlockProfilerData::counts(
                        on_heap_profiler_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    (*this).isolate_,
                ),
            );
        }
        InstructionStream::Finalize(
            istream.internal_op_arrow_const_e867b().op_arrow(),
            code.internal_op_deref_const_a21ff(),
            reloc_info.internal_op_deref_const_6bcd5(),
            *(*this).code_desc_,
            Isolate::heap((*this).isolate_),
        );
        // TODO(leszeks): Remove stack_slots_, it's already in the instruction stream.
        MaybeHandle::<Code>::new_T_39::<Code>(code)
    }

    /// Return an allocation suitable for InstructionStreams but without writing
    /// the map.
    pub unsafe fn AllocateUninitializedInstructionStream(
        this: *mut Self,
        retry_allocation_or_fail: bool,
    ) -> Tagged_HeapObject {
        let heap = LocalIsolate::heap((*this).local_isolate_);
        let mut result = Tagged_HeapObject::new();
        let object_size = InstructionStream::SizeFor(CodeDesc::body_size((*this).code_desc_));
        if retry_allocation_or_fail {
            // Only allowed to do `retry_allocation_or_fail` from the main thread.
            // TODO(leszeks): Remove the retrying allocation, always use TryBuild in
            // the code builder.
            result = HeapAllocator::AllocateRawWith::<1>(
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
        result = LocalHeap::AllocateRawWith::<0>(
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

    /// Like Build, builds a new code object. May return an empty handle if the
    /// allocation fails.
    pub unsafe fn TryBuild(this: *mut Self) -> MaybeHandle<Code> { Self::BuildInternal(this, false) }

    /// Builds a new code object (fully initialized). All header fields of the
    /// associated InstructionStream are immutable and the InstructionStream
    /// object is write protected.
    pub unsafe fn Build(this: *mut Self) -> Handle<Code> { Self::BuildInternal(this, true).ToHandleChecked() }
}

impl Factory {
    /// ------
    /// Customization points for FactoryBase
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            size,
            allocation,
            allocation_origin::kRuntime,
            alignment,
            hint,
        )
    }

    /// Creates a heap object based on the map. The fields of the heap object are
    /// not initialized, it's the responsibility of the caller to do that.
    pub unsafe fn New(this: *mut Self, map: DirectHandle<Map>, allocation: AllocationType) -> Tagged_HeapObject {
        let size = Map::instance_size(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let result = HeapAllocator::AllocateRawWith::<1>(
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
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            write_barrier_mode,
        );
        result
    }

    /// Allocate a block of memory of the given AllocationType (filled with a
    /// filler). Used as a fall-back for generated code when the space is full.
    pub unsafe fn NewFillerObject(
        this: *mut Self,
        size: i32,
        alignment: AllocationAlignment,
        allocation: AllocationType,
        origin: AllocationOrigin,
    ) -> DirectHandle<HeapObject> {
        let heap = Isolate::heap(Self::isolate(this));
        let result = HeapAllocator::AllocateRawWith::<1>(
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
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(allocation),
        );
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result, allocation));
        DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(result, Self::isolate(this))
    }

    /// Create a new PrototypeInfo struct.
    pub unsafe fn NewPrototypeInfo(this: *mut Self) -> DirectHandle<PrototypeInfo> {
        FactoryBase::<Self>::New_PrototypeInfo_1(this as *mut FactoryBase<Self>)
    }

    pub unsafe fn NewPrototypeSharedClosureInfo(
        this: *mut Self,
        mut object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
        mut context: DirectHandle<Context>,
        mut feedback_array: DirectHandle<ClosureFeedbackCellArray>,
    ) -> DirectHandle<PrototypeSharedClosureInfo> {
        FactoryBase::<Self>::New_9498(
            this as *mut FactoryBase<Self>,
            &raw mut object_boilerplate_description,
            &raw mut feedback_array,
            &raw mut context,
        )
    }

    /// Create a new EnumCache struct.
    pub unsafe fn NewEnumCache(
        this: *mut Self,
        mut keys: DirectHandle<FixedArray>,
        mut indices: DirectHandle<FixedArray>,
        allocation: AllocationType,
    ) -> DirectHandle<EnumCache> {
        FactoryBase::<Self>::New_EnumCache_a3ab(
            this as *mut FactoryBase<Self>,
            allocation,
            &raw mut keys,
            &raw mut indices,
        )
    }

    /// Create a new Tuple2 struct.
    pub unsafe fn NewTuple2(
        this: *mut Self,
        mut value1: DirectHandle<Object>,
        mut value2: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> DirectHandle<Tuple2> {
        FactoryBase::<Self>::New_Tuple2_c12e(
            this as *mut FactoryBase<Self>,
            allocation,
            &raw mut value1,
            &raw mut value2,
        )
    }

    pub unsafe fn NewTuple2_RelaxedStoreTag(
        this: *mut Self,
        mut value1: DirectHandle<Object>,
        mut value2: DirectHandle<Object>,
        mut tag: RelaxedStoreTag,
        allocation: AllocationType,
    ) -> DirectHandle<Tuple2> {
        FactoryBase::<Self>::New_Tuple2_a731(
            this as *mut FactoryBase<Self>,
            allocation,
            &raw mut value1,
            &raw mut value2,
            &raw mut tag,
        )
    }

    pub unsafe fn NewForInEnumeratorHolder(
        this: *mut Self,
        mut enum_cache_map: DirectHandle<Map>,
        mut named_keys: DirectHandle<FixedArray>,
        mut elements_length: Tagged_Smi,
        mut cache_length: Tagged_Smi,
        allocation: AllocationType,
    ) -> DirectHandle<ForInEnumeratorHolder> {
        FactoryBase::<Self>::New_4b22(
            this as *mut FactoryBase<Self>,
            allocation,
            &raw mut enum_cache_map,
            &raw mut named_keys,
            &raw mut elements_length,
            &raw mut cache_length,
        )
    }

    pub unsafe fn NewHole(this: *mut Self) -> DirectHandle<Hole> { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// Allocates a property array initialized with undefined values.
    pub unsafe fn NewPropertyArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle<PropertyArray> {
        if length == 0 {
            return DirectHandle::<PropertyArray>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_empty_property_array_3d890(this as *mut FactoryBase<Self>),
            );
        }
        let result = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            length,
            allocation,
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::internal_property_array_map_d84ab(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff(),
            SKIP_WRITE_BARRIER,
        );
        let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyArray>(
            result,
            SourceLocation::CurrentIfDebug(),
        );
        PropertyArray::initialize_length(array.op_arrow(), length);
        MemsetTagged_T::<CompressedObjectSlot>(
            PropertyArray::data_start(array.op_arrow()).base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            length as usize,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<PropertyArray>(array, Self::isolate(this))
    }

    /// Tries allocating a fixed array initialized with undefined values.
    /// In case of an allocation failure (OOM) an empty handle is returned.
    /// The caller has to manually signal an
    /// v8::internal::Heap::FatalProcessOutOfMemory typically by calling
    /// NewFixedArray as a fallback.
    pub unsafe fn TryNewFixedArray(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> MaybeHandle<FixedArray> {
        if length == 0 {
            return MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>),
            );
        }
        let size = TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(length as i32);
        let heap = Isolate::heap(Self::isolate(this));
        let allocation = Heap::AllocateRaw(heap, size, allocation_type, allocation_origin::kRuntime, kTaggedAligned);
        let mut result = Tagged_HeapObject::new();
        if !allocation.To_HeapObject(&raw mut result) {
            return MaybeHandle::<FixedArray>::new();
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
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::internal_fixed_array_map_3c2a8(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff(),
            SKIP_WRITE_BARRIER,
        );
        let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
            result,
            SourceLocation::CurrentIfDebug(),
        );
        FixedArrayBase::set_length(array.op_arrow() as *mut FixedArrayBase, length);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_FixedArray_Object::internal_RawFieldOfFirstElement_const_04709(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            length as usize,
        );
        MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
            array,
            Self::isolate(this),
        ))
    }

    /// Allocates a feedback vector whose slots are initialized with undefined
    /// values.
    pub unsafe fn NewFeedbackVector(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        closure_feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
        parent_feedback_cell: DirectHandle<FeedbackCell>,
    ) -> Handle<FeedbackVector> {
        let length = FeedbackMetadata::slot_count(
            SharedFunctionInfo::feedback_metadata(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
        );
        let size = FeedbackVector::SizeFor(length);
        let mut witness = rt::room!(AllocationWitness);
        FactoryBase::<Self>::internal_AllocateWithWitness_i32_AllocationType_AllocationAlignment_Allocati_38c26(
            &raw mut witness,
            this as *mut FactoryBase<Self>,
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
            shared.internal_op_deref_const_6bcd5(),
            closure_feedback_cell_array.internal_op_deref_const_6bcd5(),
            parent_feedback_cell.internal_op_deref_const_6bcd5(),
        );
        handle_87::<FeedbackVector>(p_1, Self::isolate(this))
    }

    /// Allocates a clean embedder data array with given capacity.
    pub unsafe fn NewEmbedderDataArray(this: *mut Self, length: i32) -> DirectHandle<EmbedderDataArray> {
        let size = EmbedderDataArray::SizeFor(length);
        let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<EmbedderDataArray>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation_type::kYoung, FactoryBase::<Self>::internal_embedder_data_array_map_69fbd(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        EmbedderDataArray::set_length(array.op_arrow(), length);
        if length > 0 {
            for i in 0..length {
                // TODO(v8): consider initializing embedded data array with Smi::zero().
                EmbedderDataSlot::Initialize(
                    &mut EmbedderDataSlot::new_Tagged_EmbedderDataArray(array, i),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                );
            }
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<EmbedderDataArray>(array, Self::isolate(this))
    }

    pub unsafe fn NewTurboshaftWord32RangeType(
        this: *mut Self,
        from: u32,
        to: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord32RangeType> {
        let result = Handle::<TurboshaftWord32RangeType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurboshaftWord32RangeType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurboshaftWord32RangeType>() as i32, allocation, FactoryBase::<Self>::internal_turboshaft_word32range_type_map_0d907(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurboshaftWord32RangeType::set_from(result.internal_op_arrow_const_e867b().op_arrow(), from);
        TurboshaftWord32RangeType::set_to(result.internal_op_arrow_const_e867b().op_arrow(), to);
        result
    }

    pub unsafe fn NewTurboshaftWord32SetType(
        this: *mut Self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord32SetType> {
        let result = Handle::<TurboshaftWord32SetType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurboshaftWord32SetType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, TurboshaftWord32SetType::SizeFor(set_size as i32), allocation, FactoryBase::<Self>::internal_turboshaft_word32set_type_map_f4525(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurboshaftWord32SetType::set_set_size(result.internal_op_arrow_const_e867b().op_arrow(), set_size);
        result
    }

    pub unsafe fn NewTurboshaftWord64RangeType(
        this: *mut Self,
        from_high: u32,
        from_low: u32,
        to_high: u32,
        to_low: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord64RangeType> {
        let result = Handle::<TurboshaftWord64RangeType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurboshaftWord64RangeType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurboshaftWord64RangeType>() as i32, allocation, FactoryBase::<Self>::internal_turboshaft_word64range_type_map_503a4(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurboshaftWord64RangeType::set_from_high(result.internal_op_arrow_const_e867b().op_arrow(), from_high);
        TurboshaftWord64RangeType::set_from_low(result.internal_op_arrow_const_e867b().op_arrow(), from_low);
        TurboshaftWord64RangeType::set_to_high(result.internal_op_arrow_const_e867b().op_arrow(), to_high);
        TurboshaftWord64RangeType::set_to_low(result.internal_op_arrow_const_e867b().op_arrow(), to_low);
        result
    }

    pub unsafe fn NewTurboshaftWord64SetType(
        this: *mut Self,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftWord64SetType> {
        let result = Handle::<TurboshaftWord64SetType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurboshaftWord64SetType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, TurboshaftWord64SetType::SizeFor(set_size as i32), allocation, FactoryBase::<Self>::internal_turboshaft_word64set_type_map_e0b10(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurboshaftWord64SetType::set_set_size(result.internal_op_arrow_const_e867b().op_arrow(), set_size);
        result
    }

    pub unsafe fn NewTurboshaftFloat64RangeType(
        this: *mut Self,
        special_values: u32,
        padding: u32,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle<TurboshaftFloat64RangeType> {
        let result = Handle::<TurboshaftFloat64RangeType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurboshaftFloat64RangeType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurboshaftFloat64RangeType>() as i32, allocation, FactoryBase::<Self>::internal_turboshaft_float64range_type_map_1345b(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurboshaftFloat64Type::set_special_values(
            result.internal_op_arrow_const_e867b().op_arrow() as *mut TurboshaftFloat64Type,
            TurboshaftFloatSpecialValues::new(special_values),
        );
        TurboshaftFloat64RangeType::set_min(result.internal_op_arrow_const_e867b().op_arrow(), min);
        TurboshaftFloat64RangeType::set_max(result.internal_op_arrow_const_e867b().op_arrow(), max);
        result
    }

    pub unsafe fn NewTurboshaftFloat64SetType(
        this: *mut Self,
        special_values: u32,
        set_size: u32,
        allocation: AllocationType,
    ) -> Handle<TurboshaftFloat64SetType> {
        let result = Handle::<TurboshaftFloat64SetType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurboshaftFloat64SetType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, TurboshaftFloat64SetType::SizeFor(set_size as i32), allocation, FactoryBase::<Self>::internal_turboshaft_float64set_type_map_d68e6(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurboshaftFloat64Type::set_special_values(
            result.internal_op_arrow_const_e867b().op_arrow() as *mut TurboshaftFloat64Type,
            TurboshaftFloatSpecialValues::new(special_values),
        );
        TurboshaftFloat64SetType::set_set_size(result.internal_op_arrow_const_e867b().op_arrow(), set_size);
        result
    }

    pub unsafe fn NewTurbofanBitsetType(
        this: *mut Self,
        bitset_low: u32,
        bitset_high: u32,
        allocation: AllocationType,
    ) -> Handle<TurbofanBitsetType> {
        let result = Handle::<TurbofanBitsetType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurbofanBitsetType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurbofanBitsetType>() as i32, allocation, FactoryBase::<Self>::internal_turbofan_bitset_type_map_b1871(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurbofanBitsetType::set_bitset_low(
            result.internal_op_arrow_const_e867b().op_arrow(),
            TurbofanTypeLowBits::new(bitset_low),
        );
        TurbofanBitsetType::set_bitset_high(
            result.internal_op_arrow_const_e867b().op_arrow(),
            TurbofanTypeHighBits::new(bitset_high),
        );
        result
    }

    pub unsafe fn NewTurbofanUnionType(
        this: *mut Self,
        type1: DirectHandle<TurbofanType>,
        type2: DirectHandle<TurbofanType>,
        allocation: AllocationType,
    ) -> Handle<TurbofanUnionType> {
        let result = Handle::<TurbofanUnionType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurbofanUnionType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurbofanUnionType>() as i32, allocation, FactoryBase::<Self>::internal_turbofan_union_type_map_84bde(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurbofanUnionType::set_type1(
            result.internal_op_arrow_const_e867b().op_arrow(),
            type1.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        TurbofanUnionType::set_type2(
            result.internal_op_arrow_const_e867b().op_arrow(),
            type2.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn NewTurbofanRangeType(
        this: *mut Self,
        min: f64,
        max: f64,
        allocation: AllocationType,
    ) -> Handle<TurbofanRangeType> {
        let result = Handle::<TurbofanRangeType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurbofanRangeType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurbofanRangeType>() as i32, allocation, FactoryBase::<Self>::internal_turbofan_range_type_map_83a13(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurbofanRangeType::set_min(result.internal_op_arrow_const_e867b().op_arrow(), min);
        TurbofanRangeType::set_max(result.internal_op_arrow_const_e867b().op_arrow(), max);
        result
    }

    pub unsafe fn NewTurbofanHeapConstantType(
        this: *mut Self,
        constant: DirectHandle<HeapObject>,
        allocation: AllocationType,
    ) -> Handle<TurbofanHeapConstantType> {
        let result = Handle::<TurbofanHeapConstantType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurbofanHeapConstantType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurbofanHeapConstantType>() as i32, allocation, FactoryBase::<Self>::internal_turbofan_heap_constant_type_map_530b8(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurbofanHeapConstantType::set_constant(
            result.internal_op_arrow_const_e867b().op_arrow(),
            constant.internal_op_deref_const_e170f(),
            UPDATE_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn NewTurbofanOtherNumberConstantType(
        this: *mut Self,
        constant: f64,
        allocation: AllocationType,
    ) -> Handle<TurbofanOtherNumberConstantType> {
        let result = Handle::<TurbofanOtherNumberConstantType>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<TurbofanOtherNumberConstantType>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<TurbofanOtherNumberConstantType>() as i32, allocation, FactoryBase::<Self>::internal_turbofan_other_number_constant_type_map_17022(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        TurbofanOtherNumberConstantType::set_constant(result.internal_op_arrow_const_e867b().op_arrow(), constant);
        result
    }

    pub unsafe fn NewOnHeapBasicBlockProfilerData(
        this: *mut Self,
        block_ids: DirectHandle_FixedInt32Array,
        counts: DirectHandle_FixedUInt32Array,
        branches: DirectHandle<PodArray_pair_i32_i32>,
        name: DirectHandle<String_>,
        schedule: DirectHandle<String_>,
        code: DirectHandle<String_>,
        hash: i32,
        allocation: AllocationType,
    ) -> Handle<OnHeapBasicBlockProfilerData> {
        let result = Handle::<OnHeapBasicBlockProfilerData>::internal_new_T_Isolate_ptr_8d6f3(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OnHeapBasicBlockProfilerData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<OnHeapBasicBlockProfilerData>() as i32, allocation, FactoryBase::<Self>::internal_on_heap_basic_block_profiler_data_map_1c374(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug()), Self::isolate(this));
        let mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        OnHeapBasicBlockProfilerData::set_block_ids(
            result.internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<ByteArray, Tagged_HeapObject>::internal_new_T_768_2b277::<
                FixedIntegerArrayBase<i32, ByteArray>,
            >(block_ids.internal_op_deref_const_6bcd5()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_counts(
            result.internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<ByteArray, Tagged_HeapObject>::internal_new_T_768_2b277::<
                FixedIntegerArrayBase<u32, ByteArray>,
            >(counts.internal_op_deref_const_6bcd5()),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_branches(
            result.internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<ByteArray, Tagged_HeapObject>::internal_new_T_768_2b277::<PodArray_pair_i32_i32>(
                branches.internal_op_deref_const_6bcd5(),
            ),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_name(
            result.internal_op_arrow_const_e867b().op_arrow(),
            name.internal_op_deref_const_6bcd5(),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_schedule(
            result.internal_op_arrow_const_e867b().op_arrow(),
            schedule.internal_op_deref_const_6bcd5(),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_code(
            result.internal_op_arrow_const_e867b().op_arrow(),
            code.internal_op_deref_const_6bcd5(),
            mode,
        );
        OnHeapBasicBlockProfilerData::set_hash(result.internal_op_arrow_const_e867b().op_arrow(), Smi::FromInt(hash));
        result
    }

    /// Allocate a new fixed double array with hole values.
    pub unsafe fn NewFixedDoubleArrayWithHoles(this: *mut Self, length: u32) -> DirectHandle<FixedArrayBase> {
        let array = DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                this as *mut FactoryBase<Self>,
                length,
                allocation_type::kYoung,
            ),
        );
        if length > 0 {
            FixedDoubleArray::FillWithHoles(
                internal_Cast_T_SourceLocation_520_cef79::<FixedArrayBase, FixedDoubleArray>(
                    array,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                0,
                length,
            );
        }
        array
    }

    pub unsafe fn AllocateSmallOrderedHashTable_SmallOrderedHashMap(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashMap> {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(SmallOrderedHashTable::kMinCapacity.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::kMaxCapacity);
        let size = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::SizeFor::<
            { SmallOrderedHashMap::kPrefixSize },
            { SmallOrderedHashMap::kEntrySize },
        >(capacity);
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation, map.internal_op_deref_const_6bcd5(), kTaggedAligned, AllocationHint::new());
        let table = Handle::<SmallOrderedHashMap>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
                result,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_Initialize_Isolate_ptr_i32_67921(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn AllocateSmallOrderedHashTable_SmallOrderedHashSet(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(SmallOrderedHashTable::kMinCapacity.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::kMaxCapacity);
        let size = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::SizeFor::<
            { SmallOrderedHashSet::kPrefixSize },
            { SmallOrderedHashSet::kEntrySize },
        >(capacity);
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation, map.internal_op_deref_const_6bcd5(), kTaggedAligned, AllocationHint::new());
        let table = Handle::<SmallOrderedHashSet>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
                result,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_Initialize_Isolate_ptr_i32_ccc2b(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn AllocateSmallOrderedHashTable_SmallOrderedNameDictionary(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(SmallOrderedHashTable::kMinCapacity.max(capacity) as u32) as i32;
        capacity = capacity.min(SmallOrderedHashTable::kMaxCapacity);
        let size = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::SizeFor::<
            { SmallOrderedNameDictionary::kPrefixSize },
            { SmallOrderedNameDictionary::kEntrySize },
        >(capacity);
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation, map.internal_op_deref_const_6bcd5(), kTaggedAligned, AllocationHint::new());
        let table = Handle::<SmallOrderedNameDictionary>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                result,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_Initialize_Isolate_ptr_i32_5eab0(
            table.internal_op_arrow_const_e867b().op_arrow()
                as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            Self::isolate(this),
            capacity,
        );
        table
    }

    pub unsafe fn NewSmallOrderedHashSet(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        Self::AllocateSmallOrderedHashTable_SmallOrderedHashSet(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_small_ordered_hash_set_map_1b22a(this as *mut FactoryBase<Self>),
            ),
            capacity,
            allocation,
        )
    }

    pub unsafe fn NewSmallOrderedHashMap(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashMap> {
        Self::AllocateSmallOrderedHashTable_SmallOrderedHashMap(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_small_ordered_hash_map_map_2a7b5(this as *mut FactoryBase<Self>),
            ),
            capacity,
            allocation,
        )
    }

    pub unsafe fn NewSmallOrderedNameDictionary(
        this: *mut Self,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        let dict = Self::AllocateSmallOrderedHashTable_SmallOrderedNameDictionary(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_small_ordered_name_dictionary_map_8643f(this as *mut FactoryBase<Self>),
            ),
            capacity,
            allocation,
        );
        SmallOrderedNameDictionary::SetHash(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            PropertyArray::kNoHashSentinel,
        );
        dict
    }

    pub unsafe fn NewOrderedHashSet(this: *mut Self) -> Handle<OrderedHashSet> {
        OrderedHashSet::Allocate_Isolate(Self::isolate(this), kInitialCapacity, allocation_type::kYoung)
            .ToHandleChecked()
    }

    pub unsafe fn NewOrderedHashMap(this: *mut Self) -> Handle<OrderedHashMap> {
        OrderedHashMap::Allocate_Isolate(Self::isolate(this), kInitialCapacity, allocation_type::kYoung)
            .ToHandleChecked()
    }

    /// Allocates a NameDictionary with an internal capacity calculated such that
    /// |at_least_space_for| entries can be added without reallocating.
    pub unsafe fn NewNameDictionary(this: *mut Self, at_least_space_for: i32) -> DirectHandle<NameDictionary> {
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(NameDictionary::New_Isolate(
            Self::isolate(this),
            at_least_space_for,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ))
    }

    /// Create a new PropertyDescriptorObject struct.
    pub unsafe fn NewPropertyDescriptorObject(this: *mut Self) -> DirectHandle<PropertyDescriptorObject> {
        FactoryBase::<Self>::New_PropertyDescriptorObject_0(this as *mut FactoryBase<Self>)
    }

    pub unsafe fn CreateCanonicalEmptySwissNameDictionary(this: *mut Self) -> DirectHandle<SwissNameDictionary> {
        // This function is only supposed to be used to create the canonical empty
        // version and should not be used afterwards.
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let empty_meta_table = DirectHandle::<ByteArray>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
                this as *mut FactoryBase<Self>,
                SwissNameDictionary::kMetaTableEnumerationDataStartIndex,
                allocation_type::kReadOnly,
                kTaggedAligned,
            ),
        );
        let map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            roots.swiss_name_dictionary_map(),
        );
        let size = SwissNameDictionary::SizeFor(0) as i32;
        let obj = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation_type::kReadOnly, map, kTaggedAligned, AllocationHint::new());
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SwissNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        SwissNameDictionary::Initialize_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            empty_meta_table.internal_op_deref_const_6bcd5(),
            0,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SwissNameDictionary>(result, Self::isolate(this))
    }

    /// Finds the internalized copy for string in the string table.
    /// If not found, a new string is added to the table and returned.
    /// Internalized strings are created in the old generation (data space).
    pub unsafe fn InternalizeUtf8String(
        this: *mut Self,
        str_: basic_string_view<i8, char_traits_i8>,
    ) -> Handle<String_> {
        let utf8_data = OneByteVector_usize(str_.data(), str_.size());
        rt::local!(decoder, Utf8Decoder);
        Utf8Decoder::ctor(decoder, utf8_data);
        if (*decoder).base.is_ascii() {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Self>::internal_InternalizeString_Vector_const_u8_27337(
                    this as *mut FactoryBase<Self>,
                    utf8_data,
                ),
            );
        }
        if (*decoder).base.is_one_byte() {
            let mut buffer = unique_ptr_u8_array::new_445(rt::operator_new(rt::array_size::<u8>(
                (*decoder).base.utf16_length() as usize,
                0,
            )) as *mut u8);
            let _buffer = rt::guard(&raw mut buffer);
            Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                buffer.get(),
                utf8_data,
            );
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Self>::internal_InternalizeString_Vector_const_u8_27337(
                    this as *mut FactoryBase<Self>,
                    base_Vector_d161b::<u8>::new_T_usize(buffer.get(), (*decoder).base.utf16_length() as usize),
                ),
            );
        }
        let mut buffer = unique_ptr_u16_array::new_445(rt::operator_new(rt::array_size::<u16>(
            (*decoder).base.utf16_length() as usize,
            0,
        )) as *mut u16);
        let _buffer_2 = rt::guard(&raw mut buffer);
        Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            buffer.get(),
            utf8_data,
        );
        Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Self>::internal_InternalizeString_Vector_const_u16_10de3(
                this as *mut FactoryBase<Self>,
                base_Vector_d161b::<u16>::new_T_usize(buffer.get(), (*decoder).base.utf16_length() as usize),
            ),
        )
    }

    pub unsafe fn InternalizeSubString_SeqOneByteString_DirectHandle(
        this: *mut Self,
        string: DirectHandle<SeqOneByteString>,
        from: u32,
        length: u32,
    ) -> Handle<String_> {
        // Callers should handle the empty and one-char case themselves.
        rt::local!(key, SeqSubStringKey<SeqOneByteString>);
        SeqSubStringKey::<SeqOneByteString>::ctor(key, Self::isolate(this), string, from as i32, length as i32);
        Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Self>::InternalizeStringWithKey_SeqOneByteSubStringKey(this as *mut FactoryBase<Self>, key),
        )
    }

    pub unsafe fn InternalizeSubString_SeqOneByteString_Handle(
        this: *mut Self,
        string: Handle<SeqOneByteString>,
        from: u32,
        length: u32,
    ) -> Handle<String_> {
        // Callers should handle the empty and one-char case themselves.
        rt::local!(key, SeqSubStringKey<SeqOneByteString>);
        SeqSubStringKey::<SeqOneByteString>::ctor(
            key,
            Self::isolate(this),
            DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(string),
            from as i32,
            length as i32,
        );
        Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Self>::InternalizeStringWithKey_SeqOneByteSubStringKey(this as *mut FactoryBase<Self>, key),
        )
    }

    pub unsafe fn InternalizeSubString_SeqTwoByteString_DirectHandle(
        this: *mut Self,
        string: DirectHandle<SeqTwoByteString>,
        from: u32,
        length: u32,
    ) -> Handle<String_> {
        // Callers should handle the empty and one-char case themselves.
        rt::local!(key, SeqSubStringKey<SeqTwoByteString>);
        SeqSubStringKey::<SeqTwoByteString>::ctor_DirectHandle_SeqTwoByteString(
            key,
            Self::isolate(this),
            string,
            from as i32,
            length as i32,
        );
        Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Self>::InternalizeStringWithKey_SeqTwoByteSubStringKey(this as *mut FactoryBase<Self>, key),
        )
    }

    pub unsafe fn InternalizeSubString_SeqTwoByteString_Handle(
        this: *mut Self,
        string: Handle<SeqTwoByteString>,
        from: u32,
        length: u32,
    ) -> Handle<String_> {
        // Callers should handle the empty and one-char case themselves.
        rt::local!(key, SeqSubStringKey<SeqTwoByteString>);
        SeqSubStringKey::<SeqTwoByteString>::ctor_DirectHandle_SeqTwoByteString(
            key,
            Self::isolate(this),
            DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(string),
            from as i32,
            length as i32,
        );
        Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Self>::InternalizeStringWithKey_SeqTwoByteSubStringKey(this as *mut FactoryBase<Self>, key),
        )
    }
}

pub unsafe fn ThrowInvalidEncodedStringBytes(isolate: *mut Isolate, message: MessageTemplate) {
    let error_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewWasmRuntimeError(
        Isolate::factory(isolate),
        message,
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        error_obj,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_wasm_uncatchable_symbol_f4265(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        NONE,
    );
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(error_obj.internal_op_deref_const_6bcd5().base.base),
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
    ) -> MaybeHandle<SeqOneByteString> {
        FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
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
    ) -> MaybeHandle<SeqTwoByteString> {
        FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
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
    ) -> MaybeHandle<SeqOneByteString> {
        FactoryBase::<Factory>::internal_NewRawSharedOneByteString_u32_51568(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
        )
    }

    #[inline]
    pub unsafe fn AllocateTwoByteString(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<SeqTwoByteString> {
        FactoryBase::<Factory>::internal_NewRawSharedTwoByteString_u32_b88fb(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
        )
    }
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_8388(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf16_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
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
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_496e(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf16_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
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
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf16_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_0f30(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromTwoByteLittleEndian_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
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
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf16Decoder_5a57(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromTwoByteLittleEndian_Lambda,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    let mut decoder = Wtf16Decoder::new(Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes));
    if decoder.is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if decoder.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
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
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, decoder.utf16_length(), allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Wtf16Decoder::Decode_u8(
            &raw mut decoder,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, decoder.utf16_length(), allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Wtf16Decoder::Decode_u16(
        &raw mut decoder,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromTwoByteLittleEndian_Lambda::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_6caa(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<
                { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
            >(
                decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<{ DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<StrictUtf8Decoder>::Decode_u16_ptr::<
        { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
    >(
        decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_9d15(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<
                { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
            >(
                decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<{ DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<StrictUtf8Decoder>::Decode_u16_ptr::<
        { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
    >(
        decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_7304(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<
                { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
            >(
                decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<{ DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<StrictUtf8Decoder>::Decode_u16_ptr::<
        { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
    >(
        decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_a74c(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<
                { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
            >(
                decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<{ DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<StrictUtf8Decoder>::Decode_u16_ptr::<
        { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
    >(
        decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_976f(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, StrictUtf8Decoder);
    StrictUtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<
                { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
            >(
                decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<StrictUtf8Decoder>::Decode::<{ DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<StrictUtf8Decoder>::Decode_u16_ptr::<
        { DecoderTraits_StrictUtf8Decoder::kAllowIncompleteSequences },
    >(
        decoder as *mut Utf8DecoderBase<StrictUtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_27ac(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_6428(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_f023(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_9adf(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Utf8Decoder_d0fe(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
                decoder as *mut Utf8DecoderBase<Utf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Utf8Decoder>::Decode::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
            decoder as *mut Utf8DecoderBase<Utf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_7d48(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
                decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
            decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Wtf8Decoder>::Decode_u16(
        decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_dc01(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
                decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
            decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Wtf8Decoder>::Decode_u16(
        decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_932::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_bc31(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
                decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
            decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Wtf8Decoder>::Decode_u16(
        decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_dd5c(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
                decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !SharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
            decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !SharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Wtf8Decoder>::Decode_u16(
        decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_968::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
}

pub unsafe fn NewStringFromBytes_Wtf8Decoder_9171(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
    allocation: AllocationType,
    message: MessageTemplate,
) -> MaybeHandle<String_> {
    rt::local!(decoder, Wtf8Decoder);
    Wtf8Decoder::ctor(decoder, Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes));
    if (*decoder).is_invalid() {
        if message != message_template::kNone {
            ThrowInvalidEncodedStringBytes(isolate, message);
        }
        return MaybeHandle::<String_>::new();
    }
    if (*decoder).base.utf16_length() == 0 {
        return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    SynchronizationPointSupport::BlockIfRequested(
        SynchronizationPointSupport::Get(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"NewStringFromBytes".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
    );
    if (*decoder).base.is_one_byte() {
        if (*decoder).base.utf16_length() == 1 {
            // A worker with in-sandbox corruption could be modifying the input
            // data concurrently, causing {Decode()} below to write two bytes now.
            // Appease sanitizers by allocating enough stack space.
            let mut codepoint = rt::room!([u8; 4]);
            Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
                decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
                &raw mut codepoint as *mut u8,
                Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
            );
            return MaybeHandle::<String_>::new_T_39::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    codepoint[0] as u16,
                ),
            );
        }
        // Allocate string.
        let mut result = Handle::<SeqOneByteString>::new();
        if !NonSharedStringPolicy::AllocateOneByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            result.internal_op_deref_const_a21ff().base,
            allocation,
        ));
        Utf8DecoderBase::<Wtf8Decoder>::Decode_u8(
            decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
            SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
            Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
        );
        return MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result);
    }
    // Allocate string.
    let mut result = Handle::<SeqTwoByteString>::new();
    if !NonSharedStringPolicy::AllocateTwoByteString(isolate, (*decoder).base.utf16_length() as u32, allocation)
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
        result.internal_op_deref_const_a21ff().base,
        allocation,
    ));
    Utf8DecoderBase::<Wtf8Decoder>::Decode_u16(
        decoder as *mut Utf8DecoderBase<Wtf8Decoder>,
        SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
        Factory_NewStringFromUtf8_Lambda_992::call(&raw const peek_bytes),
    );
    MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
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
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_6caa(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2a305(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_7304(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_08265(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_976f(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_2c43e(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Utf8Decoder_27ac(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_5d80d(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Utf8Decoder_f023(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_b9d2b(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Utf8Decoder_d0fe(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_355c0(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Wtf8Decoder_7d48(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_ca0de(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Wtf8Decoder_bc31(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_d2b19(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_992,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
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
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_9d15(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_StrictUtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_3a637(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_a74c(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_b44a4(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Utf8Decoder_6428(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Utf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_1386a(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Utf8Decoder_9adf(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_292d9(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Wtf8Decoder_dc01(isolate, peek_bytes, allocation, message)
    }

    #[inline]
    pub unsafe fn local_Build_Wtf8Decoder_Lambda_Isolate_ptr_Lambda_AllocationType_MessageTempla_4b410(
        this: *mut Self,
        isolate: *mut Isolate,
        peek_bytes: Factory_NewStringFromUtf8_Lambda_968,
        allocation: AllocationType,
        message: MessageTemplate,
    ) -> MaybeHandle<String_> {
        NewStringFromBytes_Wtf8Decoder_dd5c(isolate, peek_bytes, allocation, message)
    }
}

pub unsafe fn local_NewStringFromUtf8Variant_Lambda_SharedStringBuilder_Isolate_ptr_Lambda_Utf8Variant_SharedStringBuil_9d891(
    isolate: *mut Isolate,
    peek_bytes: Factory_NewStringFromUtf8_Lambda_932,
    utf8_variant: Utf8Variant,
    mut string_builder: SharedStringBuilder,
    allocation: AllocationType,
) -> MaybeHandle<String_> {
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
) -> MaybeHandle<String_> {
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
) -> MaybeHandle<String_> {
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
) -> MaybeHandle<String_> {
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
) -> MaybeHandle<String_> {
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
pub unsafe fn CopyBytes(ret: *mut UniqueArray<u8, *mut u8>, src: *const i8, length: usize) {
    UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(ret, length);
    let _copy = rt::guard(ret);
    Relaxed_Memcpy(UniqueArray::<u8, *mut u8>::data(ret) as *mut i8, src, length);
    core::mem::forget(_copy);
}

#[inline]
pub unsafe fn CopyCodeUnits(ret: *mut UniqueArray<u16, *mut u16>, src: *const i16, length: usize) {
    UniqueArray::<u16, *mut u16>::base_NewForOverwrite_usize_e4919(ret, length);
    let _copy = rt::guard(ret);
    for i in 0..length {
        let dest = UniqueArray::<u16, *mut u16>::data(ret).add(i) as *mut i16;
        Relaxed_Store_i16(dest, Relaxed_Load_i16(src.add(i)));
    }
    core::mem::forget(_copy);
}

impl Factory {
    pub unsafe fn NewStringFromUtf8_Vector_const_u8_UnicodeConfig_AllocationType(
        this: *mut Self,
        mut string: base_Vector_d161b<u8>,
        mut config: UnicodeConfig,
        allocation: AllocationType,
    ) -> MaybeHandle<String_> {
        if string.size() > kMaxInt as usize {
            // The Utf8Decode can't handle longer inputs, and we couldn't create
            // strings from them anyway.
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut private_copy = UniqueArray::<u8, *mut u8>::base_new_491a7();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray<u8, *mut u8>);
                CopyBytes(t_1.p(), string.data() as *const i8, string.size());
                UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut private_copy, t_1.live());
            }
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
    pub private_copy: *mut UniqueArray<u8, *mut u8>,
    pub string: *mut base_Vector_d161b<u8>,
}

impl Factory_NewStringFromUtf8_Lambda_932 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> base_Vector_d161b<u8> {
        if (*(*this).config).source_shared() {
            return base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                (*this).private_copy,
            ));
        }
        *(*this).string
    }
}

impl Factory {
    /// UTF8 strings are allocated in old space when used for regexp literal
    /// patterns and flags in the parser.
    pub unsafe fn NewStringFromUtf8(
        this: *mut Self,
        str_: basic_string_view<i8, char_traits_i8>,
        allocation: AllocationType,
    ) -> MaybeHandle<String_> {
        Self::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
            this,
            OneByteVector_usize(str_.data(), str_.size()),
            utf8_variant::kLossyUtf8,
            allocation,
        )
    }

    pub unsafe fn NewStringFromUtf8_DirectHandle_WasmArray(
        this: *mut Self,
        mut array: DirectHandle<WasmArray>,
        mut start: u32,
        end: u32,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle<String_> {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let mut length = end.wrapping_sub(start);
        let mut private_copy = UniqueArray::<u8, *mut u8>::base_new_491a7();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray<u8, *mut u8>);
                CopyBytes(
                    t_1.p(),
                    WasmArray::ElementAddress(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), start)
                        as *const i8,
                    length as usize,
                );
                UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut private_copy, t_1.live());
            }
        }
        let peek_bytes = Factory_NewStringFromUtf8_Lambda_968 {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            array: &raw mut array,
            start: &raw mut start,
            length: &raw mut length,
        };
        if config.dest_shared() {
            return MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(local_NewStringFromUtf8Variant_Lambda_SharedStringBuilder_Isolate_ptr_Lambda_Utf8Variant_SharedStringBuil_c49e3(Self::isolate(this), peek_bytes, config.variant(), SharedStringBuilder { _empty: 0 }, allocation_type::kSharedOld));
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(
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
    pub private_copy: *mut UniqueArray<u8, *mut u8>,
    pub array: *mut DirectHandle<WasmArray>,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl Factory_NewStringFromUtf8_Lambda_968 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> base_Vector_d161b<u8> {
        if (*(*this).config).source_shared() {
            return base_Vector_d161b::<u8>::base_new_T_59_166bb(UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(
                (*this).private_copy,
            ));
        }
        let contents =
            WasmArray::ElementAddress((*(*this).array).op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0)
                as *const u8;
        base_Vector_d161b::<u8>::new_T_usize(contents.offset(*(*this).start as isize), *(*this).length as usize)
    }
}

impl Factory {
    pub unsafe fn NewStringFromUtf8_DirectHandle_ByteArray(
        this: *mut Self,
        mut array: DirectHandle<ByteArray>,
        mut start: u32,
        mut end: u32,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle<String_> {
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
    pub array: *mut DirectHandle<ByteArray>,
    pub start: *mut u32,
    pub end: *mut u32,
}

impl Factory_NewStringFromUtf8_Lambda_992 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> base_Vector_d161b<u8> {
        let contents = PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
            (*(*this).array).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_ByteArray_u8,
        ) as *const u8;
        base_Vector_d161b::<u8>::new_T_usize(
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
    pub unsafe fn new(data: base_Vector_d161b<u16>) -> Self {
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
    pub unsafe fn Decode_u8(this: *mut Self, out: *mut u8, data: base_Vector_d161b<u16>) {
        CopyChars_u16_u8(out, data.begin(), (*this).length_ as usize);
    }

    #[inline]
    pub unsafe fn Decode_u16(this: *mut Self, out: *mut u16, data: base_Vector_d161b<u16>) {
        CopyChars_u16_u16(out, data.begin(), (*this).length_ as usize);
    }
}

impl Factory {
    pub unsafe fn NewStringFromUtf16(
        this: *mut Self,
        mut array: DirectHandle<WasmArray>,
        mut start: u32,
        end: u32,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle<String_> {
        // {end - start} can never be more than what the Utf8Decoder can handle.
        let mut length = end.wrapping_sub(start);
        if length > String_::kMaxLength {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut private_copy = UniqueArray::<u16, *mut u16>::base_new_491a7();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray<u16, *mut u16>);
                CopyCodeUnits(
                    t_1.p(),
                    WasmArray::ElementAddress(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), start)
                        as *const i16,
                    length as usize,
                );
                UniqueArray::<u16, *mut u16>::base_op_assign_T_85_a9415(&raw mut private_copy, t_1.live());
            }
        }
        let peek_bytes = Factory_NewStringFromUtf16_Lambda {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            array: &raw mut array,
            start: &raw mut start,
            length: &raw mut length,
        };
        if config.dest_shared() {
            return MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(NewStringFromBytes_Wtf16Decoder_496e(
                Self::isolate(this),
                peek_bytes,
                allocation_type::kSharedOld,
                message_template::kNone,
            ));
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(NewStringFromBytes_Wtf16Decoder_8388(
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
    pub private_copy: *mut UniqueArray<u16, *mut u16>,
    pub array: *mut DirectHandle<WasmArray>,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl Factory_NewStringFromUtf16_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> base_Vector_d161b<u16> {
        if (*(*this).config).source_shared() {
            return base_Vector_d161b::<u16>::base_new_T_59_166bb(
                UniqueArray::<u16, *mut u16>::base_as_span_const_05b4d((*this).private_copy),
            );
        }
        let contents =
            WasmArray::ElementAddress((*(*this).array).op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0)
                as *const u16;
        base_Vector_d161b::<u16>::new_T_usize(contents.offset(*(*this).start as isize), *(*this).length as usize)
    }
}

impl Factory {
    pub unsafe fn WasmStringAddShared(
        this: *mut Self,
        left: DirectHandle<String_>,
        right: DirectHandle<String_>,
    ) -> MaybeDirectHandle<String_> {
        let left_length = String_::length(left.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let right_length = String_::length(right.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if left_length == 0 {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(right);
        }
        if right_length == 0 {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(left);
        }
        let length = left_length.wrapping_add(right_length);
        if length > String_::kMaxLength {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let one_byte_repr =
            String_::IsOneByteRepresentation(left.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                && String_::IsOneByteRepresentation(right.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if one_byte_repr {
            let result = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_NewRawSharedOneByteString_u32_51568(
                    this as *mut FactoryBase<Self>,
                    length,
                )
                .ToHandleChecked(),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.internal_op_deref_const_6bcd5().base,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
            ));
            let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
            let _access_guard = rt::guard(&raw mut access_guard);
            let dest = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            let src = String_::GetDirectStringChars_u8(
                left.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
                &raw const access_guard,
            );
            CopyChars_u8_u8(dest, src, left_length as usize);
            let src = String_::GetDirectStringChars_u8(
                right.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
                &raw const access_guard,
            );
            CopyChars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
            MaybeDirectHandle::<String_>::new_T_259::<SeqOneByteString>(result)
        } else {
            let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_NewRawSharedTwoByteString_u32_b88fb(
                    this as *mut FactoryBase<Self>,
                    length,
                )
                .ToHandleChecked(),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
            let _access_guard_2 = rt::guard(&raw mut access_guard);
            let dest = SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                left.internal_op_deref_const_6bcd5(),
                dest,
                0,
                left_length,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                right.internal_op_deref_const_6bcd5(),
                dest.offset(left_length as isize),
                0,
                right_length,
                &raw const access_guard,
            );
            MaybeDirectHandle::<String_>::new_T_259::<SeqTwoByteString>(result)
        }
    }

    pub unsafe fn NewStringFromTwoByte_u16_ptr(
        this: *mut Self,
        string: *const u16,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<String_> {
        if length == 0 {
            return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
                FactoryBase::<Self>::internal_empty_string_2ea47(this as *mut FactoryBase<Self>),
            );
        }
        if String_::IsOneByte(string, length) {
            if length == 1 {
                return MaybeHandle::<String_>::new_T_39::<String_>(
                    FactoryBase::<Self>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                        this as *mut FactoryBase<Self>,
                        *string.add(0),
                    ),
                );
            }
            let mut result = Handle::<SeqOneByteString>::new();
            if !FactoryBase::<Self>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                this as *mut FactoryBase<Self>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            CopyChars_u16_u8(
                SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
                string,
                length as usize,
            );
            MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result)
        } else {
            let mut result = Handle::<SeqTwoByteString>::new();
            if !FactoryBase::<Self>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                this as *mut FactoryBase<Self>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .internal_To_T_const_80_722a3(&raw mut result)
            {
                return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            CopyChars_u16_u16(
                SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc),
                string,
                length as usize,
            );
            MaybeHandle::<String_>::new_T_39::<SeqTwoByteString>(result)
        }
    }

    pub unsafe fn NewStringFromTwoByte(
        this: *mut Self,
        string: base_Vector_d161b<u16>,
        allocation: AllocationType,
    ) -> MaybeHandle<String_> {
        if string.size() > String_::kMaxLength as usize {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        Self::NewStringFromTwoByte_u16_ptr(this, string.begin(), string.size() as u32, allocation)
    }

    pub unsafe fn NewStringFromTwoByte_ZoneVector_u16_ptr(
        this: *mut Self,
        string: *const ZoneVector<u16>,
        allocation: AllocationType,
    ) -> MaybeDirectHandle<String_> {
        if ZoneVector::<u16>::size(string) > String_::kMaxLength as usize {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::NewStringFromTwoByte_u16_ptr(
            this,
            ZoneVector::<u16>::data_const(string),
            ZoneVector::<u16>::size(string) as u32,
            allocation,
        ))
    }

    /// Usually the two-byte encodings are in the native endianness, but for
    /// WebAssembly linear memory, they are explicitly little-endian.
    pub unsafe fn NewStringFromTwoByteLittleEndian(
        this: *mut Self,
        mut str_: base_Vector_d161b<u16>,
        mut config: UnicodeConfig,
    ) -> MaybeDirectHandle<String_> {
        if str_.size() > String_::kMaxLength as usize {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        let mut private_copy = UniqueArray::<u16, *mut u16>::base_new_491a7();
        let _private_copy = rt::guard(&raw mut private_copy);
        if config.source_shared() {
            {
                rt::temp!(t_1, UniqueArray<u16, *mut u16>);
                CopyCodeUnits(t_1.p(), str_.data() as *const i16, str_.size());
                UniqueArray::<u16, *mut u16>::base_op_assign_T_85_a9415(&raw mut private_copy, t_1.live());
            }
        }
        let peek_bytes = Factory_NewStringFromTwoByteLittleEndian_Lambda {
            config: &raw mut config,
            private_copy: &raw mut private_copy,
            str_: &raw mut str_,
        };
        if config.dest_shared() {
            return MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(NewStringFromBytes_Wtf16Decoder_5a57(
                Self::isolate(this),
                peek_bytes,
                allocation_type::kSharedOld,
                message_template::kNone,
            ));
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(NewStringFromBytes_Wtf16Decoder_0f30(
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
    pub private_copy: *mut UniqueArray<u16, *mut u16>,
    pub str_: *mut base_Vector_d161b<u16>,
}

impl Factory_NewStringFromTwoByteLittleEndian_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> base_Vector_d161b<u16> {
        if (*(*this).config).source_shared() {
            return base_Vector_d161b::<u16>::base_new_T_59_166bb(
                UniqueArray::<u16, *mut u16>::base_as_span_const_05b4d((*this).private_copy),
            );
        }
        *(*this).str_
    }
}

impl Factory {
    /// `known_one_byte_content` indicates that `string`'s content fits in one
    /// byte; the impl then allocates a SeqOneByteString even when `string`'s
    /// representation is two-byte.
    pub unsafe fn NewInternalizedStringImpl(
        this: *mut Self,
        string: DirectHandle<String_>,
        len: i32,
        hash_field: u32,
        known_one_byte_content: bool,
    ) -> DirectHandle<InternalizedString> {
        if known_one_byte_content {
            let result = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_AllocateRawOneByteInternalizedString_i32_u32_cf517(
                    this as *mut FactoryBase<Self>,
                    len,
                    hash_field,
                ),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            String_::WriteToFlat_u8(
                string.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
                0,
                len as u32,
            );
            return internal_Cast_T_SourceLocation_520_cef79::<SeqOneByteString, InternalizedString>(
                result,
                SourceLocation::CurrentIfDebug(),
            );
        }
        let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_AllocateRawTwoByteInternalizedString_i32_u32_02e67(
                this as *mut FactoryBase<Self>,
                len,
                hash_field,
            ),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        String_::WriteToFlat_u16(
            string.internal_op_deref_const_6bcd5(),
            SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
            0,
            len as u32,
        );
        internal_Cast_T_SourceLocation_520_cef79::<SeqTwoByteString, InternalizedString>(
            result,
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Compute the internalization strategy for the input string.
    ///
    /// Old-generation sequential strings can be internalized by mutating their map
    /// and return kInPlace, along with the matching internalized string map for
    /// string stored in internalized_map.
    ///
    /// Internalized strings return kAlreadyTransitioned.
    ///
    /// All other strings are internalized by flattening and copying and return
    /// kCopy. `known_one_byte_content` forces kCopy for two-byte rep strings
    /// whose content fits in one byte, so NewInternalizedStringImpl can
    /// allocate a one-byte internalized copy instead of locking in the wider
    /// representation via an in-place map swap.
    pub unsafe fn ComputeInternalizationStrategyForString(
        this: *mut Self,
        string: DirectHandle<String_>,
        internalized_map: *mut MaybeDirectHandle<Map>,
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
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base) {
            return string_transition_strategy::kCopy;
        }
        // If the string table is shared, we need to copy if the string is not already
        // in the shared heap.
        if FlagValues::shared_string_table.to_bool()
            && !HeapLayout::InAnySharedSpace(string.internal_op_deref_const_6bcd5().base)
        {
            return string_transition_strategy::kCopy;
        }
        // If the string table is not shared and the string is in shared space, we
        // need to copy the string to the local heap.
        if !FlagValues::shared_string_table.to_bool()
            && HeapLayout::InAnySharedSpace(string.internal_op_deref_const_6bcd5().base)
        {
            return string_transition_strategy::kCopy;
        }
        // This method may be called concurrently, so snapshot the map from the input
        // string instead of the calling IsType methods on HeapObject, which would
        // reload the map each time.
        let map = HeapObject::map(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        *internalized_map = FactoryBase::<Self>::internal_GetInPlaceInternalizedStringMap_Tagged_Map_264a9(
            this as *mut FactoryBase<Self>,
            map,
        );
        if !(*internalized_map).is_null() {
            // The map says 2-byte but the caller verified the content fits in one
            // byte; fall back to kCopy so NewInternalizedStringImpl can allocate a
            // one-byte internalized string. Otherwise the in-place map swap would
            // lock the wider representation in for the lifetime of the intern entry.
            if known_one_byte_content && !IsOneByteString(map) {
                *internalized_map = MaybeDirectHandle::<Map>::new();
                return string_transition_strategy::kCopy;
            }
            return string_transition_strategy::kInPlace;
        }
        if IsInternalizedString(map) {
            return string_transition_strategy::kAlreadyTransitioned;
        }
        string_transition_strategy::kCopy
    }

    /// Compute the sharing strategy for the input string.
    ///
    /// Old-generation sequential and thin strings can be shared by mutating their
    /// map and return kInPlace, along with the matching shared string map for the
    /// string stored in shared_map.
    ///
    /// Already-shared strings return kAlreadyTransitioned.
    ///
    /// All other strings are shared by flattening and copying into a sequential
    /// string then sharing that sequential string, and return kCopy.
    pub unsafe fn ComputeSharingStrategyForString(
        this: *mut Self,
        string: DirectHandle<String_>,
        shared_map: *mut MaybeDirectHandle<Map>,
    ) -> StringTransitionStrategy {
        // TODO(pthier): Avoid copying LO-space strings. Update page flags instead.
        if !HeapLayout::InAnySharedSpace(string.internal_op_deref_const_6bcd5().base) {
            return string_transition_strategy::kCopy;
        }
        let instance_type = Map::instance_type(
            HeapObject::map(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        if IsSharedString_InstanceType(instance_type) {
            return string_transition_strategy::kAlreadyTransitioned;
        }
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::new_T_263::<Map>(
                    FactoryBase::<Self>::internal_shared_seq_two_byte_string_map_31194(this as *mut FactoryBase<Self>),
                );
                string_transition_strategy::kInPlace
            }
            instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::new_T_263::<Map>(
                    FactoryBase::<Self>::internal_shared_seq_one_byte_string_map_ba00c(this as *mut FactoryBase<Self>),
                );
                string_transition_strategy::kInPlace
            }
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::new_T_263::<Map>(
                    FactoryBase::<Self>::internal_shared_external_two_byte_string_map_ea7f9(
                        this as *mut FactoryBase<Self>,
                    ),
                );
                string_transition_strategy::kInPlace
            }
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::new_T_263::<Map>(
                    FactoryBase::<Self>::internal_shared_external_one_byte_string_map_da7a1(
                        this as *mut FactoryBase<Self>,
                    ),
                );
                string_transition_strategy::kInPlace
            }
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::new_T_263::<Map>(
                    FactoryBase::<Self>::internal_shared_uncached_external_two_byte_string_map_6a2c4(
                        this as *mut FactoryBase<Self>,
                    ),
                );
                string_transition_strategy::kInPlace
            }
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                *shared_map = MaybeDirectHandle::<Map>::new_T_263::<Map>(
                    FactoryBase::<Self>::internal_shared_uncached_external_one_byte_string_map_c7c62(
                        this as *mut FactoryBase<Self>,
                    ),
                );
                string_transition_strategy::kInPlace
            }
            _ => string_transition_strategy::kCopy,
        }
    }

    /// Create or lookup a single character string made up of a utf16 surrogate
    /// pair.
    pub unsafe fn NewSurrogatePairString(this: *mut Self, lead: u16, trail: u16) -> DirectHandle<String_> {
        let str_ = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Self>,
                2,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let dest = SeqTwoByteString::GetChars(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc);
        *dest.add(0) = lead;
        *dest.add(1) = trail;
        DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(str_)
    }

    /// Same, but always copies (never creates a SlicedString).
    /// {str} must be flat, {length} must be non-zero.
    pub unsafe fn NewCopiedSubstring(
        this: *mut Self,
        str_: DirectHandle<String_>,
        begin: u32,
        length: u32,
    ) -> Handle<String_> {
        let one_byte: bool = {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut flat,
                str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            if String__FlatContent::IsOneByte(&raw const flat) {
                true
            } else {
                String_::IsOneByte(
                    String__FlatContent::ToUC16Vector(&raw const flat).data().offset(begin as isize),
                    length,
                )
            }
        };
        if one_byte {
            let result = FactoryBase::<Self>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                this as *mut FactoryBase<Self>,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let dest = SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc);
            String_::WriteToFlat_u8(str_.internal_op_deref_const_6bcd5(), dest, begin, length);
            Handle::<String_>::new_T_172::<SeqOneByteString>(result)
        } else {
            let result = FactoryBase::<Self>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                this as *mut FactoryBase<Self>,
                length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let dest = SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc);
            String_::WriteToFlat_u16(str_.internal_op_deref_const_6bcd5(), dest, begin, length);
            Handle::<String_>::new_T_172::<SeqTwoByteString>(result)
        }
    }

    /// Same, but allocates a shared string in shared space.
    pub unsafe fn NewCopiedSubstringShared(
        this: *mut Self,
        str_: DirectHandle<String_>,
        begin: u32,
        length: u32,
    ) -> Handle<String_> {
        let one_byte: bool = {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let mut flat = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut flat,
                str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            if String__FlatContent::IsOneByte(&raw const flat) {
                true
            } else {
                String_::IsOneByte(
                    String__FlatContent::ToUC16Vector(&raw const flat).data().offset(begin as isize),
                    length,
                )
            }
        };
        if one_byte {
            let result = FactoryBase::<Self>::internal_NewRawSharedOneByteString_u32_51568(
                this as *mut FactoryBase<Self>,
                length,
            )
            .ToHandleChecked();
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.internal_op_deref_const_a21ff().base,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
            ));
            let dest = SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc);
            String_::WriteToFlat_u8(str_.internal_op_deref_const_6bcd5(), dest, begin, length);
            Handle::<String_>::new_T_172::<SeqOneByteString>(result)
        } else {
            let result = FactoryBase::<Self>::internal_NewRawSharedTwoByteString_u32_b88fb(
                this as *mut FactoryBase<Self>,
                length,
            )
            .ToHandleChecked();
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                result.internal_op_deref_const_a21ff().base,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
            ));
            let dest = SeqTwoByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc);
            String_::WriteToFlat_u16(str_.internal_op_deref_const_6bcd5(), dest, begin, length);
            Handle::<String_>::new_T_172::<SeqTwoByteString>(result)
        }
    }

    /// Create a new string object which holds a proper substring of a string.
    pub unsafe fn NewProperSubString(
        this: *mut Self,
        mut str_: DirectHandle<String_>,
        begin: u32,
        end: u32,
    ) -> Handle<String_> {
        str_ = String_::Flatten_String__DirectHandle(Self::isolate(this), str_, allocation_type::kYoung);
        if begin >= end {
            return Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<Self>::internal_empty_string_2ea47(this as *mut FactoryBase<Self>),
            );
        }
        let length = end.wrapping_sub(begin);
        if length == 1 {
            return FactoryBase::<Self>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                this as *mut FactoryBase<Self>,
                String_::Get(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), begin),
            );
        }
        if length == 2 {
            // Optimization for 2-byte strings often used as keys in a decompression
            // dictionary.  Check whether we already have the string in the string
            // table to prevent creation of many unnecessary strings.
            let c1 = String_::Get(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), begin);
            let c2 = String_::Get(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), begin.wrapping_add(1));
            return FactoryBase::<Self>::internal_MakeOrFindTwoCharacterString_u16_u16_59e64(
                this as *mut FactoryBase<Self>,
                c1,
                c2,
            );
        }
        if !FlagValues::string_slices.to_bool() || length < SlicedString::kMinLength {
            return Self::NewCopiedSubstring(this, str_, begin, length);
        }
        let mut offset = begin as i32;
        if IsSlicedString_Tagged_HeapObject(str_.internal_op_deref_const_6bcd5().base) {
            let slice = internal_Cast_T_SourceLocation_520_cef79::<String_, SlicedString>(
                str_,
                SourceLocation::CurrentIfDebug(),
            );
            str_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                SlicedString::parent(slice.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                Self::isolate(this),
            );
            offset =
                offset.wrapping_add(SlicedString::offset(slice.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
        }
        if IsThinString_Tagged_HeapObject(str_.internal_op_deref_const_6bcd5().base) {
            let thin =
                internal_Cast_T_SourceLocation_520_cef79::<String_, ThinString>(str_, SourceLocation::CurrentIfDebug());
            str_ = DirectHandle::<String_>::new_T_669::<InternalizedString>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    ThinString::actual(thin.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    Self::isolate(this),
                ),
            );
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            if String_::IsOneByteRepresentation(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                FactoryBase::<Self>::internal_sliced_one_byte_string_map_ee55a(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::internal_sliced_two_byte_string_map_0659c(this as *mut FactoryBase<Self>)
            },
        );
        let slice = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SlicedString>(
            Self::New(this, map, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        Name::set_raw_hash_field(slice.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
        String_::set_length(slice.op_arrow() as *mut String_, length);
        SlicedString::set_parent(slice.op_arrow(), str_.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        SlicedString::set_offset(slice.op_arrow(), offset);
        Handle::<String_>::new_T_172::<SlicedString>(internal_handle_T_Isolate_ptr_72_3c72b::<SlicedString>(
            slice,
            Self::isolate(this),
        ))
    }

    /// Creates a new external String object.  There are two String encodings
    /// in the system: one-byte and two-byte.  Unlike other String types, it does
    /// not make sense to have a UTF-8 factory function for external strings,
    /// because we cannot change the underlying buffer.  Note that these strings
    /// are backed by a string resource that resides outside the V8 heap.
    pub unsafe fn NewExternalStringFromOneByte(
        this: *mut Self,
        resource: *mut String__ExternalOneByteStringResource,
    ) -> MaybeHandle<String_> {
        let length: usize =
            ((**(resource as *const *const String__ExternalOneByteStringResource_vtable)).length)(resource);
        if length > String_::kMaxLength as usize {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        if length == 0 {
            return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
                FactoryBase::<Self>::internal_empty_string_2ea47(this as *mut FactoryBase<Self>),
            );
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            if ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                resource as *const String__ExternalStringResourceBase,
            ) {
                FactoryBase::<Self>::internal_external_one_byte_string_map_aab7b(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::internal_uncached_external_one_byte_string_map_59fbe(
                    this as *mut FactoryBase<Self>,
                )
            },
        );
        let wrapper = ExternalStringResourceWrapper::New(Self::isolate(this));
        let external_string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalOneByteString>(
            Self::New(this, map, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        ExternalString::InitPointerTableFields(external_string.op_arrow() as *mut ExternalString, Self::isolate(this));
        String_::set_length(external_string.op_arrow() as *mut String_, length as u32);
        Name::set_raw_hash_field(external_string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(
            external_string.op_arrow() as *mut ExternalString,
            Self::isolate(this),
            wrapper,
        );
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ExternalOneByteString>(
                external_string,
            ),
        );
        MaybeHandle::<String_>::new_T_39::<String_>(Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ExternalOneByteString>(
                external_string,
            ),
            Self::isolate(this),
        ))
    }

    pub unsafe fn NewExternalStringFromTwoByte(
        this: *mut Self,
        resource: *mut String__ExternalStringResource,
    ) -> MaybeHandle<String_> {
        let length: usize = ((**(resource as *const *const String__ExternalStringResource_vtable)).length)(resource);
        if length > String_::kMaxLength as usize {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Self::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        if length == 0 {
            return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
                FactoryBase::<Self>::internal_empty_string_2ea47(this as *mut FactoryBase<Self>),
            );
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            if ((**(resource as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(
                resource as *const String__ExternalStringResourceBase,
            ) {
                FactoryBase::<Self>::internal_external_two_byte_string_map_906d9(this as *mut FactoryBase<Self>)
            } else {
                FactoryBase::<Self>::internal_uncached_external_two_byte_string_map_c1dc8(
                    this as *mut FactoryBase<Self>,
                )
            },
        );
        let wrapper = ExternalStringResourceWrapper::New(Self::isolate(this));
        let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalTwoByteString>(
            Self::New(this, map, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        ExternalString::InitPointerTableFields(string.op_arrow() as *mut ExternalString, Self::isolate(this));
        String_::set_length(string.op_arrow() as *mut String_, length as u32);
        Name::set_raw_hash_field(string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
        ExternalStringResourceWrapper::SetResource(wrapper, resource as *mut String__ExternalStringResourceBase);
        ExternalString::SetResourceWrapper(string.op_arrow() as *mut ExternalString, Self::isolate(this), wrapper);
        Heap::RegisterExternalString(
            Isolate::heap(Self::isolate(this)),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ExternalTwoByteString>(
                string,
            ),
        );
        MaybeHandle::<String_>::new_T_39::<ExternalTwoByteString>(
            Handle::<ExternalTwoByteString>::internal_new_T_Isolate_ptr_8d6f3(string, Self::isolate(this)),
        )
    }

    pub unsafe fn NewJSStringIterator(this: *mut Self, string: Handle<String_>) -> DirectHandle<JSStringIterator> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::initial_string_iterator_map(
                Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
            Self::isolate(this),
        );
        let flat_string = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
            Self::isolate(this),
            string,
            allocation_type::kYoung,
        ));
        let iterator =
            DirectHandle::<JSStringIterator>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSStringIterator,
            >(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        let raw = iterator.internal_op_deref_const_6bcd5();
        JSStringIterator::set_string(raw.op_arrow(), flat_string.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        JSStringIterator::set_index(raw.op_arrow(), 0);
        iterator
    }

    pub unsafe fn NewSymbolInternal(
        this: *mut Self,
        kind: PrivateSymbolKind,
        allocation: AllocationType,
    ) -> internal_Tagged_c3d49<Symbol, Tagged_HeapObject> {
        // Statically ensure that it is safe to allocate symbols in paged spaces.
        let symbol = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Symbol>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<Symbol>() as i32, allocation, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).symbol_map()), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        // Generate a random hash value.
        let hash = Isolate::GenerateIdentityHash(Self::isolate(this), BitField_u32_2_30::base_kMax_dfe65);
        Name::set_raw_hash_field(
            symbol.op_arrow() as *mut Name,
            Name::CreateHashFieldValue(hash as u32, name_hash_field_type::kHash),
        );
        if ReadOnlyHeap::roots_init_complete(Isolate::read_only_heap(Self::isolate(this))) {
            Symbol::set_description(
                symbol.op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_75701::<Undefined>(
                    Self::read_only_roots(this).undefined_value(),
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            // Can't use setter during bootstrapping as its typecheck tries to access
            // the roots table before it is initialized.
            TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
                &raw mut (*symbol.op_arrow()).description_,
                symbol.op_deref() as *mut HeapObject,
                Tagged_Union_String__Undefined::internal_new_T_674_75701::<Undefined>(
                    Self::read_only_roots(this).undefined_value(),
                ),
                SKIP_WRITE_BARRIER,
            );
        }
        Symbol::set_flags(symbol.op_arrow(), Symbol_Flags::new(0));
        Symbol::set_private_symbol_kind(symbol.op_arrow(), kind);
        symbol
    }

    /// Create a symbol in old or read-only space.
    pub unsafe fn NewSymbol(this: *mut Self, allocation: AllocationType) -> Handle<Symbol> {
        internal_handle_T_Isolate_ptr_72_3c72b::<Symbol>(
            Self::NewSymbolInternal(this, private_symbol_kind::kPublic, allocation),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewPrivateSymbol(this: *mut Self, allocation: AllocationType) -> Handle<Symbol> {
        let symbol = Self::NewSymbolInternal(this, private_symbol_kind::kInternal, allocation);
        internal_handle_T_Isolate_ptr_72_3c72b::<Symbol>(symbol, Self::isolate(this))
    }

    pub unsafe fn NewPrivateNameSymbol(this: *mut Self, name: DirectHandle<String_>) -> DirectHandle<Symbol> {
        let symbol = Self::NewSymbolInternal(this, private_symbol_kind::kFieldName, allocation_type::kOld);
        Symbol::set_description(
            symbol.op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(name.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Symbol>(symbol, Self::isolate(this))
    }

    pub unsafe fn NewPrivateBrandSymbol(this: *mut Self, name: DirectHandle<String_>) -> DirectHandle<Symbol> {
        let symbol = Self::NewSymbolInternal(this, private_symbol_kind::kBrand, allocation_type::kOld);
        Symbol::set_description(
            symbol.op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(name.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Symbol>(symbol, Self::isolate(this))
    }

    /// Allocates new context with given map, sets length and initializes the
    /// after-header part with uninitialized values and leaves the context header
    /// uninitialized.
    pub unsafe fn NewContextInternal(
        this: *mut Self,
        map: DirectHandle<Map>,
        size: i32,
        variadic_part_length: i32,
        allocation: AllocationType,
    ) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            size,
            allocation,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let context = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Context>(
            result,
            SourceLocation::CurrentIfDebug(),
        );
        Context::set_length(context.op_arrow(), variadic_part_length);
        if size > Context::kTodoHeaderSize {
            let start = HeapObject::RawField(context.op_arrow() as *const HeapObject, Context::kTodoHeaderSize);
            let end = HeapObject::RawField(context.op_arrow() as *const HeapObject, size);
            let slot_count = end.base.op_sub_T::<{ internal_kSlotDataSize_4d82c }>(start.base);
            MemsetTagged_T::<CompressedObjectSlot>(
                start.base,
                Tagged_MaybeObject::internal_new_T_674_e6ea9::<Undefined>(
                    FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                        .internal_op_deref_const_a21ff(),
                ),
                slot_count,
            );
        }
        context
    }

    /// Create a global (but otherwise uninitialized) context.
    /// Creates new maps and new native context and wires them up.
    ///
    /// +-+------------->|NativeContext|
    /// | |                    |
    /// | |                   map
    /// | |                    v
    /// | |              |context_map| <Map(NATIVE_CONTEXT_TYPE)>
    /// | |                  |   |
    /// | +--native_context--+  map
    /// |                        v
    /// |   +------->|contextful_meta_map| <Map(MAP_TYPE)>
    /// |   |             |      |
    /// |   +-----map-----+      |
    /// |                        |
    /// +-----native_context-----+
    ///
    pub unsafe fn NewNativeContext(this: *mut Self) -> Handle<NativeContext> {
        // All maps that belong to this new native context will have this meta map.
        // The native context does not exist yet, so create the map as contextless
        // for now.
        let contextful_meta_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::NewContextlessMap(
            this,
            instance_types::MAP_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        HeapObject::set_map(
            contextful_meta_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            Self::isolate(this),
            contextful_meta_map.internal_op_deref_const_6bcd5(),
        );
        let context_map = Self::NewMapWithMetaMap(
            this,
            contextful_meta_map,
            instance_types::NATIVE_CONTEXT_TYPE,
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
                    DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_meta_map_46546(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Self>,
                    )),
                    contextful_meta_map,
                    c"contextful meta map".as_ptr(),
                    DirectHandle::<HeapObject>::new(),
                );
            }
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    c"NewNativeContext".as_ptr(),
                    DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_meta_map_46546(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Self>,
                    )),
                    context_map,
                    c"native context map".as_ptr(),
                    DirectHandle::<HeapObject>::new(),
                );
            }
        }
        let context = internal_Cast_T_SourceLocation_520_d1ea1::<Context, NativeContext>(
            Self::NewContextInternal(
                this,
                context_map,
                NativeContext::kSize as i32,
                Context::NATIVE_CONTEXT_SLOTS as i32,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Map::set_native_context(
            contextful_meta_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            context,
            UPDATE_WRITE_BARRIER,
        );
        Map::set_native_context(
            context_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            context,
            UPDATE_WRITE_BARRIER,
        );
        Context::set_meta_map(context.op_arrow() as *mut Context, contextful_meta_map.internal_op_deref_const_6bcd5());
        Context::set_scope_info(
            context.op_arrow() as *mut Context,
            FactoryBase::<Self>::internal_native_scope_info_cb281(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_previous(
            context.op_arrow() as *mut Context,
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(
            context.op_arrow() as *mut Context,
            FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff()
                .base,
            UPDATE_WRITE_BARRIER,
        );
        Context::set_errors_thrown(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_is_wasm_js_installed(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_is_wasm_jspi_installed(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_math_random_index(context.op_arrow() as *mut Context, Smi::zero());
        Context::set_serialized_objects(
            context.op_arrow() as *mut Context,
            FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff()
                .base,
        );
        NativeContext::init_microtask_queue(
            context.op_arrow(),
            IsolateForPointerCompression::new_Isolate(Self::isolate(this)),
            std::ptr::null_mut::<MicrotaskQueue>(),
        );
        Context::set_retained_maps(
            context.op_arrow() as *mut Context,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Self>::internal_empty_weak_array_list_ac521(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<NativeContext>(context, Self::isolate(this))
    }

    /// Create a script context.
    pub unsafe fn NewScriptContext(
        this: *mut Self,
        outer: DirectHandle<NativeContext>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let variadic_part_length =
            ScopeInfo::ContextLength(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let context = Self::NewContextInternal(
            this,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                Context::script_context_map(
                    outer.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
                Self::isolate(this),
            ),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kOld,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        Context::set_previous(
            context.op_arrow(),
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                outer.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(context, Self::isolate(this))
    }

    /// Create an empty script context table.
    pub unsafe fn NewScriptContextTable(this: *mut Self) -> Handle<ScriptContextTable> {
        ScriptContextTable::New(
            Self::isolate(this),
            Factory_NewScriptContextTable_kInitialCapacity,
            allocation_type::kYoung,
        )
    }
}

pub const Factory_NewScriptContextTable_kInitialCapacity: u32 = 0;

impl Factory {
    /// Create a module context.
    pub unsafe fn NewModuleContext(
        this: *mut Self,
        module: DirectHandle<SourceTextModule>,
        outer: DirectHandle<NativeContext>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        // TODO(v8:13567): Const tracking let in module contexts.
        let variadic_part_length =
            ScopeInfo::ContextLength(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let context = Self::NewContextInternal(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::module_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kOld,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        Context::set_previous(
            context.op_arrow(),
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                outer.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_extension(context.op_arrow(), module.internal_op_deref_const_6bcd5().base, UPDATE_WRITE_BARRIER);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(context, Self::isolate(this))
    }

    /// Create a function or eval context.
    pub unsafe fn NewFunctionContext(
        this: *mut Self,
        outer: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let map: DirectHandle<Map> =
            match ScopeInfo::scope_type(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                EVAL_SCOPE => {
                    DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::eval_context_map(Self::isolate(this)))
                }
                FUNCTION_SCOPE => {
                    DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_context_map(Self::isolate(this)))
                }
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            };
        let variadic_part_length =
            ScopeInfo::ContextLength(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let context = Self::NewContextInternal(
            this,
            map,
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), outer.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(context, Self::isolate(this))
    }

    /// Create a catch context.
    pub unsafe fn NewCatchContext(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        thrown_object: DirectHandle<Object>,
    ) -> DirectHandle<Context> {
        // TODO(ishell): Take the details from CatchContext class.
        let variadic_part_length = Context::MIN_CONTEXT_SLOTS as i32 + 1;
        let context = Self::NewContextInternal(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::catch_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::SetNoCell(
            context.op_arrow(),
            Context::THROWN_OBJECT_INDEX as i32,
            thrown_object.internal_op_deref_const_1a7e3(),
            SKIP_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(context, Self::isolate(this))
    }

    pub unsafe fn NewDebugEvaluateContext(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        extension: DirectHandle<JSReceiver>,
        wrapped: DirectHandle<Context>,
    ) -> Handle<Context> {
        let ext: DirectHandle<HeapObject> = if extension.is_null() {
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Undefined,
                HeapObject,
            >(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>),
                SourceLocation::CurrentIfDebug(),
            ))
        } else {
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, HeapObject>(
                extension,
                SourceLocation::CurrentIfDebug(),
            )
        };
        // TODO(ishell): Take the details from DebugEvaluateContextContext class.
        let variadic_part_length = Context::MIN_CONTEXT_EXTENDED_SLOTS as i32 + 1;
        let context = Self::NewContextInternal(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::debug_evaluate_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::set_extension(context.op_arrow(), ext.internal_op_deref_const_e170f(), SKIP_WRITE_BARRIER);
        if !wrapped.is_null() {
            Context::SetNoCell(
                context.op_arrow(),
                Context::WRAPPED_CONTEXT_INDEX as i32,
                Tagged_Object::new_TaggedImpl_1_usize(wrapped.internal_op_deref_const_6bcd5().base.base),
                SKIP_WRITE_BARRIER,
            );
        }
        internal_handle_T_Isolate_ptr_72_3c72b::<Context>(context, Self::isolate(this))
    }

    /// Create a 'with' context.
    pub unsafe fn NewWithContext(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
        extension: DirectHandle<JSReceiver>,
    ) -> Handle<Context> {
        // TODO(ishell): Take the details from WithContext class.
        let variadic_part_length = Context::MIN_CONTEXT_EXTENDED_SLOTS as i32;
        let context = Self::NewContextInternal(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::with_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::set_extension(context.op_arrow(), extension.internal_op_deref_const_6bcd5().base, SKIP_WRITE_BARRIER);
        internal_handle_T_Isolate_ptr_72_3c72b::<Context>(context, Self::isolate(this))
    }

    /// Create a block context.
    pub unsafe fn NewBlockContext(
        this: *mut Self,
        previous: DirectHandle<Context>,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> DirectHandle<Context> {
        let variadic_part_length =
            ScopeInfo::ContextLength(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let context = Self::NewContextInternal(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::block_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(context.op_arrow(), scope_info.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        Context::set_previous(context.op_arrow(), previous.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(context, Self::isolate(this))
    }

    /// Create a context that's used by builtin functions.
    ///
    /// These are similar to function context but don't have a previous
    /// context or any scope info. These are used to store spec defined
    /// context values.
    pub unsafe fn NewBuiltinContext(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        variadic_part_length: i32,
    ) -> DirectHandle<Context> {
        let context = Self::NewContextInternal(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_context_map(Self::isolate(this))),
            Context::SizeFor(variadic_part_length),
            variadic_part_length,
            allocation_type::kYoung,
        );
        Context::set_scope_info(
            context.op_arrow(),
            internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::internal_new_T_768_ad19d::<ScopeInfo>(
                Self::read_only_roots(this).empty_scope_info(),
            ),
            SKIP_WRITE_BARRIER,
        );
        Context::set_previous(
            context.op_arrow(),
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                native_context.internal_op_deref_const_6bcd5(),
            ),
            SKIP_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(context, Self::isolate(this))
    }

    /// Create a context cell with a const value.
    pub unsafe fn NewContextCell(
        this: *mut Self,
        value: DirectHandle<JSAny>,
        allocation_type: AllocationType,
    ) -> DirectHandle<ContextCell> {
        let cell = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ContextCell>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_context_cell_map_06705(
                    this as *mut FactoryBase<Self>,
                )),
                allocation_type,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        ContextCell::set_tagged_value(cell.op_arrow(), value.internal_op_deref_const_8c205(), SKIP_WRITE_BARRIER);
        ContextCell::set_dependent_code(
            cell.op_arrow(),
            DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this))),
            SKIP_WRITE_BARRIER,
        );
        ContextCell::set_float64_value(cell.op_arrow(), 0.0);
        ContextCell::set_state(cell.op_arrow(), ContextCell::kConst);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ContextCell>(cell, Self::isolate(this))
    }

    pub unsafe fn NewAliasedArgumentsEntry(
        this: *mut Self,
        mut aliased_context_slot: i32,
    ) -> DirectHandle<AliasedArgumentsEntry> {
        FactoryBase::<Self>::New_AliasedArgumentsEntry_0_i32_ref(
            this as *mut FactoryBase<Self>,
            &raw mut aliased_context_slot,
        )
    }

    pub unsafe fn NewAccessorInfo(this: *mut Self) -> DirectHandle<AccessorInfo> {
        let info = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AccessorInfo>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_accessor_info_map_79870(
                    this as *mut FactoryBase<Self>,
                )),
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        AccessorInfo::set_data(
            info.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            SKIP_WRITE_BARRIER,
        );
        AccessorInfo::set_name(
            info.op_arrow(),
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                FactoryBase::<Self>::internal_empty_string_2ea47(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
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
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AccessorInfo>(info, Self::isolate(this))
    }

    pub unsafe fn NewAccessCheckInfo(this: *mut Self) -> DirectHandle<AccessCheckInfo> {
        FactoryBase::<Self>::New_AccessCheckInfo_1(this as *mut FactoryBase<Self>)
    }

    pub unsafe fn NewInterceptorInfo(
        this: *mut Self,
        kind: InterceptorKind,
        allocation: AllocationType,
    ) -> DirectHandle<InterceptorInfo> {
        let info = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(
                    FactoryBase::<Self>::internal_interceptor_info_map_0306f(this as *mut FactoryBase<Self>),
                ),
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        InterceptorInfo::set_data(
            info.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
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
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InterceptorInfo>(info, Self::isolate(this))
    }

    pub unsafe fn NewErrorStackData(
        this: *mut Self,
        mut raw_data_for_call_site_infos_or_formatted_stack: DirectHandle<Union_Smi_HeapNumber_391e>,
        mut stack_trace: DirectHandle<StackTraceInfo>,
    ) -> DirectHandle<ErrorStackData> {
        FactoryBase::<Self>::New_ErrorStackData_0_d1b3(
            this as *mut FactoryBase<Self>,
            &raw mut raw_data_for_call_site_infos_or_formatted_stack,
            &raw mut stack_trace,
        )
    }

    pub unsafe fn ProcessNewScript(this: *mut Self, script: DirectHandle<Script>, script_event_type: ScriptEventType) {
        let script_id = Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if script_id != Script::kTemporaryScriptId {
            let mut scripts = DirectHandle::<WeakArrayList>::internal_new_T_674_f08ef(Self::script_list(this));
            scripts = WeakArrayList::Append(
                Self::isolate(this),
                scripts,
                MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::new_T_669::<Script>(script)),
                allocation_type::kOld,
            );
            Heap::set_script_list(Isolate::heap(Self::isolate(this)), scripts.internal_op_deref_const_6bcd5());
        }
        if IsString_Tagged_HeapObject(Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base)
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
        mut script: DirectHandle<Script>,
        mut source: DirectHandle<String_>,
    ) -> Handle<Script> {
        let mut script_id = Isolate::GetNextScriptId(Self::isolate(this));
        let new_script_handle = indirect_handle_Isolate_ptr::<Script>(
            FactoryBase::<Self>::New_Script_1_8b4b(
                this as *mut FactoryBase<Self>,
                &raw mut script,
                &raw mut source,
                &raw mut script_id,
            ),
            Self::isolate(this),
        );
        Self::ProcessNewScript(
            this,
            DirectHandle::<Script>::internal_new_T_674_f08ef(new_script_handle),
            script_event_type::kCreate,
        );
        new_script_handle
    }

    /// Allocate various microtasks.
    pub unsafe fn NewCallableTask(
        this: *mut Self,
        mut callable: DirectHandle<JSReceiver>,
        mut context: DirectHandle<NativeContext>,
    ) -> DirectHandle<CallableTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::New_CallableTask_0_2da2(
            this as *mut FactoryBase<Self>,
            &raw mut callable,
            &raw mut context,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data(Self::isolate(this))),
        )
    }

    pub unsafe fn NewCallbackTask(
        this: *mut Self,
        mut callback: DirectHandle<Foreign>,
        mut data: DirectHandle<Object>,
    ) -> DirectHandle<CallbackTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::New_CallbackTask_0_2e50(
            this as *mut FactoryBase<Self>,
            &raw mut callback,
            &raw mut data,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data(Self::isolate(this))),
        )
    }

    pub unsafe fn NewPromiseResolveThenableJobTask(
        this: *mut Self,
        mut promise_to_resolve: DirectHandle<JSPromise>,
        mut thenable: DirectHandle<JSReceiver>,
        mut then: DirectHandle<JSReceiver>,
        mut context: DirectHandle<Context>,
    ) -> DirectHandle<PromiseResolveThenableJobTask> {
        // V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA
        FactoryBase::<Self>::New_4b2a(
            this as *mut FactoryBase<Self>,
            &raw mut promise_to_resolve,
            &raw mut thenable,
            &raw mut then,
            &raw mut context,
            &mut IsolateData::continuation_preserved_embedder_data_handle(Isolate::isolate_data(Self::isolate(this))),
        )
    }

    pub unsafe fn NewWasmTrustedInstanceData(this: *mut Self) -> DirectHandle<WasmTrustedInstanceData> {
        let result = TrustedCast_Tagged_HeapObject::<WasmTrustedInstanceData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, WasmTrustedInstanceData::kSize as i32, allocation_type::kTrusted, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).wasm_trusted_instance_data_map()), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        // Published after fields are initialized on the caller side.
        ExposedTrustedObject::InitDontPublish(result.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        let mut begin_1 = __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p());
        let end_1 = __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p());
        while !__Cr_op_eq_T_T_1f82b::<u16>(begin_1, end_1) {
            let offset = *begin_1.op_deref() as i32;
            HeapObject::RawField(result.op_arrow() as *const HeapObject, offset).store(
                Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).undefined_value().base.base.base),
            );
            __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        let mut begin_2 = __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p());
        let end_2 = __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p());
        while !__Cr_op_eq_T_T_1f82b::<u16>(begin_2, end_2) {
            let offset = *begin_2.op_deref() as i32;
            TrustedObject::ClearProtectedPointerField(result.op_arrow() as *mut TrustedObject, offset);
            __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut begin_2);
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmTrustedInstanceData>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmDispatchTable(
        this: *mut Self,
        length: i32,
        table_type: CanonicalValueType,
    ) -> DirectHandle<WasmDispatchTable> {
        let _cmp = CmpLEImpl_i32_i32(length, WasmDispatchTable::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= WasmDispatchTable::kMaxLength");
        let mut offheap_data = DirectHandle::<TrustedManaged<WasmDispatchTableData>>::new();
        if length > 0 {
            // TODO(jkummerow): Any chance to get a better estimate?
            let estimated_offheap_size: usize = 0;
            offheap_data = TrustedManaged::<WasmDispatchTableData>::From_shared_ptr_WasmDispatchTableData(
                Self::isolate(this),
                estimated_offheap_size,
                make_shared_WasmDispatchTableData_0(),
            );
        }
        let bytes = WasmDispatchTable::SizeFor(length);
        let result = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmDispatchTable>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, bytes, allocation_type::kTrusted, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).wasm_dispatch_table_map()), kTaggedAligned, AllocationHint::new()));
        HeapObject::WriteField::<i32>(result.op_arrow() as *const HeapObject, WasmDispatchTable::kLengthOffset, length);
        HeapObject::WriteField::<i32>(
            result.op_arrow() as *const HeapObject,
            WasmDispatchTable::kCapacityOffset,
            length,
        );
        if length > 0 {
            WasmDispatchTable::set_protected_offheap_data(
                result.op_arrow(),
                offheap_data.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            WasmDispatchTable::clear_protected_offheap_data(result.op_arrow());
        }
        WasmDispatchTable::set_protected_uses(
            result.op_arrow(),
            Self::empty_protected_weak_fixed_array(this).internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        WasmDispatchTable::set_table_type(result.op_arrow(), table_type);
        for i in 0..length {
            WasmDispatchTable::Clear(result.op_arrow(), i, WasmDispatchTable::kNewEntry);
        }
        ExposedTrustedObject::InitAndPublish(result.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmDispatchTable>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmDispatchTableForImports(
        this: *mut Self,
        length: i32,
    ) -> DirectHandle<WasmDispatchTableForImports> {
        let _cmp = CmpLEImpl_i32_i32(length, WasmDispatchTableForImports::kMaxLength);
        rt::check!(_cmp, V8_Fatal, c"length <= WasmDispatchTableForImports::kMaxLength");
        // Very rough estimate: half the imports need wrappers, each wrapper needs
        // an entry in a std::unordered_map<int, std::shared_ptr<...>>, the map
        // is probably about half full.
        let kPerEntrySize: usize = size_of::<i32>()
            + size_of::<shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>>()
            + 2 * size_of::<*mut rt::c_void>();
        let estimated_offheap_size = (length as usize).wrapping_mul(kPerEntrySize);
        let offheap_data = TrustedManaged::<WasmDispatchTableData>::From_shared_ptr_WasmDispatchTableData(
            Self::isolate(this),
            estimated_offheap_size,
            make_shared_WasmDispatchTableData_0(),
        );
        let bytes = WasmDispatchTableForImports::SizeFor(length);
        let result = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmDispatchTableForImports>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, bytes, allocation_type::kTrusted, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).wasm_dispatch_table_for_imports_map()), kTaggedAligned, AllocationHint::new()));
        HeapObject::WriteField::<i32>(
            result.op_arrow() as *const HeapObject,
            WasmDispatchTableForImports::kLengthOffset,
            length,
        );
        WasmDispatchTableForImports::set_protected_offheap_data(
            result.op_arrow(),
            offheap_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        for i in 0..length {
            WasmDispatchTableForImports::Clear(result.op_arrow(), i, WasmDispatchTable::kNewEntry);
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmDispatchTableForImports>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmTypeInfo(
        this: *mut Self,
        type_: CanonicalValueType,
        element_type: CanonicalValueType,
        opt_parent: DirectHandle<Map>,
        num_supertypes: i32,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> DirectHandle<WasmTypeInfo> {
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
        let actual_supertypes = min_supertypes.max(num_supertypes);
        let map = FactoryBase::<Self>::internal_wasm_type_info_map_006e2(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmTypeInfo>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, WasmTypeInfo::SizeFor(actual_supertypes), if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) { allocation_type::kSharedOld } else { allocation_type::kOld }, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(result.base, shared));
        WasmTypeInfo::set_supertypes_length(result.op_arrow(), actual_supertypes);
        let mut i: i32 = 0;
        if !opt_parent.is_null() {
            let parent_type_info =
                Map::wasm_type_info(opt_parent.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
                Tagged_Object::new_TaggedImpl_1_usize(opt_parent.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        while i < actual_supertypes {
            WasmTypeInfo::set_supertypes(
                result.op_arrow(),
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        WasmTypeInfo::set_canonical_type(result.op_arrow(), type_.base.raw_bit_field());
        WasmTypeInfo::set_canonical_element_type(result.op_arrow(), element_type.base.raw_bit_field());
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmTypeInfo>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmImportData(
        this: *mut Self,
        callable: DirectHandle<HeapObject>,
        suspend: Suspend,
        importing_instance_data: MaybeDirectHandle<WasmTrustedInstanceData>,
        sig: *const CanonicalSig,
    ) -> DirectHandle<WasmImportData> {
        let wrapper_budget_cell = DirectHandle::<Cell>::internal_new_T_674_f08ef(Self::NewCell_Tagged_Smi(
            this,
            Smi::FromInt((*v8_flags.p()).wasm_wrapper_tiering_budget.to_i32()),
        ));
        let map = FactoryBase::<Self>::internal_wasm_import_data_map_548c9(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let result = TrustedCast_Tagged_HeapObject::<WasmImportData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kTrusted, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        WasmImportData::set_native_context(
            result.op_arrow(),
            Isolate::native_context(Self::isolate(this)).internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_callable(
            result.op_arrow(),
            Tagged_Union_JSReceiver_Undefined::internal_new_T_674_03053::<internal_Union_e13b5<Undefined, JSReceiver>>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_4cb01::<internal_Union_e13b5<Undefined, JSReceiver>>(
                    callable.internal_op_deref_const_e170f(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_suspend(result.op_arrow(), suspend);
        if importing_instance_data.is_null() {
            WasmImportData::clear_importing_instance_data(result.op_arrow());
        } else {
            WasmImportData::set_importing_instance_data(
                result.op_arrow(),
                importing_instance_data.ToHandleChecked().internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
        WasmImportData::set_wrapper_budget(
            result.op_arrow(),
            wrapper_budget_cell.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmImportData::set_sig(result.op_arrow(), sig);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmImportData>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmFastApiCallData(
        this: *mut Self,
        signature: DirectHandle<HeapObject>,
        callback_data: DirectHandle<Object>,
    ) -> DirectHandle<WasmFastApiCallData> {
        let map = FactoryBase::<Self>::internal_wasm_fast_api_call_data_map_6f0de(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmFastApiCallData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kOld, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        WasmFastApiCallData::set_signature(
            result.op_arrow(),
            signature.internal_op_deref_const_e170f(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFastApiCallData::set_callback_data(
            result.op_arrow(),
            callback_data.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFastApiCallData::set_cached_map(
            result.op_arrow(),
            Tagged_Union_Null_Weak_Map::internal_new_T_674_a92d7::<Null>(Self::read_only_roots(this).null_value()),
            UPDATE_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmFastApiCallData>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmInternalFunction(
        this: *mut Self,
        implicit_arg: DirectHandle<TrustedObject>,
        mut function_index: i32,
        mut call_target: WasmCodePointer,
        mut sig: *const CanonicalSig,
    ) -> DirectHandle<WasmInternalFunction> {
        FactoryBase::<Self>::New_3bec(
            this as *mut FactoryBase<Self>,
            &mut Self::isolate(this),
            &mut internal_TrustedCast_T_SourceLocation_390_5e17d::<
                TrustedObject,
                internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
            >(implicit_arg, SourceLocation::CurrentIfDebug()),
            &raw mut function_index,
            &raw mut call_target,
            &raw mut sig,
        )
    }

    pub unsafe fn NewWasmFuncRef(
        this: *mut Self,
        mut internal_function: DirectHandle<WasmInternalFunction>,
        mut rtt: DirectHandle<Map>,
    ) -> DirectHandle<WasmFuncRef> {
        FactoryBase::<Self>::New_WasmFuncRef_1_bca0(
            this as *mut FactoryBase<Self>,
            &raw mut internal_function,
            &raw mut rtt,
        )
    }

    pub unsafe fn NewWasmResumeData(
        this: *mut Self,
        suspender: DirectHandle<WasmSuspenderObject>,
        on_resume: OnResume,
    ) -> DirectHandle<WasmResumeData> {
        let map = FactoryBase::<Self>::internal_wasm_resume_data_map_e4400(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmResumeData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kOld, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        WasmResumeData::set_trusted_suspender(
            result.op_arrow(),
            suspender.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmResumeData::set_on_resume(result.op_arrow(), on_resume);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmResumeData>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmSuspenderObject(this: *mut Self) -> DirectHandle<WasmSuspenderObject> {
        let map = FactoryBase::<Self>::internal_wasm_suspender_object_map_6f01e(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let suspender = TrustedCast_Tagged_HeapObject::<WasmSuspenderObject>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kTrusted, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        WasmSuspenderObject::set_stack(suspender.op_arrow(), std::ptr::null_mut::<StackMemory>());
        WasmSuspenderObject::clear_parent(suspender.op_arrow());
        WasmSuspenderObject::set_promise(
            suspender.op_arrow(),
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_resume(
            suspender.op_arrow(),
            Tagged_JSObjectOrUndefined::internal_new_T_674_418ab::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_reject(
            suspender.op_arrow(),
            Tagged_JSObjectOrUndefined::internal_new_T_674_418ab::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::InitAndPublish(suspender.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmSuspenderObject>(suspender, Self::isolate(this))
    }

    pub unsafe fn NewWasmSuspenderObjectInitialized(this: *mut Self) -> DirectHandle<WasmSuspenderObject> {
        let promise = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Self::NewJSPromise(
            this,
            DirectHandle::<Object>::new(),
        ));
        let suspender = Self::NewWasmSuspenderObject(this);
        WasmSuspenderObject::set_promise(
            suspender.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<JSPromise>(
                promise.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // Instantiate the callable object which resumes this Suspender. This will be
        // used implicitly as the onFulfilled callback of the returned JS promise.
        let resume_data = Self::NewWasmResumeData(this, suspender, on_resume::kContinue);
        let resume_sfi = Self::NewSharedFunctionInfoForWasmResume(this, resume_data);
        let context = DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(
            Self::isolate(this),
        ));
        let resume: DirectHandle<JSObject> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, Self::isolate(this), resume_sfi, context);
            DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSFunction>(Factory_JSFunctionBuilder::Build(t_1))
        };
        let reject_data = Self::NewWasmResumeData(Isolate::factory(Self::isolate(this)), suspender, on_resume::kThrow);
        let reject_sfi = Self::NewSharedFunctionInfoForWasmResume(Isolate::factory(Self::isolate(this)), reject_data);
        let reject: DirectHandle<JSObject> = {
            rt::local!(t_2, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_2, Self::isolate(this), reject_sfi, context);
            DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSFunction>(Factory_JSFunctionBuilder::Build(t_2))
        };
        WasmSuspenderObject::set_resume(
            suspender.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_JSObjectOrUndefined::internal_new_T_674_418ab::<JSObject>(resume.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        WasmSuspenderObject::set_reject(
            suspender.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_JSObjectOrUndefined::internal_new_T_674_418ab::<JSObject>(reject.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        suspender
    }

    pub unsafe fn NewWasmContinuationObject(
        this: *mut Self,
        stack_obj: DirectHandle<WasmStackObject>,
    ) -> DirectHandle<WasmContinuationObject> {
        let map = FactoryBase::<Self>::internal_wasm_continuation_object_map_0b04b(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmContinuationObject>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kYoung, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let cont = DirectHandle::<WasmContinuationObject>::internal_new_T_Isolate_ptr_439a9(obj, Self::isolate(this));
        WasmContinuationObject::set_stack_obj(
            cont.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            stack_obj.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        cont
    }

    pub unsafe fn NewWasmStackObject(this: *mut Self, stack: *mut StackMemory) -> DirectHandle<WasmStackObject> {
        let map = FactoryBase::<Self>::internal_wasm_stack_object_map_461d7(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmStackObject>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kYoung, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let result = DirectHandle::<WasmStackObject>::internal_new_T_Isolate_ptr_439a9(obj, Self::isolate(this));
        WasmStackObject::init_stack(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            stack,
        );
        result
    }

    pub unsafe fn NewWasmExportedFunctionData(
        this: *mut Self,
        instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_ref: DirectHandle<WasmFuncRef>,
        internal_function: DirectHandle<WasmInternalFunction>,
        wrapper_budget: i32,
        promise: Promise,
    ) -> DirectHandle<WasmExportedFunctionData> {
        let func_index = WasmInternalFunction::function_index(
            internal_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        let wrapper_budget_cell = DirectHandle::<Cell>::internal_new_T_674_f08ef(Self::NewCell_Tagged_Smi(
            this,
            Smi::FromInt(wrapper_budget),
        ));
        let map = FactoryBase::<Self>::internal_wasm_exported_function_data_map_d103c(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let result = TrustedCast_Tagged_HeapObject::<WasmExportedFunctionData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kTrusted, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        WasmFunctionData::set_func_ref(
            result.op_arrow() as *mut WasmFunctionData,
            func_ref.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_internal(
            result.op_arrow() as *mut WasmFunctionData,
            internal_function.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_instance_data(
            result.op_arrow(),
            instance_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_function_index(result.op_arrow(), func_index);
        WasmExportedFunctionData::set_wrapper_budget(
            result.op_arrow(),
            wrapper_budget_cell.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // We can't skip the write barrier because Code objects are not immovable.
        WasmExportedFunctionData::set_c_wrapper_code(
            result.op_arrow(),
            Builtins::code_handle(Isolate::builtins(Self::isolate(this)), builtin::Illegal)
                .internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        WasmExportedFunctionData::set_packed_args_size(result.op_arrow(), 0);
        WasmFunctionData::set_js_promise_flags(
            result.op_arrow() as *mut WasmFunctionData,
            (BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kNoSuspend)
                | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(promise)) as i32,
        );
        ExposedTrustedObject::InitAndPublish(result.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmExportedFunctionData>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmCapiFunctionData(
        this: *mut Self,
        call_target: usize,
        embedder_data: DirectHandle<CppGCManagedBase>,
        rtt: DirectHandle<Map>,
        sig: *const CanonicalSig,
    ) -> DirectHandle<WasmCapiFunctionData> {
        let import_data = Self::NewWasmImportData(
            this,
            DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>),
            ),
            kNoSuspend,
            MaybeDirectHandle::<WasmTrustedInstanceData>::new_T_259::<WasmTrustedInstanceData>(DirectHandle::<
                WasmTrustedInstanceData,
            >::new()),
            sig,
        );
        let internal = Self::NewWasmInternalFunction(
            this,
            DirectHandle::<TrustedObject>::new_T_669::<WasmImportData>(import_data),
            -1,
            WasmCodePointerTable::GetOrCreateHandleForNativeFunction(GetProcessWideWasmCodePointerTable(), call_target),
            sig,
        );
        let func_ref = Self::NewWasmFuncRef(this, internal, rtt);
        // We have no generic wrappers for C-API functions, so we don't need to
        // set any call origin on {import_data}.
        let map = FactoryBase::<Self>::internal_wasm_capi_function_data_map_05f3c(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let result = TrustedCast_Tagged_HeapObject::<WasmCapiFunctionData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kTrusted, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        WasmFunctionData::set_func_ref(
            result.op_arrow() as *mut WasmFunctionData,
            func_ref.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_internal(
            result.op_arrow() as *mut WasmFunctionData,
            internal.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmCapiFunctionData::set_embedder_data(
            result.op_arrow(),
            embedder_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmFunctionData::set_js_promise_flags(
            result.op_arrow() as *mut WasmFunctionData,
            (BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kNoSuspend)
                | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(kNoPromise)) as i32,
        );
        ExposedTrustedObject::InitAndPublish(result.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmCapiFunctionData>(result, Self::isolate(this))
    }

    /// The resulting array will be uninitialized, which means GC might fail for
    /// reference arrays until initialization. Follow this up with a
    /// {DisallowGarbageCollection} scope until initialization.
    pub unsafe fn NewWasmArrayUninitialized(
        this: *mut Self,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> internal_Tagged_c3d49<WasmArray, Tagged_HeapObject> {
        let element_size = WasmArray::DecodeElementSizeFromMap(map.internal_op_deref_const_6bcd5());
        let is_shared = allocation == allocation_type::kSharedOld;
        let raw = Self::AllocateRaw(
            this,
            WasmArray::SizeFor_i32(
                element_size,
                length as i32,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_feac3(is_shared),
            ),
            allocation,
            if is_shared { kDoubleAligned } else { kTaggedAligned },
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmArray>(
            raw,
            SourceLocation::CurrentIfDebug(),
        );
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            result.op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<FixedArray>(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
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
        map: DirectHandle<Map>,
        allocation: AllocationType,
        write_barrier: WriteBarrierMode,
    ) -> DirectHandle<WasmArray> {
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
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmArray>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmArrayFromElements(
        this: *mut Self,
        type_: *const ArrayType,
        elements: base_Vector_02473<WasmValue>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> DirectHandle<WasmArray> {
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
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmArray>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmArrayFromMemory(
        this: *mut Self,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        element_type: CanonicalValueType,
        source: base_Vector_d161b<u8>,
    ) -> DirectHandle<WasmArray> {
        let result = Self::NewWasmArrayUninitialized(this, length, map, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(result.base, allocation));
        let byte_length = length.wrapping_mul(element_type.base.value_kind_size() as u32) as usize;
        MemCopy(
            WasmArray::ElementAddress(result.op_arrow(), 0) as *mut rt::c_void,
            source.data() as *const rt::c_void,
            byte_length,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmArray>(result, Self::isolate(this))
    }

    /// Returns a handle to a WasmArray if successful, or a Smi containing a
    /// {MessageTemplate} if computing the array's elements leads to an error.
    pub unsafe fn NewWasmArrayFromElementSegment(
        this: *mut Self,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        segment_index: u32,
        start_offset: u32,
        length: u32,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        element_type: CanonicalValueType,
    ) -> DirectHandle<Object> {
        // If the element segment has not been initialized yet, lazily initialize it
        // now.
        let mut opt_error =
            InitializeElementSegment(Self::isolate(this), trusted_instance_data, segment_index, kOnlyInternalFunction);
        if opt_error.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                Smi::internal_FromEnum_T_92_7a213(*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut opt_error)),
                Self::isolate(this),
            ));
        }
        let elements = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::element_segments(
                        trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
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
            let mut wb_mode = UPDATE_WRITE_BARRIER;
            if allocation == allocation_type::kYoung {
                wb_mode = SKIP_WRITE_BARRIER;
            }
            Heap::CopyRange_CompressedObjectSlot(
                Isolate::heap(Self::isolate(this)),
                result.base,
                WasmArray::ElementSlot(result.op_arrow(), 0),
                TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    start_offset,
                ),
                length,
                wb_mode,
            );
        }
        DirectHandle::<Object>::new_T_669::<WasmArray>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmArray>(
            result,
            Self::isolate(this),
        ))
    }

    /// The resulting struct will be uninitialized, which means GC might fail for
    /// reference structs until initialization. Follow this up with a
    /// {DisallowGarbageCollection} scope until initialization.
    pub unsafe fn NewWasmStructUninitialized(
        this: *mut Self,
        type_: *const StructType,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<WasmStruct> {
        let alignment: AllocationAlignment = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(
            &StructTypeBase::is_shared(type_ as *const StructTypeBase),
        ) {
            kDoubleAligned
        } else {
            kTaggedAligned
        };
        let raw = Self::AllocateRaw(this, WasmStruct::Size(type_), allocation, alignment, AllocationHint::new());
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmStruct>(
            raw,
            SourceLocation::CurrentIfDebug(),
        );
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            result.op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<FixedArray>(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<WasmStruct>(result, Self::isolate(this))
    }

    pub unsafe fn NewWasmCustomMapUninitialized(
        this: *mut Self,
        descriptor: *const StructType,
        described_index: CanonicalTypeIndex,
        described_size: i32,
        described_instance_type: InstanceType,
        rtt_parent: DirectHandle<Map>,
        num_supertypes: i32,
        map: DirectHandle<Map>,
    ) -> Handle<WasmCustomMap> {
        let shared = StructTypeBase::is_shared(descriptor as *const StructTypeBase);
        let no_array_element = kWasmBottom.base.to_CanonicalValueType();
        // If we had a CanonicalHeapType, we could use that here.
        let heaptype = CanonicalValueType::Ref(described_index, shared, ref_type_kind::kStruct);
        let type_info = Self::NewWasmTypeInfo(this, heaptype, no_array_element, rtt_parent, num_supertypes, shared);
        // Allocate in old space because we expect descriptors to be long-lived.
        let allocation: AllocationType = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            allocation_type::kSharedOld
        } else {
            allocation_type::kOld
        };
        let alignment: AllocationAlignment = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            kDoubleAligned
        } else {
            kTaggedAligned
        };
        let descriptor_size = WasmCustomMap::Size(descriptor);
        let raw = Self::AllocateRaw(this, descriptor_size, allocation, alignment, AllocationHint::new());
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmCustomMap>(
            raw,
            SourceLocation::CurrentIfDebug(),
        );
        let inobject_properties: i32 = 0;
        // If NO_ELEMENTS were supported, we could use that here.
        let elements_kind = TERMINAL_FAST_ELEMENTS_KIND;
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        Self::InitializeMap(
            this,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_2b277::<WasmCustomMap>(result),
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
        Map::set_wasm_type_info(
            result.op_arrow() as *mut Map,
            type_info.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_is_extensible(result.op_arrow() as *mut Map, false);
        Map::set_immediate_supertype_map(
            result.op_arrow() as *mut Map,
            rtt_parent.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmCustomMap::set_js_wrapper(
            result.op_arrow(),
            Tagged_Union_WasmCustomMapWrapper_Null::internal_new_T_674_418ab::<Null>(
                FactoryBase::<Self>::internal_null_value_df4cf(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        WasmStruct::EncodeInstanceSizeInMap(
            described_size,
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_2b277::<WasmCustomMap>(result),
        );
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<WasmCustomMap>(result, Self::isolate(this))
    }

    /// TODO(jkummerow): Replace with ...Uninitialized variant.
    pub unsafe fn NewWasmStruct(
        this: *mut Self,
        type_: *const StructType,
        args: *mut WasmValue,
        map: DirectHandle<Map>,
    ) -> DirectHandle<WasmStruct> {
        let alignment: AllocationAlignment = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(
            &StructTypeBase::is_shared(type_ as *const StructTypeBase),
        ) {
            kDoubleAligned
        } else {
            kTaggedAligned
        };
        let raw = Self::AllocateRaw(
            this,
            WasmStruct::Size(type_),
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&StructTypeBase::is_shared(
                type_ as *const StructTypeBase,
            )) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kYoung
            },
            alignment,
            AllocationHint::new(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmStruct>(
            raw,
            SourceLocation::CurrentIfDebug(),
        );
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            result.op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<FixedArray>(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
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
                TaggedField_Object::store_Tagged_HeapObject_i32_Tagged_Object(
                    result.base,
                    offset,
                    WasmValue::to_ref(args.offset(i as isize)).internal_op_deref_const_1a7e3(),
                );
            }
            i = i.wrapping_add(1);
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmStruct>(result, Self::isolate(this))
    }

    pub unsafe fn NewSharedFunctionInfoForWasmExportedFunction(
        this: *mut Self,
        name: DirectHandle<String_>,
        data: DirectHandle<WasmExportedFunctionData>,
        len: i32,
        adapt: StrongAlias<AdaptArgumentsTag, bool>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewSharedFunctionInfo_MaybeDirectHandle_String__MaybeDirectHandle_Hea_ce4cd(
                this as *mut FactoryBase<Self>,
                MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
                MaybeDirectHandle::<HeapObject>::new_T_259::<WasmExportedFunctionData>(data),
                builtin::NoBuiltinId,
                len,
                adapt,
                function_kind::kNormalFunction,
            ),
        )
    }

    pub unsafe fn NewSharedFunctionInfoForWasmResume(
        this: *mut Self,
        data: DirectHandle<WasmResumeData>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewSharedFunctionInfo_MaybeDirectHandle_String__MaybeDirectHandle_Hea_ce4cd(
                this as *mut FactoryBase<Self>,
                MaybeDirectHandle::<String_>::new(),
                MaybeDirectHandle::<HeapObject>::new_T_259::<WasmResumeData>(data),
                builtin::NoBuiltinId,
                1,
                kAdapt,
                function_kind::kNormalFunction,
            ),
        )
    }

    pub unsafe fn NewSharedFunctionInfoForWasmCapiFunction(
        this: *mut Self,
        data: DirectHandle<WasmCapiFunctionData>,
    ) -> DirectHandle<SharedFunctionInfo> {
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewSharedFunctionInfo_MaybeDirectHandle_String__MaybeDirectHandle_Hea_ce4cd(
                this as *mut FactoryBase<Self>,
                MaybeDirectHandle::<String_>::new(),
                MaybeDirectHandle::<HeapObject>::new_T_259::<WasmCapiFunctionData>(data),
                builtin::NoBuiltinId,
                0,
                kDontAdapt,
                function_kind::kConciseMethod,
            ),
        )
    }

    pub unsafe fn NewCell_Tagged_Smi(this: *mut Self, mut value: Tagged_Smi) -> Handle<Cell> {
        indirect_handle_Isolate_ptr::<Cell>(
            FactoryBase::<Self>::New_Cell_1_Tagged_Smi_ref(this as *mut FactoryBase<Self>, &raw mut value),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewCell(this: *mut Self) -> Handle<Cell> {
        indirect_handle_Isolate_ptr::<Cell>(
            FactoryBase::<Self>::New_Cell_1(this as *mut FactoryBase<Self>),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewNoClosuresCell(this: *mut Self) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::New_FeedbackCell_1_905d(
            this as *mut FactoryBase<Self>,
            &mut Self::read_only_roots(this).no_closures_cell_map(),
        )
    }

    pub unsafe fn NewOneClosureCell(
        this: *mut Self,
        mut value: DirectHandle<ClosureFeedbackCellArray>,
    ) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::New_FeedbackCell_1_0e5d(
            this as *mut FactoryBase<Self>,
            &mut Self::read_only_roots(this).one_closure_cell_map(),
            &raw mut value,
        )
    }

    pub unsafe fn NewManyClosuresCell(this: *mut Self, allocation: AllocationType) -> DirectHandle<FeedbackCell> {
        FactoryBase::<Self>::New_FeedbackCell_Tagged_ReadOnly_Map(
            this as *mut FactoryBase<Self>,
            allocation,
            &mut Self::read_only_roots(this).many_closures_cell_map(),
        )
    }

    pub unsafe fn NewPropertyCell(
        this: *mut Self,
        name: DirectHandle<Name>,
        details: PropertyDetails,
        value: DirectHandle<Object>,
        allocation: AllocationType,
    ) -> Handle<PropertyCell> {
        let cell = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyCell>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<PropertyCell>() as i32, allocation, FactoryBase::<Self>::internal_global_property_cell_map_feb44(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        PropertyCell::set_dependent_code(
            cell.op_arrow(),
            DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this))),
            SKIP_WRITE_BARRIER,
        );
        let mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        PropertyCell::set_name(cell.op_arrow(), name.internal_op_deref_const_6bcd5(), mode);
        PropertyCell::set_value(cell.op_arrow(), value.internal_op_deref_const_1a7e3(), mode);
        PropertyCell::set_property_details_raw(cell.op_arrow(), details.AsSmi(), SKIP_WRITE_BARRIER);
        internal_handle_T_Isolate_ptr_72_3c72b::<PropertyCell>(cell, Self::isolate(this))
    }

    pub unsafe fn NewProtector(this: *mut Self) -> DirectHandle<PropertyCell> {
        DirectHandle::<PropertyCell>::internal_new_T_674_f08ef(Self::NewPropertyCell(
            this,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_empty_string_2ea47(this as *mut FactoryBase<Self>),
            ),
            PropertyDetails::Empty(property_cell_type::kConstantType),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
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
    ) -> DirectHandle<TransitionArray> {
        let capacity = TransitionArray::LengthFor(number_of_transitions.wrapping_add(slack) as i32) as u32;
        let array =
            DirectHandle::<TransitionArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                WeakFixedArray,
                TransitionArray,
            >(
                FactoryBase::<Self>::internal_NewWeakFixedArrayWithMap_Tagged_Map_u32_AllocationType_4fa69(
                    this as *mut FactoryBase<Self>,
                    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                        Self::read_only_roots(this).transition_array_map(),
                    ),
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
            MarkCompactCollector::AddTransitionArray(
                Heap::mark_compact_collector(heap),
                array.internal_op_deref_const_6bcd5(),
            );
        }
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            TransitionArray::kPrototypeTransitionsIndex as u32,
            Smi::zero(),
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            TransitionArray::kSideStepTransitionsIndex as u32,
            Smi::zero(),
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            TransitionArray::kTransitionLengthIndex as u32,
            Smi::FromUInt(number_of_transitions),
        );
        array
    }

    /// Allocate a tenured AllocationSite. Its payload is null.
    pub unsafe fn NewAllocationSite(this: *mut Self) -> Handle<AllocationSite> {
        let site = Handle::<AllocationSite>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AllocationSite>(
                Self::New(
                    this,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(
                        FactoryBase::<Self>::internal_allocation_site_map_b807e(this as *mut FactoryBase<Self>),
                    ),
                    allocation_type::kOld,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        AllocationSite::Initialize(site.internal_op_arrow_const_e867b().op_arrow());
        site
    }

    // ------

    /// MetaMapProviderFunc is supposed to be a function returning Tagged<Map>.
    /// For example,  std::function<Tagged<Map>()>.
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewMap_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewMapWithMetaMap_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewExtendedMapWithMetaMap_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewContextfulMap_Lambda_2758::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewContextfulMap_Lambda_2781::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            Factory_NewContextfulMapForCurrentContext_Lambda::call(meta_map_provider),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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
    ) -> Handle<Map> {
        let result = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            map_size,
            allocation_type,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Self::isolate(this),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                Factory_NewContextlessMap_Lambda::call(meta_map_provider),
            ),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!IsJSReceiver_InstanceType(type_) || V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(result.base.ptr()) > crate::static_roots::NonJsReceiverMapLimit, V8_Fatal, c"InstanceTypeChecker::IsJSReceiver(type) implies V8HeapCompressionScheme::CompressObject(result.ptr()) > InstanceTypeChecker::kNonJsReceiverMapLimit");
        StatsCounter::Increment(Counters::maps_created(Isolate::counters(Self::isolate(this))), 1);
        internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Self::InitializeMap(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ),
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

    /// Initializes the fields of a newly created Map using roots from the
    /// passed-in Heap. Exposed for tests and heap setup; other code should just
    /// call NewMap which takes care of it.
    pub unsafe fn InitializeMap(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        roots: ReadOnlyRoots,
        during_bootstrap: bool,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        Map::set_bit_field(map.op_arrow(), Map_Bits1::new(0));
        Map::set_bit_field2(
            map.op_arrow(),
            Map_Bits2::new_u8(BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)),
        );
        let bit_field3 =
            (BitField_i32_0_10::base_encode_i32_4bdc3::<{ BitField_i32_0_10::base_kMax_acc10 }, { base_kShift_185f4 }>(
                kInvalidEnumCacheSentinel,
            ) | BitField_bool_22_1::base_encode_bool_2f93b::<{ base_kShift_a1b38 }>(true)
                | BitField_i32_29_3::base_encode_i32_4bdc3::<
                    { BitField_i32_29_3::base_kMax_8de4b },
                    { base_kShift_445f6 },
                >(Map::kNoSlackTracking)
                | BitField_bool_27_1::base_encode_bool_2f93b::<{ base_kShift_5b854 }>(true)) as i32;
        Map::set_bit_field3(map.op_arrow(), Map_Bits3::new_u32(bit_field3 as u32));
        Map::set_instance_type(map.op_arrow(), type_);
        if during_bootstrap {
            Map::init_prototype_and_constructor_or_back_pointer_during_bootstrap(map.op_arrow(), roots);
        } else {
            Map::init_prototype_and_constructor_or_back_pointer(map.op_arrow(), roots);
        }
        Map::set_instance_size(map.op_arrow(), instance_size);
        if IsJSObject_InstanceType(type_) {
            // JSObjects that may be allocated in RO space must have RO maps. No other
            // JS objects have RO maps.
            Map::SetInObjectPropertiesStartInWords_i32(
                map.op_arrow(),
                (instance_size / kTaggedSize).wrapping_sub(inobject_properties),
            );
            Map::set_prototype_validity_cell(
                map.op_arrow(),
                Tagged_Union_Smi_Cell::internal_new_T_674_d916f::<Cell>(roots.invalid_prototype_validity_cell()),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Map::set_inobject_properties_start_or_constructor_function_index(map.op_arrow(), 0);
            Map::set_prototype_validity_cell(
                map.op_arrow(),
                Tagged_Union_Smi_Cell::internal_new_Tagged_Smi_674_36c61(Map::kNoValidityCellSentinel),
                kRelaxedStore,
                SKIP_WRITE_BARRIER,
            );
        }
        Map::set_dependent_code(
            map.op_arrow(),
            DependentCode::empty_dependent_code(&raw const roots),
            SKIP_WRITE_BARRIER,
        );
        Map::set_raw_transitions(
            map.op_arrow(),
            Tagged_9f24::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
        Map::SetInObjectUnusedPropertyFields(map.op_arrow(), inobject_properties);
        Map::SetInstanceDescriptors(
            map.op_arrow(),
            internal_Tagged_c3d49::<DescriptorArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<DescriptorArray>(
                roots.empty_descriptor_array(),
            ),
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

    /// Allocates and initializes a new Map.
    pub unsafe fn NewMap(
        this: *mut Self,
        meta_map_holder: DirectHandle<HeapObject>,
        map_size: i32,
        instance_type: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> Handle<Map> {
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
    pub meta_map_holder: DirectHandle<HeapObject>,
}

impl Factory_NewMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        // Tie new map to the same native context as given |meta_map_holder| object.
        let meta_map = HeapObject::map((*this).meta_map_holder.op_arrow().internal_op_arrow_const_3ce6b().op_arrow());
        meta_map
    }
}

impl Factory {
    pub unsafe fn NewMapWithMetaMap_i32(
        this: *mut Self,
        meta_map: DirectHandle<Map>,
        map_size: i32,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        let mut meta_map_provider = Factory_NewMapWithMetaMap_Lambda { meta_map };
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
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
    pub meta_map: DirectHandle<Map>,
}

impl Factory_NewMapWithMetaMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        // Use given meta map.
        (*this).meta_map.internal_op_deref_const_6bcd5()
    }
}

impl Factory {
    pub unsafe fn NewExtendedMapWithMetaMap(
        this: *mut Self,
        meta_map: DirectHandle<Map>,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<ExtendedMap> {
        let map_size = ExtendedMapSizeForKind(map_kind);
        let mut meta_map_provider = Factory_NewExtendedMapWithMetaMap_Lambda { meta_map };
        let map = DirectHandle::<ExtendedMap>::internal_new_T_674_f08ef(UncheckedCast::<Map, ExtendedMap>(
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
        Map::set_is_extended_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Map, true);
        ExtendedMap::set_map_kind_and_size(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            map_kind,
            map_size,
        );
        // Factory methods must initialize all tagged fields.
        let fields_count = map_size.wrapping_sub(ExtendedMap::kStartOfStrongExtendedFieldsOffset) / kTaggedSize;
        if fields_count > 0 {
            MemsetTagged_T::<CompressedObjectSlot>(
                HeapObject::RawField(
                    map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                    ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                )
                .base,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(
                    Self::read_only_roots(this).undefined_value(),
                ),
                fields_count as usize,
            );
        }
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_NewExtendedMapWithMetaMap_Lambda {
    pub meta_map: DirectHandle<Map>,
}

impl Factory_NewExtendedMapWithMetaMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        // Use given meta map.
        (*this).meta_map.internal_op_deref_const_6bcd5()
    }
}

impl Factory {
    pub unsafe fn NewContextfulMap(
        this: *mut Self,
        creation_context_holder: DirectHandle<JSReceiver>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        // TODO(ishell): There should probably be a DCHECK(IsNCSpecific(type)) here.
        let mut meta_map_provider = Factory_NewContextfulMap_Lambda_2758 { creation_context_holder };
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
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
    pub creation_context_holder: DirectHandle<JSReceiver>,
}

impl Factory_NewContextfulMap_Lambda_2758 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        // Tie new map to the creation context of given |creation_context_holder|
        // object.
        let meta_map = HeapObject::map(
            HeapObject::map((*this).creation_context_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const HeapObject)
            .op_arrow() as *const HeapObject,
        );
        meta_map
    }
}

impl Factory {
    pub unsafe fn NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
        let mut meta_map_provider = Factory_NewContextfulMap_Lambda_2781 { native_context };
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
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
    pub native_context: DirectHandle<NativeContext>,
}

impl Factory_NewContextfulMap_Lambda_2781 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        // Tie new map to given native context.
        Context::meta_map((*this).native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context)
    }
}

impl Factory {
    pub unsafe fn NewContextfulMap_DirectHandle_NativeContext_ExtendedMapKind_Inst(
        this: *mut Self,
        native_context: DirectHandle<NativeContext>,
        map_kind: ExtendedMapKind,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<ExtendedMap> {
        let meta_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::meta_map(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context),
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
    ) -> Handle<Map> {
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
    pub unsafe fn call(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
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
    ) -> Handle<Map> {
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
    /// Returns a deep copy of the JavaScript object.
    /// Properties and elements are copied too.
    pub unsafe fn CopyJSObject(this: *mut Self, source: DirectHandle<JSObject>) -> Handle<JSObject> {
        Self::CopyJSObjectWithAllocationSite(this, source, DirectHandle::<AllocationSite>::new())
    }
}

/// We can only clone regexps, normal objects, api objects, errors or arrays.
/// Copying anything else will break invariants.
#[inline]
pub unsafe fn IsCloneable(instance_type: InstanceType) -> bool {
    if IsJSApiObject_InstanceType(instance_type) {
        return true;
    }
    match instance_type {
        instance_types::JS_OBJECT_TYPE
        | instance_types::JS_ARRAY_TYPE
        | instance_types::JS_REG_EXP_TYPE
        | instance_types::JS_ERROR_TYPE
        | instance_types::JS_SPECIAL_API_OBJECT_TYPE
        | instance_types::WASM_GLOBAL_OBJECT_TYPE
        | instance_types::WASM_INSTANCE_OBJECT_TYPE
        | instance_types::WASM_MEMORY_OBJECT_TYPE
        | instance_types::WASM_MODULE_OBJECT_TYPE
        | instance_types::WASM_TABLE_OBJECT_TYPE => true,
        _ => false,
    }
}

impl Factory {
    /// Same as above, but also takes an AllocationSite to be recorded in the
    /// AllocationSiteCache.
    pub unsafe fn CopyJSObjectWithAllocationSite(
        this: *mut Self,
        source: DirectHandle<JSObject>,
        site: DirectHandle<AllocationSite>,
    ) -> Handle<JSObject> {
        let raw_map =
            HeapObject::map(source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        let instance_type = Map::instance_type(raw_map.op_arrow());
        rt::check!(IsCloneable(instance_type), V8_Fatal, c"IsCloneable(instance_type)");
        let object_size = Map::instance_size(raw_map.op_arrow());
        let raw_clone = HeapAllocator::AllocateRawWith::<1>(
            Self::allocator(this),
            object_size,
            allocation_type::kYoung,
            allocation_origin::kRuntime,
            kTaggedAligned,
            AllocationHint::new(),
        );
        Heap::CopyBlock(
            raw_clone.address(),
            HeapObject::address(source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(object_size as u32),
        );
        let clone = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                raw_clone,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        let elements = JSObject::elements(source.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Update elements if necessary.
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(elements.op_arrow()))
            > 0
        {
            let mut elem = internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::new();
            if HeapObject::map(elements.op_arrow() as *const HeapObject).base.base.op_eq::<1>(
                FactoryBase::<Self>::internal_fixed_cow_array_map_90923(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ) {
                elem = elements;
            } else if JSObject::HasDoubleElements(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_op_assign_T_758_80109::<
                    FixedDoubleArray,
                >(
                    &raw mut elem,
                    Self::CopyFixedDoubleArray(
                        this,
                        internal_handle_T_Isolate_ptr_72_3c72b::<FixedDoubleArray>(
                            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                                elements,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            Self::isolate(this),
                        ),
                    )
                    .internal_op_deref_const_a21ff(),
                );
            } else {
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_op_assign_T_758_80109::<FixedArray>(
                    &raw mut elem,
                    Self::CopyFixedArray(
                        this,
                        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                                elements,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            Self::isolate(this),
                        ),
                    )
                    .internal_op_deref_const_a21ff(),
                );
            }
            JSObject::set_elements(clone.internal_op_arrow_const_e867b().op_arrow(), elem, UPDATE_WRITE_BARRIER);
        }
        // Update properties if necessary.
        if JSReceiver::HasFastProperties(
            source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            let properties = JSReceiver::property_array(
                source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            );
            if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
                properties.op_arrow(),
            )) > 0
            {
                // TODO(gsathya): Do not copy hash code.
                let prop =
                    DirectHandle::<PropertyArray>::internal_new_T_674_f08ef(Self::CopyArrayWithMap_PropertyArray(
                        this,
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<PropertyArray>(
                            properties,
                            Self::isolate(this),
                        ),
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                            HeapObject::map(properties.op_arrow() as *const HeapObject),
                            Self::isolate(this),
                        ),
                        allocation_type::kYoung,
                    ));
                JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
                    clone.internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
                    internal_UncheckedCast_T_244_e8afd::<PropertyArray, Union_Smi_b316>(
                        prop.internal_op_deref_const_6bcd5(),
                    ),
                    kRelaxedStore,
                    UPDATE_WRITE_BARRIER,
                );
            }
        } else {
            let copied_properties =
                DirectHandle::<Object>::internal_new_T_674_84c5b::<FixedArray>(Self::CopyFixedArray(
                    this,
                    Handle::<FixedArray>::new_T_172::<NameDictionary>(internal_handle_T_Isolate_ptr_72_3c72b::<
                        NameDictionary,
                    >(
                        JSReceiver::property_dictionary(
                            source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                        ),
                        Self::isolate(this),
                    )),
                ));
            JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
                clone.internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
                internal_UncheckedCast_Tagged_Object_244_822fb::<Union_Smi_b316>(
                    copied_properties.internal_op_deref_const_1a7e3(),
                ),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if !site.is_null() {
            AllocationSiteCache::Update(
                Isolate::allocation_site_cache(Self::isolate(this)),
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(
                    clone.internal_op_deref_const_a21ff(),
                    SourceLocation::CurrentIfDebug(),
                ),
                site.internal_op_deref_const_6bcd5(),
            );
        }
        clone
    }
}

pub unsafe fn initialize_length<T: Copy>(array: internal_Tagged_c3d49<T, Tagged_HeapObject>, length: u32) {
    FixedArrayBase::set_length(array.op_arrow() as *mut FixedArrayBase, length);
}

pub unsafe fn initialize_length_TrustedFixedArray(
    array: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
    length: u32,
) {
    TrustedFixedArrayBase::set_length(array.op_arrow() as *mut TrustedFixedArrayBase, length);
}

pub unsafe fn initialize_length_PropertyArray(
    array: internal_Tagged_c3d49<PropertyArray, Tagged_HeapObject>,
    length: u32,
) {
    PropertyArray::initialize_length(array.op_arrow(), length);
}

#[inline]
pub unsafe fn InitEmbedderFields(
    obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    initial_value: Tagged_Object,
) {
    let mut i: i32 = 0;
    while i < JSObject::GetEmbedderFieldCount(obj.op_arrow()) {
        EmbedderDataSlot::Initialize(&mut EmbedderDataSlot::new(obj, i), initial_value);
        i = i.wrapping_add(1);
    }
}

impl Factory {
    pub unsafe fn CopyArrayWithMap_FixedArray(
        this: *mut Self,
        src: DirectHandle<FixedArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
            new_object,
            SourceLocation::CurrentIfDebug(),
        );
        initialize_length::<FixedArray>(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayWithMap_PropertyArray(
        this: *mut Self,
        src: DirectHandle<PropertyArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<PropertyArray> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyArray>(
            new_object,
            SourceLocation::CurrentIfDebug(),
        );
        initialize_length_PropertyArray(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        PropertyArray::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            len as i32,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<PropertyArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayWithMap_WeakFixedArray(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<WeakFixedArray> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakFixedArray>(
            new_object,
            SourceLocation::CurrentIfDebug(),
        );
        initialize_length::<WeakFixedArray>(result, len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_WeakFixedArray_MaybeObject::CopyElements_Tagged_WeakFixedArray(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<WeakFixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_FixedArray(
        this: *mut Self,
        src: DirectHandle<FixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            new_len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
            new_object,
            SourceLocation::CurrentIfDebug(),
        );
        initialize_length::<FixedArray>(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_FixedArray_Object::CopyElements_Tagged_FixedArray(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                result.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                old_len,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_PropertyArray(
        this: *mut Self,
        src: DirectHandle<PropertyArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<PropertyArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            new_len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<PropertyArray>(
            new_object,
            SourceLocation::CurrentIfDebug(),
        );
        initialize_length_PropertyArray(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        PropertyArray::CopyElements(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            old_len as i32,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_T::<CompressedObjectSlot>(
            PropertyArray::RawFieldOfElementAt(result.op_arrow(), old_len as i32).base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<PropertyArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_TrustedFixedArray(
        this: *mut Self,
        src: DirectHandle<TrustedFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            new_len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            SKIP_WRITE_BARRIER,
        );
        let result = TrustedCast_Tagged_HeapObject::<TrustedFixedArray>(new_object, SourceLocation::CurrentIfDebug());
        initialize_length_TrustedFixedArray(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_bb52::CopyElements_Tagged_TrustedFixedArray(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_bb52::internal_RawFieldOfElementAt_u32_const_29b33(
                result.op_arrow() as *const TaggedArrayBase_bb52,
                old_len,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<TrustedFixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyArrayAndGrow_WeakFixedArray(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<WeakFixedArray> {
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let new_len = old_len.wrapping_add(grow_by);
        // TODO(jgruber,v8:14345): Use T::Allocate instead.
        let new_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            new_len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            new_object.op_arrow(),
            Self::isolate(this),
            HeapObject::map(src.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakFixedArray>(
            new_object,
            SourceLocation::CurrentIfDebug(),
        );
        initialize_length::<WeakFixedArray>(result, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        TaggedArrayBase_WeakFixedArray_MaybeObject::CopyElements_Tagged_WeakFixedArray(
            Self::isolate(this),
            result,
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        // TODO(jgruber,v8:14345): Enable the static assert once all T's support it:
        // static_assert(T::kElementSize == kTaggedSize);
        MemsetTagged_T::<CompressedObjectSlot>(
            CompressedObjectSlot::new_T::<CompressedMaybeObjectSlot>(
                TaggedArrayBase_WeakFixedArray_MaybeObject::internal_RawFieldOfElementAt_u32_const_8fc37(
                    result.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    old_len,
                )
                .base,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            grow_by as usize,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<WeakFixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyFixedArrayWithMap(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        map: DirectHandle<Map>,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        Self::CopyArrayWithMap_FixedArray(this, array, map, allocation)
    }

    pub unsafe fn NewUninitializedWeakArrayList(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle<WeakArrayList> {
        if capacity == 0 {
            return FactoryBase::<Self>::internal_empty_weak_array_list_ac521(this as *mut FactoryBase<Self>);
        }
        let heap_object = FactoryBase::<Self>::internal_AllocateRawWeakArrayList_u32_AllocationType_df227(
            this as *mut FactoryBase<Self>,
            capacity,
            allocation,
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            heap_object.op_arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::internal_weak_array_list_map_2c39b(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff(),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakArrayList>(
            heap_object,
            SourceLocation::CurrentIfDebug(),
        );
        WeakArrayList::set_length(result.op_arrow(), 0);
        TaggedArrayBase_WeakArrayList_c721::internal_set_capacity_u32_21b2b(
            result.op_arrow() as *mut TaggedArrayBase_WeakArrayList_c721,
            capacity,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<WeakArrayList>(result, Self::isolate(this))
    }

    pub unsafe fn NewWeakArrayList(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<WeakArrayList> {
        let result = DirectHandle::<WeakArrayList>::internal_new_T_674_f08ef(Self::NewUninitializedWeakArrayList(
            this, capacity, allocation,
        ));
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakArrayList_c721::internal_RawFieldOfFirstElement_const_97ae5(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_WeakArrayList_c721,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            capacity as usize,
        );
        result
    }

    pub unsafe fn CopyFixedArrayAndGrow(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        Self::CopyArrayAndGrow_FixedArray(this, array, grow_by, allocation)
    }

    pub unsafe fn CopyTrustedFixedArrayAndGrow(
        this: *mut Self,
        array: DirectHandle<TrustedFixedArray>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<TrustedFixedArray> {
        Self::CopyArrayAndGrow_TrustedFixedArray(this, array, grow_by, allocation)
    }

    pub unsafe fn CopyWeakFixedArray(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
    ) -> DirectHandle<WeakFixedArray> {
        DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(Self::CopyArrayWithMap_WeakFixedArray(
            this,
            src,
            DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_weak_fixed_array_map_f38d9(
                this as *mut FactoryBase<Self>,
            )),
            allocation_type::kOld,
        ))
    }

    pub unsafe fn CopyWeakFixedArrayAndGrow(
        this: *mut Self,
        src: DirectHandle<WeakFixedArray>,
        grow_by: u32,
    ) -> DirectHandle<WeakFixedArray> {
        DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(Self::CopyArrayAndGrow_WeakFixedArray(
            this,
            src,
            grow_by,
            allocation_type::kOld,
        ))
    }

    pub unsafe fn CopyWeakArrayListAndGrow(
        this: *mut Self,
        src: DirectHandle<WeakArrayList>,
        grow_by: u32,
        allocation: AllocationType,
    ) -> Handle<WeakArrayList> {
        let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::capacity(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let new_capacity = old_capacity.wrapping_add(grow_by);
        let result = Self::NewUninitializedWeakArrayList(this, new_capacity, allocation);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let raw = result.internal_op_deref_const_a21ff();
        let old_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            src.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        WeakArrayList::set_length(raw.op_arrow(), old_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, raw.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        WeakArrayList::CopyElements(
            raw.op_arrow(),
            Self::isolate(this),
            0,
            src.internal_op_deref_const_6bcd5(),
            0,
            old_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakArrayList_c721::internal_RawFieldOfElementAt_u32_const_4093d(
                raw.op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                old_len,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            new_capacity.wrapping_sub(old_len) as usize,
        );
        result
    }

    pub unsafe fn CompactWeakArrayList(
        this: *mut Self,
        src: DirectHandle<WeakArrayList>,
        new_capacity: u32,
        allocation: AllocationType,
    ) -> DirectHandle<WeakArrayList> {
        let result = DirectHandle::<WeakArrayList>::internal_new_T_674_f08ef(Self::NewUninitializedWeakArrayList(
            this,
            new_capacity,
            allocation,
        ));
        // Copy the content.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let raw_src = src.internal_op_deref_const_6bcd5();
        let raw_result = result.internal_op_deref_const_6bcd5();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, raw_result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        let mut copy_to: u32 = 0;
        let length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(raw_src.op_arrow()));
        for i in 0..length {
            let element = WeakArrayList::Get(raw_src.op_arrow(), i);
            if element.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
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
        MemsetTagged_T::<CompressedMaybeObjectSlot>(
            TaggedArrayBase_WeakArrayList_c721::internal_RawFieldOfElementAt_u32_const_4093d(
                raw_result.op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                copy_to,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(Self::read_only_roots(this).undefined_value()),
            new_capacity.wrapping_sub(copy_to) as usize,
        );
        result
    }

    pub unsafe fn CopyPropertyArrayAndGrow(
        this: *mut Self,
        array: DirectHandle<PropertyArray>,
        grow_by: u32,
    ) -> DirectHandle<PropertyArray> {
        DirectHandle::<PropertyArray>::internal_new_T_674_f08ef(Self::CopyArrayAndGrow_PropertyArray(
            this,
            array,
            grow_by,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn CopyFixedArrayUpTo(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        new_len: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        if new_len == 0 {
            return FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>);
        }
        let heap_object = FactoryBase::<Self>::internal_AllocateRawFixedArray_u32_AllocationType_c83e3(
            this as *mut FactoryBase<Self>,
            new_len,
            allocation,
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        HeapObject::set_map_after_allocation::<Isolate>(
            heap_object.op_arrow(),
            Self::isolate(this),
            FactoryBase::<Self>::internal_fixed_array_map_3c2a8(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff(),
            SKIP_WRITE_BARRIER,
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
            heap_object,
            SourceLocation::CurrentIfDebug(),
        );
        FixedArrayBase::set_length(result.op_arrow() as *mut FixedArrayBase, new_len);
        // Copy the content.
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, result.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        FixedArray::CopyElements(
            result.op_arrow(),
            Self::isolate(this),
            0,
            array.internal_op_deref_const_6bcd5(),
            0,
            new_len,
            WriteBarrierModeScope::op_deref(&raw mut mode),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(result, Self::isolate(this))
    }

    pub unsafe fn CopyFixedArray(this: *mut Self, array: Handle<FixedArray>) -> Handle<FixedArray> {
        if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )) == 0
        {
            return array;
        }
        Self::CopyArrayWithMap_FixedArray(
            this,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(array),
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(array.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                Self::isolate(this),
            ),
            allocation_type::kYoung,
        )
    }

    pub unsafe fn CopyFixedDoubleArray(this: *mut Self, array: Handle<FixedDoubleArray>) -> Handle<FixedDoubleArray> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        if len == 0 {
            return array;
        }
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedDoubleArray>(
            FactoryBase::<Self>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                this as *mut FactoryBase<Self>,
                len,
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Heap::CopyBlock(
            HeapObject::address(result.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .wrapping_add(offset_of!(FixedDoubleArray, base.base.length_)),
            HeapObject::address(array.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .wrapping_add(offset_of!(FixedDoubleArray, base.base.length_)),
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
                (PrimitiveArrayBase_FixedDoubleArray_f64::internal_SizeFor_i32_1c1a1(len as i32) as usize)
                    .wrapping_sub(offset_of!(FixedDoubleArray, base.base.length_)) as u32,
            ),
        );
        result
    }

    /// Creates a new HeapNumber in read-only space if possible otherwise old
    /// space.
    pub unsafe fn NewHeapNumberForCodeAssembler(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let num = RootsTable::FindHeapNumber(Isolate::roots_table(Self::isolate(this)), value);
        if !num.base.is_null() {
            return num;
        }
        // Add known HeapNumber constants to the read only roots. This ensures
        // r/o snapshots to be deterministic.
        FactoryBase::<Self>::NewHeapNumber::<1>(this as *mut FactoryBase<Self>, value)
    }

    pub unsafe fn NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let mut scope = HandleScope::new(Self::isolate(this));
        let _scope = rt::guard(&raw mut scope);
        HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSObject>(
            &raw mut scope,
            ErrorUtils::MakeGenericError(Self::isolate(this), constructor, template_index, args, SKIP_NONE),
        )
    }

    /// Interface for creating error objects.
    pub unsafe fn NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        message: DirectHandle<String_>,
        mut options: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        // Construct a new error object. If an exception is thrown, use the exception
        // as the result.

        let no_caller = DirectHandle::<Object>::new();
        if options.is_null() {
            options = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>),
            );
        }
        ErrorUtils::Construct_FrameSkipMode(
            Self::isolate(this),
            constructor,
            DirectHandle::<Object>::new_T_669::<JSFunction>(constructor),
            DirectHandle::<Object>::new_T_669::<String_>(message),
            options,
            SKIP_NONE,
            no_caller,
            error_utils_stack_trace_collection::kEnabled,
        )
        .ToHandleChecked()
    }

    /// https://tc39.es/proposal-shadowrealm/#sec-create-type-error-copy
    pub unsafe fn ShadowRealmNewTypeErrorCopy(
        this: *mut Self,
        original: DirectHandle<Object>,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> DirectHandle<JSObject> {
        ErrorUtils::ShadowRealmConstructTypeErrorCopy(Self::isolate(this), original, template_index, args)
    }

    pub unsafe fn NewInvalidStringLengthError(this: *mut Self) -> DirectHandle<Object> {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            FatalNoSecurityImpact(c"Aborting on invalid string length".as_ptr(), rt::va!());
        }
        // Invalidate the "string length" protector.
        if Protectors::IsStringLengthOverflowLookupChainIntact(Self::isolate(this)) {
            Protectors::InvalidateStringLengthOverflowLookupChain(Self::isolate(this));
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(Self::NewRangeError(
            this,
            message_template::kInvalidStringLength,
        ))
    }

    pub unsafe fn NewSuppressedErrorAtDisposal(
        this: *mut Self,
        isolate: *mut Isolate,
        error: DirectHandle<Object>,
        suppressed_error: DirectHandle<Object>,
    ) -> DirectHandle<JSObject> {
        let err = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::NewSuppressedError(
            this,
            message_template::kSuppressedErrorDuringDisposal,
        ));
        JSObject::SetOwnPropertyIgnoreAttributes(
            err,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_error_string_08943(Isolate::factory(isolate) as *mut FactoryBase<Self>),
            ),
            error,
            DONT_ENUM,
        )
        .Assert();
        JSObject::SetOwnPropertyIgnoreAttributes(
            err,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_suppressed_string_a1418(
                    Isolate::factory(isolate) as *mut FactoryBase<Self>
                ),
            ),
            suppressed_error,
            DONT_ENUM,
        )
        .Assert();
        err
    }

    pub unsafe fn NewError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewEvalError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::eval_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewRangeError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::range_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewReferenceError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::reference_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewSyntaxError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::syntax_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewSuppressedError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::suppressed_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewTypeError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::type_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmCompileError(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::wasm_compile_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmLinkError(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::wasm_link_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmSuspendError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::wasm_suspend_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewWasmRuntimeError_Vector_const_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> Handle<JSObject> {
        let raw_native_context = Isolate::raw_native_context(Self::isolate(this));
        rt::check!(
            !raw_native_context.base.is_null(),
            V8_Fatal,
            c"Cannot create NAME##Error without a native_context."
        );
        let ctor_function = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            Context::wasm_runtime_error_function(raw_native_context.op_arrow() as *const Context),
            Self::isolate(this),
        );
        Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            this,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(ctor_function),
            template_index,
            args,
        )
    }

    pub unsafe fn NewFunctionPrototype(this: *mut Self, function: DirectHandle<JSFunction>) -> DirectHandle<JSObject> {
        // Make sure to use globals from the function's context, since the function
        // can be from a different context.
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::native_context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        let new_map: DirectHandle<Map> = if IsAsyncGeneratorFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )) {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                Context::async_generator_object_prototype_map(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                Self::isolate(this),
            )
        } else if IsResumableFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )) {
            // Generator and async function prototypes can share maps since they
            // don't have "constructor" properties.
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                Context::generator_object_prototype_map(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                Self::isolate(this),
            )
        } else {
            // Each function prototype gets a fresh map to avoid unwanted sharing of
            // maps between prototypes of different constructors.
            let object_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                Context::object_function(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
                Self::isolate(this),
            );
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                JSFunction::initial_map(object_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                Self::isolate(this),
            )
        };
        let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::NewJSObjectFromMap(
            this,
            new_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if !IsResumableFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )) {
            JSObject::AddProperty_DirectHandle_Name(
                Self::isolate(this),
                prototype,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Self>::internal_constructor_string_80644(this as *mut FactoryBase<Self>),
                ),
                DirectHandle::<Object>::new_T_669::<JSFunction>(function),
                DONT_ENUM,
            );
        }
        prototype
    }

    /// Create an External object for V8's external API.
    pub unsafe fn NewExternal(
        this: *mut Self,
        value: *mut rt::c_void,
        tag: ExternalPointerTag,
        allocation_type: AllocationType,
    ) -> Handle<JSObject> {
        let external = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSExternalObject>(
            Self::NewJSObjectFromMap(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_external_map_cca78(
                    this as *mut FactoryBase<Self>,
                )),
                allocation_type,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSExternalObject::init_value(
            external.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            tag,
            value,
        );
        Handle::<JSObject>::new_T_172::<JSExternalObject>(external)
    }

    /// Create a CppHeapExternal object for V8's external API.
    pub unsafe fn NewCppHeapExternal(
        this: *mut Self,
        allocation_type: AllocationType,
    ) -> Handle<CppHeapExternalObject> {
        let external = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CppHeapExternalObject>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(
                    FactoryBase::<Self>::internal_cpp_heap_external_map_86b41(this as *mut FactoryBase<Self>),
                ),
                allocation_type,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        CppHeapObjectWrapper::InitializeCppHeapWrapper(&mut CppHeapObjectWrapper::new_Tagged_CppHeapExternalObject(
            external,
        ));
        internal_handle_T_Isolate_ptr_72_3c72b::<CppHeapExternalObject>(external, Self::isolate(this))
    }

    pub unsafe fn NewCppGCManagedBase(this: *mut Self, allocation_type: AllocationType) -> Handle<CppGCManagedBase> {
        let managed = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CppGCManagedBase>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(
                    FactoryBase::<Self>::internal_cpp_gc_managed_base_map_38486(this as *mut FactoryBase<Self>),
                ),
                allocation_type,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::SetupLazilyInitializedCppHeapPointerField(
            managed.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManagedBase>(managed, Self::isolate(this))
    }

    /// Allocates a new code object and initializes it to point to the given
    /// off-heap entry point.
    ///
    /// Note it wouldn't be strictly necessary to create new Code objects, instead
    /// Code::instruction_start and instruction_stream could be reset. But creating
    /// a new Code object doesn't hurt much (it only makes mksnapshot slightly more
    /// expensive) and has real benefits:
    /// - it moves all special-casing to mksnapshot-time; at normal runtime, the
    ///   system only sees a) non-builtin Code objects (not in RO space, with
    ///   instruction_stream set) and b) builtin Code objects (maybe in RO space,
    ///   without instruction_stream set).
    /// - it's a convenient bottleneck to make the RO-space allocation decision.
    pub unsafe fn NewCodeObjectForEmbeddedBuiltin(
        this: *mut Self,
        code: DirectHandle<Code>,
        off_heap_entry: usize,
    ) -> DirectHandle<Code> {
        rt::check!(
            !Isolate::embedded_blob_code(Self::isolate(this)).is_null(),
            V8_Fatal,
            c"(isolate()->embedded_blob_code()) != nullptr"
        );
        let _cmp = CmpNEImpl_i32_u32(0, Isolate::embedded_blob_code_size(Self::isolate(this)));
        rt::check!(_cmp, V8_Fatal, c"0 != isolate()->embedded_blob_code_size()");
        rt::check!(
            Builtins::IsIsolateIndependentBuiltin(code.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"Builtins::IsIsolateIndependentBuiltin(*code)"
        );
        // .. because we don't explicitly initialize these flags:
        // This check would fail. We explicitly clear any existing position tables
        // below. Note this isn't strictly necessary - we could keep the position
        // tables if we'd properly allocate them into RO space when needed.
        // DCHECK_EQ(code->raw_position_table(), *empty_byte_array());

        // bytecode_offset_table=
        // source_position_table=
        let new_code_options = NewCodeOptions {
            kind: Code::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            builtin: Code::builtin_id(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            is_context_specialized: Code::is_context_specialized(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            is_turbofanned: Code::is_turbofanned(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            parameter_count: Code::parameter_count(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            instruction_size: Code::instruction_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            metadata_size: Code::metadata_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            inlined_bytecode_size: Code::inlined_bytecode_size(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            osr_offset: Code::osr_offset(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            handler_table_offset: Code::handler_table_offset(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            constant_pool_offset: Code::constant_pool_offset(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            code_comments_offset: Code::code_comments_offset(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            jump_table_info_offset: Code::jump_table_info_offset(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            unwinding_info_offset: Code::unwinding_info_offset(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            bytecode_or_interpreter_data: MaybeHandle_3b26::new(),
            deoptimization_data: MaybeHandle::<DeoptimizationData>::new(),
            bytecode_offset_table: MaybeHandle::<TrustedByteArray>::new(),
            source_position_table: MaybeHandle::<TrustedByteArray>::new(),
            instruction_stream: MaybeHandle::<InstructionStream>::new(),
            instruction_start: off_heap_entry,
        };
        let new_code = FactoryBase::<Self>::internal_NewCode_NewCodeOptions_ref_9361f(
            this as *mut FactoryBase<Self>,
            &raw const new_code_options,
        );
        DirectHandle::<Code>::internal_new_T_674_f08ef(new_code)
    }

    pub unsafe fn CopyBytecodeArray(
        this: *mut Self,
        source: DirectHandle<BytecodeArray>,
    ) -> DirectHandle<BytecodeArray> {
        // We don't validate bytecode when copying it, as we assume that the source
        // bytecode was verified before. This DCHECK makes this assumption explicit
        // (BytecodeArrays are unpublished until they are verified).
        rt::check!(
            ExposedTrustedObject::IsPublished(
                source.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const ExposedTrustedObject,
                IsolateForSandbox::new_Isolate(Self::isolate(this))
            ),
            V8_Fatal,
            c"source->IsPublished(isolate())"
        );
        let wrapper = FactoryBase::<Self>::internal_NewBytecodeWrapper_AllocationType_31b4e(
            this as *mut FactoryBase<Self>,
            allocation_type::kOld,
        );
        let size =
            BytecodeArray::SizeFor(BytecodeArray::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
        let copy = TrustedCast_Tagged_HeapObject::<BytecodeArray>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation_type::kTrusted, FactoryBase::<Self>::internal_bytecode_array_map_49089(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let raw_source = source.internal_op_deref_const_6bcd5();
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
        BytecodeArray::set_wrapper(copy.op_arrow(), wrapper.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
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
        BytecodeWrapper::set_bytecode(
            wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            copy,
            UPDATE_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<BytecodeArray>(copy, Self::isolate(this))
    }

    /// Allocates and initializes a new JavaScript object based on a
    /// constructor.
    /// JS objects are allocated in old space when allocated by the bootstrapper
    /// and runtime.
    pub unsafe fn NewJSObject(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        allocation: AllocationType,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        JSFunction::EnsureHasInitialMap(Self::isolate(this), constructor);
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        // NewJSObjectFromMap does not support creating dictionary mode objects. Need
        // to use NewSlowJSObjectFromMap instead.
        Self::NewJSObjectFromMap(
            this,
            map,
            allocation,
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type,
        )
    }

    /// JSObject without a prototype, in dictionary mode.
    pub unsafe fn NewSlowJSObjectWithNullProto(this: *mut Self) -> Handle<JSObject> {
        let result = Self::NewSlowJSObjectFromMap(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::slow_object_with_null_prototype_map(Self::isolate(
                this,
            ))),
        );
        result
    }

    /// JSObject without a prototype.
    pub unsafe fn NewJSObjectWithNullProto(this: *mut Self) -> Handle<JSObject> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(
                Isolate::object_function(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow(),
            ),
            Self::isolate(this),
        );
        let map_with_null_proto =
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::TransitionRootMapToPrototypeForNewObject(
                Self::isolate(this),
                map,
                DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
                    FactoryBase::<Self>::internal_null_value_df4cf(this as *mut FactoryBase<Self>),
                ),
            ));
        Self::NewJSObjectFromMap(
            this,
            map_with_null_proto,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    /// Global objects are allocated in old space and initialized based on a
    /// constructor.
    pub unsafe fn NewJSGlobalObject(this: *mut Self, constructor: DirectHandle<JSFunction>) -> Handle<JSGlobalObject> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        // Make sure no field properties are described in the initial map.
        // This guarantees us that normalizing the properties does not
        // require us to change property values to PropertyCells.
        // Make sure we don't have a ton of pre-allocated slots in the
        // global objects. They will be unused once we normalize the object.
        // Initial size of the backing store to avoid resize of the storage during
        // bootstrapping. The size differs between the JS global object ad the
        // builtins object.
        let initial_size: i32 = 64;
        // Allocate a dictionary object for backing storage.
        let at_least_space_for = Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .wrapping_mul(2)
            .wrapping_add(initial_size);
        let dictionary = BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_New_Isolate_Isolate_ptr_i32_AllocationType_MinimumCapacity__463f2(Self::isolate(this), at_least_space_for, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        // The global object might be created from an object template with accessors.
        // Fill these accessors into the dictionary.
        let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
            Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details =
                    DescriptorArray::GetDetails(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                // Only accessors are expected.
                let d = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                    property_kind::kAccessor,
                    details.attributes(),
                    property_cell_type::kMutable,
                    0,
                );
                let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                    DescriptorArray::GetKey(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                    Self::isolate(this),
                );
                let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    DescriptorArray::GetStrongValue(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                    Self::isolate(this),
                );
                let cell = DirectHandle::<PropertyCell>::internal_new_T_674_f08ef(Self::NewPropertyCell(
                    this,
                    name,
                    d,
                    value,
                    allocation_type::kOld,
                ));
                // |dictionary| already contains enough space for all properties.
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new::<MaybeHandle<GlobalDictionary>>(&mut BaseNameDictionary::<
                        GlobalDictionary,
                        GlobalDictionaryShape,
                    >::Add_Handle_Handle_GlobalDictionary(
                        Self::isolate(this),
                        dictionary,
                        name,
                        DirectHandle::<Object>::new_T_669::<PropertyCell>(cell),
                        d,
                        std::ptr::null_mut::<InternalIndex>(),
                    ))];
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Allocate the global object and initialize it with the backing store.
        let global = Handle::<JSGlobalObject>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSGlobalObject>(
                Self::New(this, map, allocation_type::kOld),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        Self::InitializeJSObjectFromMap(
            this,
            map.internal_op_deref_const_6bcd5(),
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalObject>(
                global.internal_op_deref_const_a21ff(),
            ),
            optional_cd02::new_Tagged_GlobalDictionary_0(dictionary.internal_op_deref_const_a21ff()),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        // Create a new map for the global object.
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyDropDescriptors(Self::isolate(this), map));
        let raw_map = new_map.internal_op_deref_const_6bcd5();
        Map::set_may_have_interesting_properties(raw_map.op_arrow(), true);
        Map::set_is_dictionary_map(raw_map.op_arrow(), true);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), raw_map);
        }
        // Set up the global object as a normalized object.
        JSGlobalObject::set_global_dictionary(
            global.internal_op_arrow_const_e867b().op_arrow(),
            dictionary.internal_op_deref_const_a21ff(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            global.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            Self::isolate(this),
            raw_map,
            kReleaseStore,
        );
        // Make sure result is a global object with properties in dictionary.
        global
    }

    /// Initializes a JSObject based on its map.
    pub unsafe fn InitializeJSObjectFromMap(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        mut maybe_properties: optional_cd02,
        new_js_object_type: NewJSObjectType,
    ) {
        if !maybe_properties.base.base.base.base.base.__Cr_has_value_const_bef97() {
            JSReceiver::set_raw_properties_or_hash(
                obj.op_arrow() as *mut JSReceiver,
                internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<FixedArray>(
                    FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                        .internal_op_deref_const_a21ff(),
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
                obj.op_arrow() as *mut JSReceiver,
                internal_UncheckedCast_T_244_4cac1::<Union_Smi_b316, Union_Smi_b316>(*optional_cd02::__Cr_value_f7c19(
                    &raw mut maybe_properties,
                )),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        JSObject::initialize_elements(obj.op_arrow());
        // TODO(1240798): Initialize the object's body using valid initial values
        // according to the object's initial map.  For example, if the map's
        // instance type is JS_ARRAY_TYPE, the length field should be initialized
        // to a number (e.g. Smi::zero()) and the elements initialized to a
        // fixed array (e.g. Heap::empty_fixed_array()).  Currently, the object
        // verification code has to cope with (temporarily) invalid objects.  See
        // for example, JSArray::JSArrayVerify).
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

    /// Initializes JSObject body starting at given offset.
    pub unsafe fn InitializeJSObjectBody(
        this: *mut Self,
        obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        start_offset: i32,
        new_js_object_type: NewJSObjectType,
    ) {
        if start_offset == Map::instance_size(map.op_arrow()) {
            return;
        }
        // We cannot always fill with one_pointer_filler_map because objects
        // created from API functions expect their embedder fields to be initialized
        // with undefined_value.
        // Pre-allocated fields need to be initialized with undefined_value as well
        // so that object accesses before the constructor completes (e.g. in the
        // debugger) will not cause a crash.

        // In case of Array subclassing the |map| could already be transitioned
        // to different elements kind from the initial map on which we track slack.
        let in_progress = Map::IsInobjectSlackTrackingInProgress(map.op_arrow());
        JSObject::InitializeBody(obj.op_arrow(), map, start_offset, in_progress, new_js_object_type);
        if in_progress {
            Map::InobjectSlackTrackingStep(Map::FindRootMap(map.op_arrow()).op_arrow(), Self::isolate(this));
        }
    }

    /// Allocates and initializes a new JavaScript object based on a map.
    /// Passing an allocation site means that the object will be tracked in the
    /// allocation site cache.
    /// JS objects are allocated in old space when allocated by the bootstrapper
    /// and runtime.
    pub unsafe fn NewJSObjectFromMap(
        this: *mut Self,
        map: DirectHandle<Map>,
        allocation: AllocationType,
        maybe_allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        // JSFunctions should be allocated using AllocateFunction to be
        // properly initialized.
        // Both types of global objects should be allocated using
        // AllocateGlobalObject to be properly initialized.
        let js_obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
            Self::New(this, map, allocation),
            SourceLocation::CurrentIfDebug(),
        );
        let mut allocation_site = DirectHandle::<AllocationSite>::new();
        if allocation == allocation_type::kYoung
            && maybe_allocation_site.internal_To_T_const_289_0bbc7(&raw mut allocation_site)
        {
            AllocationSiteCache::Update(
                Isolate::allocation_site_cache(Self::isolate(this)),
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(js_obj, SourceLocation::CurrentIfDebug()),
                allocation_site.internal_op_deref_const_6bcd5(),
            );
        }
        Self::InitializeJSObjectFromMap(
            this,
            map.internal_op_deref_const_6bcd5(),
            js_obj,
            optional_cd02::__Cr_new_0c043(),
            new_js_object_type,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<JSObject>(js_obj, Self::isolate(this))
    }

    /// Like NewJSObjectFromMap, but includes allocating a properties dictionary.);
    pub unsafe fn NewSlowJSObjectFromMap_i32(
        this: *mut Self,
        map: DirectHandle<Map>,
        capacity: i32,
        allocation: AllocationType,
        allocation_site: MaybeDirectHandle<AllocationSite>,
        new_js_object_type: NewJSObjectType,
    ) -> Handle<JSObject> {
        let object_properties =
            DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<NameDictionary>(NameDictionary::New_Isolate(
                Self::isolate(this),
                capacity,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let js_object = Self::NewJSObjectFromMap(this, map, allocation, allocation_site, new_js_object_type);
        JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
            js_object.internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<Union_Smi_b316>(
                object_properties.internal_op_deref_const_e170f(),
            ),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        js_object
    }

    pub unsafe fn NewSlowJSObjectFromMap(this: *mut Self, map: DirectHandle<Map>) -> Handle<JSObject> {
        Self::NewSlowJSObjectFromMap_i32(
            this,
            map,
            NameDictionary::kInitialCapacity,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
    }

    /// Allocates and initializes a new JavaScript object with the given
    /// {prototype} and {properties}. The newly created object will be
    /// in dictionary properties mode. The {elements} can either be the
    /// empty fixed array, in which case the resulting object will have
    /// fast elements, or a NumberDictionary, in which case the resulting
    /// object will have dictionary elements.
    pub unsafe fn NewSlowJSObjectWithPropertiesAndElements(
        this: *mut Self,
        prototype: DirectHandle_JSPrototype,
        properties: DirectHandle<HeapObject>,
        elements: DirectHandle<FixedArrayBase>,
    ) -> DirectHandle<JSObject> {
        let mut object_map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            Isolate::slow_object_with_object_prototype_map(Self::isolate(this)),
        );
        if Map::prototype(object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(prototype.internal_op_deref_const_5a375().base.base)
        {
            object_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::TransitionRootMapToPrototypeForNewObject(
                Self::isolate(this),
                object_map,
                prototype,
            ));
        }
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::NewJSObjectFromMap(
            this,
            object_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSReceiver::set_raw_properties_or_hash(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<Union_Smi_b316>(
                properties.internal_op_deref_const_e170f(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        if elements
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_ne::<1>(Self::read_only_roots(this).empty_fixed_array().base.base.base)
        {
            object_map = JSObject::GetElementsTransitionMap(Self::isolate(this), object, DICTIONARY_ELEMENTS);
            JSObject::MigrateToMap(Self::isolate(this), object, object_map, 0);
            JSObject::set_elements(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                elements.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
        object
    }

    /// Create a JSArray with a specified length and elements initialized
    /// according to the specified mode.
    pub unsafe fn NewJSArray_ElementsKind(
        this: *mut Self,
        elements_kind: ElementsKind,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        if capacity == 0 {
            return Self::NewJSArrayWithElements_u32(
                this,
                DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                    FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>),
                ),
                elements_kind,
                length,
                allocation,
            );
        }
        let mut inner_scope = HandleScope::new(Self::isolate(this));
        let _inner_scope = rt::guard(&raw mut inner_scope);
        let elms = Self::NewJSArrayStorage(this, elements_kind, capacity, mode);
        HandleScope::internal_CloseAndEscape_T_254_d0f9d::<JSArray>(
            &raw mut inner_scope,
            Self::NewJSArrayWithUnverifiedElements(this, elms, elements_kind, length, allocation),
        )
    }

    /// Create a JSArray with the given elements.
    pub unsafe fn NewJSArrayWithElements_u32(
        this: *mut Self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        let array = Self::NewJSArrayWithUnverifiedElements(this, elements, elements_kind, length, allocation);
        array
    }

    /// Creates a new JSArray with the given backing storage. Performs no
    /// verification of the backing storage because it may not yet be filled.
    pub unsafe fn NewJSArrayWithUnverifiedElements(
        this: *mut Self,
        elements: DirectHandle<FixedArrayBase>,
        elements_kind: ElementsKind,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        let native_context = Isolate::raw_native_context(Self::isolate(this));
        let mut map = Context::GetInitialJSArrayMap(native_context.op_arrow() as *const Context, elements_kind);
        if map.base.is_null() {
            let array_function = Context::array_function(native_context.op_arrow() as *const Context);
            map = JSFunction::initial_map(array_function.op_arrow());
        }
        Self::NewJSArrayWithUnverifiedElements_DirectHandle_Map(
            this,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(map, Self::isolate(this)),
            elements,
            length,
            allocation,
        )
    }

    pub unsafe fn NewJSArrayWithUnverifiedElements_DirectHandle_Map(
        this: *mut Self,
        map: DirectHandle<Map>,
        elements: DirectHandle<FixedArrayBase>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<JSArray> {
        let array = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSArray>(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw = array.internal_op_deref_const_a21ff();
        JSObject::set_elements(
            raw.op_arrow() as *mut JSObject,
            elements.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        JSArray::set_length(raw.op_arrow(), Smi::FromUInt(length));
        array
    }

    pub unsafe fn NewJSArrayForTemplateLiteralArray(
        this: *mut Self,
        cooked_strings: DirectHandle<FixedArray>,
        raw_strings: DirectHandle<FixedArray>,
        function_literal_id: i32,
        slot_id: i32,
    ) -> DirectHandle<JSArray> {
        let raw_strings_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            raw_strings.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let raw_object = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Self::NewJSArrayWithElements_u32(
            this,
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(raw_strings),
            PACKED_ELEMENTS,
            raw_strings_len,
            allocation_type::kOld,
        ));
        Maybe::<bool>::v8_ToChecked_const_dd023(&JSReceiver::SetIntegrityLevel(
            Self::isolate(this),
            DirectHandle::<JSReceiver>::new_T_669::<JSArray>(raw_object),
            FROZEN,
            kThrowOnError,
        ));
        let native_context =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(Self::isolate(this)));
        let cooked_strings_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                cooked_strings.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        let template_object = internal_Cast_T_SourceLocation_520_d4b93::<JSArray, TemplateLiteralObject>(
            Self::NewJSArrayWithUnverifiedElements_DirectHandle_Map(
                this,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    Context::js_array_template_literal_object_map(
                        native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    ),
                    Self::isolate(this),
                ),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(cooked_strings),
                cooked_strings_len,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw_template_object = template_object.internal_op_deref_const_a21ff();
        TemplateLiteralObject::set_raw(
            raw_template_object.op_arrow(),
            raw_object.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        TemplateLiteralObject::set_function_literal_id(raw_template_object.op_arrow(), function_literal_id);
        TemplateLiteralObject::set_slot_id(raw_template_object.op_arrow(), slot_id);
        DirectHandle::<JSArray>::internal_new_T_674_84c5b::<TemplateLiteralObject>(template_object)
    }

    pub unsafe fn NewJSArrayStorage_DirectHandle_JSArray(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) {
        if capacity == 0 {
            let raw = array.internal_op_deref_const_6bcd5();
            JSArray::set_length(raw.op_arrow(), Smi::zero());
            JSObject::set_elements(
                raw.op_arrow() as *mut JSObject,
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                    FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                        .internal_op_deref_const_a21ff(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let _inner_scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let elms = Self::NewJSArrayStorage(
            this,
            JSObject::GetElementsKind(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
            capacity,
            mode,
        );
        let raw = array.internal_op_deref_const_6bcd5();
        JSObject::set_elements(
            raw.op_arrow() as *mut JSObject,
            elms.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        JSArray::set_length(raw.op_arrow(), Smi::FromUInt(length));
    }

    /// Creates the backing storage for a JSArray. This handle must be discarded
    /// before returning the JSArray reference to code outside Factory, which might
    /// decide to left-trim the backing store. To avoid unnecessary HandleScopes,
    /// this method requires capacity greater than zero.
    pub unsafe fn NewJSArrayStorage(
        this: *mut Self,
        elements_kind: ElementsKind,
        capacity: u32,
        mode: ArrayStorageAllocationMode,
    ) -> DirectHandle<FixedArrayBase> {
        let elms: DirectHandle<FixedArrayBase> = if IsDoubleElementsKind(elements_kind) {
            if mode == array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS {
                DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(
                    FactoryBase::<Self>::internal_NewFixedDoubleArray_u32_AllocationType_461a8(
                        this as *mut FactoryBase<Self>,
                        capacity,
                        allocation_type::kYoung,
                    ),
                )
            } else {
                Self::NewFixedDoubleArrayWithHoles(this, capacity)
            }
        } else if mode == array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS {
            DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                FactoryBase::<Self>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    this as *mut FactoryBase<Self>,
                    capacity,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            )
        } else {
            DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                FactoryBase::<Self>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    this as *mut FactoryBase<Self>,
                    capacity,
                    allocation_type::kYoung,
                ),
            )
        };
        elms
    }

    pub unsafe fn NewJSWeakMap(this: *mut Self) -> Handle<JSWeakMap> {
        let native_context = Isolate::raw_native_context(Self::isolate(this));
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(Context::js_weak_map_fun(native_context.op_arrow() as *const Context).op_arrow()),
            Self::isolate(this),
        );
        let weakmap = Handle::<JSWeakMap>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSWeakMap>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                )
                .internal_op_deref_const_a21ff(),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        {
            // Do not leak handles for the hash table, it would make entries strong.
            let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
            JSWeakCollection::Initialize(
                DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>(weakmap),
                Self::isolate(this),
            );
        }
        weakmap
    }

    pub unsafe fn NewJSModuleNamespace(this: *mut Self) -> DirectHandle<JSModuleNamespace> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::js_module_namespace_map(Self::isolate(this)));
        let module_namespace =
            DirectHandle::<JSModuleNamespace>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSModuleNamespace,
            >(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        let index = FieldIndex::ForDescriptor(
            map.internal_op_deref_const_6bcd5(),
            InternalIndex::new(JSModuleNamespace::kToStringTagIndex as usize),
        );
        JSObject::FastPropertyAtPut(
            module_namespace.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).Module_string().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        module_namespace
    }

    pub unsafe fn NewJSDeferredModuleNamespace(this: *mut Self) -> DirectHandle<JSDeferredModuleNamespace> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::js_deferred_module_namespace_map(
            Self::isolate(this),
        ));
        let deferred_namespace = DirectHandle::<JSDeferredModuleNamespace>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSDeferredModuleNamespace>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let index = FieldIndex::ForDescriptor(
            map.internal_op_deref_const_6bcd5(),
            InternalIndex::new(JSModuleNamespace::kToStringTagIndex as usize),
        );
        JSObject::FastPropertyAtPut(
            deferred_namespace.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSObject,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).Deferred_Module_string().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        deferred_namespace
    }

    pub unsafe fn NewJSWrappedFunction(
        this: *mut Self,
        creation_context: DirectHandle<NativeContext>,
        target: DirectHandle<Object>,
    ) -> DirectHandle<JSWrappedFunction> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                Context::GetNoCell(
                    creation_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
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
        let wrapped =
            DirectHandle::<JSWrappedFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSWrappedFunction,
            >(
                Self::NewJSObjectFromMap(
                    Isolate::factory(Self::isolate(this)),
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        // 5. Set wrapped.[[WrappedTargetFunction]] to Target.
        JSWrappedFunction::set_wrapped_target_function(
            wrapped.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<JSCallable>(
                target.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 6. Set wrapped.[[Realm]] to callerRealm.
        JSWrappedFunction::set_context(
            wrapped.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            creation_context.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // TODO(v8:11989): https://github.com/tc39/proposal-shadowrealm/pull/348

        wrapped
    }

    pub unsafe fn NewJSGeneratorObject(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<JSGeneratorObject> {
        JSFunction::EnsureHasInitialMap(Self::isolate(this), function);
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        DirectHandle::<JSGeneratorObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSGeneratorObject,
        >(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn NewJSDisposableStackBase(this: *mut Self) -> DirectHandle<JSDisposableStackBase> {
        let native_context =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(Self::isolate(this)));
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::js_disposable_stack_map(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            Self::isolate(this),
        );
        let disposable_stack = DirectHandle::<JSDisposableStackBase>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSDisposableStackBase>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        JSDisposableStackBase::set_status(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSDisposableStackBase_Status::new(0),
        );
        disposable_stack
    }

    pub unsafe fn NewJSSyncDisposableStack(
        this: *mut Self,
        map: DirectHandle<Map>,
    ) -> DirectHandle<JSSyncDisposableStack> {
        let disposable_stack = DirectHandle::<JSSyncDisposableStack>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSSyncDisposableStack>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        JSDisposableStackBase::set_status(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
            JSDisposableStackBase_Status::new(0),
        );
        disposable_stack
    }

    pub unsafe fn NewJSAsyncDisposableStack(
        this: *mut Self,
        map: DirectHandle<Map>,
    ) -> DirectHandle<JSAsyncDisposableStack> {
        let disposable_stack = DirectHandle::<JSAsyncDisposableStack>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSAsyncDisposableStack>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        JSDisposableStackBase::set_status(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSDisposableStackBase,
            JSDisposableStackBase_Status::new(0),
        );
        disposable_stack
    }

    pub unsafe fn NewSourceTextModule(
        this: *mut Self,
        sfi: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<SourceTextModule> {
        let module_info = DirectHandle::<SourceTextModuleInfo>::internal_new_T_Isolate_ptr_439a9(
            ScopeInfo::ModuleDescriptorInfo(
                SharedFunctionInfo::scope_info(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            Self::isolate(this),
        );
        let exports = DirectHandle::<ObjectHashTable>::internal_new_T_674_f08ef(HashTable::<
            ObjectHashTable,
            ObjectHashTableShape,
        >::New::<
            { internal_kMaxCapacity_4b0f4 },
            { kEntrySize },
            { kElementsStartIndex },
        >(
            Self::isolate(this),
            SourceTextModuleInfo::RegularExportCount(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let regular_exports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                this as *mut FactoryBase<Self>,
                SourceTextModuleInfo::RegularExportCount(
                    module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let regular_imports_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                SourceTextModuleInfo::regular_imports(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const FixedArrayBase,
            ));
        let regular_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                this as *mut FactoryBase<Self>,
                regular_imports_len,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let requested_modules_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                SourceTextModuleInfo::module_requests(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const FixedArrayBase,
            ));
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(if requested_modules_length > 0 {
            FactoryBase::<Self>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                this as *mut FactoryBase<Self>,
                requested_modules_length,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
        } else {
            FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
        });
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let module = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SourceTextModule>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(
                    FactoryBase::<Self>::internal_source_text_module_map_4bb2f(this as *mut FactoryBase<Self>),
                ),
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        SourceTextModule::set_code(
            module.op_arrow(),
            internal_Tagged_351e1::<Union_1fd9, Tagged_HeapObject>::internal_new_T_674_418ab::<SharedFunctionInfo>(
                sfi.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Module::set_status(module.op_arrow() as *mut Module, Module::kUnlinked);
        Module::set_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_exports(
            module.op_arrow() as *mut Module,
            exports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        SourceTextModule::set_regular_exports(
            module.op_arrow(),
            regular_exports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        SourceTextModule::set_regular_imports(
            module.op_arrow(),
            regular_imports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Module::set_hash(
            module.op_arrow() as *mut Module,
            Isolate::GenerateIdentityHash(Self::isolate(this), Smi::kMaxValue as u32),
        );
        SourceTextModule::set_requested_modules(
            module.op_arrow(),
            requested_modules.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Module::set_exception(
            module.op_arrow() as *mut Module,
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        Module::set_top_level_capability(
            module.op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_import_meta(
            module.op_arrow(),
            Tagged_Union_TheHole_JSObject::internal_new_T_674_75701::<TheHole>(roots.the_hole_value()),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_dfs_index(module.op_arrow(), -1);
        SourceTextModule::set_dfs_ancestor_index(module.op_arrow(), -1);
        SourceTextModule::set_flags(module.op_arrow(), SourceTextModule_Flags::new(0));
        SourceTextModule::set_has_toplevel_await(
            module.op_arrow(),
            IsModuleWithTopLevelAwait(SharedFunctionInfo::kind(
                sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
        );
        SourceTextModule::set_async_evaluation_ordinal(module.op_arrow(), SourceTextModule::kNotAsyncEvaluated);
        SourceTextModule::set_cycle_root(
            module.op_arrow(),
            Tagged_Union_SourceTextModule_TheHole::internal_new_T_674_75701::<TheHole>(roots.the_hole_value()),
            SKIP_WRITE_BARRIER,
        );
        SourceTextModule::set_async_parent_modules(
            module.op_arrow(),
            internal_Tagged_c3d49::<ArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<ArrayList>(
                roots.empty_array_list(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        SourceTextModule::set_pending_async_dependencies(module.op_arrow(), 0);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SourceTextModule>(module, Self::isolate(this))
    }

    pub unsafe fn NewSyntheticModule(
        this: *mut Self,
        module_name: DirectHandle<String_>,
        export_names: DirectHandle<FixedArray>,
        evaluation_steps: Option<unsafe fn(usize, usize) -> MaybeLocal<crate::include::v8_promise::Promise>>,
        host_defined_options: DirectHandle<Object>,
    ) -> Handle<SyntheticModule> {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let exports_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            export_names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let exports =
            DirectHandle::<ObjectHashTable>::internal_new_T_674_f08ef(
                HashTable::<ObjectHashTable, ObjectHashTableShape>::New::<
                    { internal_kMaxCapacity_4b0f4 },
                    { kEntrySize },
                    { kElementsStartIndex },
                >(
                    Self::isolate(this), exports_len, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY
                ),
            );
        let evaluation_steps_foreign = DirectHandle::<Foreign>::internal_new_T_674_f08ef(Self::NewForeign::<82>(
            this,
            rt::fn_address(evaluation_steps),
            allocation_type::kYoung,
        ));
        let module = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SyntheticModule>(
            Self::New(
                this,
                DirectHandle::<Map>::internal_new_T_674_f08ef(
                    FactoryBase::<Self>::internal_synthetic_module_map_005bd(this as *mut FactoryBase<Self>),
                ),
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
            Tagged_Union_Cell_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        Module::set_deferred_module_namespace(
            module.op_arrow() as *mut Module,
            Tagged_Union_Cell_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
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
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        SyntheticModule::set_name(module.op_arrow(), module_name.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        SyntheticModule::set_export_names(
            module.op_arrow(),
            export_names.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Module::set_exports(
            module.op_arrow() as *mut Module,
            exports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        SyntheticModule::set_evaluation_steps(
            module.op_arrow(),
            evaluation_steps_foreign.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        SyntheticModule::set_host_defined_options(
            module.op_arrow(),
            host_defined_options.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<SyntheticModule>(module, Self::isolate(this))
    }

    pub unsafe fn NewJSArrayBuffer(
        this: *mut Self,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
        allocation: AllocationType,
    ) -> Handle<JSArrayBuffer> {
        let _backing_store = rt::guard(&raw mut backing_store);
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                        as *const Context,
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        let mut resizable_by_js = StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false);
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&BackingStore::is_resizable_by_js(
            backing_store.op_arrow(),
        )) {
            resizable_by_js = StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true);
        }
        let result = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSArrayBuffer>(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation,
                MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSArrayBuffer::Setup(
            result.internal_op_arrow_const_e867b().op_arrow(),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            resizable_by_js,
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
            Self::isolate(this),
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(JSArrayBuffer::kNoView),
        );
        result
    }

    pub unsafe fn NewJSArrayBufferAndBackingStore(
        this: *mut Self,
        byte_length: usize,
        initialized: StrongAlias<InitializedFlagTag, bool>,
        allocation: AllocationType,
    ) -> MaybeHandle<JSArrayBuffer> {
        Self::NewJSArrayBufferAndBackingStore_usize(
            this,
            byte_length,
            byte_length,
            initialized,
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
            allocation,
        )
    }

    pub unsafe fn NewJSArrayBufferAndBackingStore_usize(
        this: *mut Self,
        byte_length: usize,
        max_byte_length: usize,
        initialized: StrongAlias<InitializedFlagTag, bool>,
        resizable: StrongAlias<ResizableFlagTag, bool>,
        allocation: AllocationType,
    ) -> MaybeHandle<JSArrayBuffer> {
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        let _backing_store = rt::guard(&raw mut backing_store);
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const resizable) {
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
            .v8_IsNothing_const_179c1()
            {
                return MaybeHandle::<JSArrayBuffer>::new();
            }
            __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::isolate(this),
                    byte_length,
                    max_byte_length,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
                ))
                .0,
            );
            if !backing_store.to_bool() {
                return MaybeHandle::<JSArrayBuffer>::new();
            }
        } else if byte_length > 0 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::isolate(this),
                    byte_length,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    initialized,
                ))
                .0,
            );
            if !backing_store.to_bool() {
                return MaybeHandle::<JSArrayBuffer>::new();
            }
        }
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(
                Context::array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                        as *const Context,
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        let array_buffer = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSArrayBuffer>(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation,
                MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSArrayBuffer::Setup(
            array_buffer.internal_op_arrow_const_e867b().op_arrow(),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            resizable,
            shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(&raw mut backing_store),
            Self::isolate(this),
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(JSArrayBuffer::kNoView),
        );
        MaybeHandle::<JSArrayBuffer>::new_T_39::<JSArrayBuffer>(array_buffer)
    }

    pub unsafe fn NewJSSharedArrayBuffer(
        this: *mut Self,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
    ) -> Handle<JSArrayBuffer> {
        let _backing_store = rt::guard(&raw mut backing_store);
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(
                Context::shared_array_buffer_fun(
                    Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                        as *const Context,
                )
                .op_arrow(),
            ),
            Self::isolate(this),
        );
        let result = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSArrayBuffer>(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let resizable: StrongAlias<ResizableFlagTag, bool> = if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(
            &BackingStore::is_resizable_by_js(backing_store.op_arrow()),
        ) {
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true)
        } else {
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false)
        };
        JSArrayBuffer::Setup(
            result.internal_op_arrow_const_e867b().op_arrow(),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
            resizable,
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
            Self::isolate(this),
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(JSArrayBuffer::kNoView),
        );
        result
    }

    pub unsafe fn NewJSIteratorResult(
        this: *mut Self,
        value: DirectHandle<Object>,
        done: bool,
    ) -> DirectHandle<JSIteratorResult> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::iterator_result_map(
                Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
            Self::isolate(this),
        );
        let js_iter_result =
            DirectHandle::<JSIteratorResult>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSIteratorResult,
            >(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        let raw = js_iter_result.internal_op_deref_const_6bcd5();
        JSIteratorResult::set_value(raw.op_arrow(), value.internal_op_deref_const_1a7e3(), SKIP_WRITE_BARRIER);
        JSIteratorResult::set_done(
            raw.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Self>::internal_ToBoolean_bool_3796a(this as *mut FactoryBase<Self>, done)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            SKIP_WRITE_BARRIER,
        );
        js_iter_result
    }

    pub unsafe fn NewJSAsyncFromSyncIterator(
        this: *mut Self,
        sync_iterator: DirectHandle<JSReceiver>,
        next: DirectHandle<Object>,
    ) -> DirectHandle<JSAsyncFromSyncIterator> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::async_from_sync_iterator_map(
                Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
            Self::isolate(this),
        );
        let iterator = DirectHandle::<JSAsyncFromSyncIterator>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSAsyncFromSyncIterator>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let raw = iterator.internal_op_deref_const_6bcd5();
        JSAsyncFromSyncIterator::set_sync_iterator(
            raw.op_arrow(),
            sync_iterator.internal_op_deref_const_6bcd5(),
            SKIP_WRITE_BARRIER,
        );
        JSAsyncFromSyncIterator::set_next(raw.op_arrow(), next.internal_op_deref_const_1a7e3(), SKIP_WRITE_BARRIER);
        iterator
    }

    pub unsafe fn NewJSMap(this: *mut Self) -> DirectHandle<JSMap> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::js_map_map(
                Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
            Self::isolate(this),
        );
        let js_map = DirectHandle::<JSMap>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSMap,
        >(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        JSMap::Initialize(js_map, Self::isolate(this));
        js_map
    }

    pub unsafe fn NewJSSet(this: *mut Self) -> DirectHandle<JSSet> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::js_set_map(
                Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
            Self::isolate(this),
        );
        let js_set = DirectHandle::<JSSet>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSObject,
            JSSet,
        >(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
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
        map: DirectHandle<Map>,
        elements: DirectHandle<FixedArrayBase>,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        byte_length: usize,
    ) -> Handle<JSArrayBufferView> {
        if !IsRabGsabTypedArrayElementsKind(Map::elements_kind(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            let _cmp = CmpLEImpl_usize_usize(
                byte_length,
                JSArrayBuffer::GetByteLength(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"byte_length <= buffer->GetByteLength()");
            let _cmp = CmpLEImpl_usize_usize(
                byte_offset,
                JSArrayBuffer::GetByteLength(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"byte_offset <= buffer->GetByteLength()");
            let _cmp = CmpLEImpl_usize_usize(
                byte_offset.wrapping_add(byte_length),
                JSArrayBuffer::GetByteLength(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"byte_offset + byte_length <= buffer->GetByteLength()");
        }
        let array_buffer_view = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSArrayBufferView>(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw = array_buffer_view.internal_op_deref_const_a21ff();
        JSObject::set_elements(
            raw.op_arrow() as *mut JSObject,
            elements.internal_op_deref_const_6bcd5(),
            SKIP_WRITE_BARRIER,
        );
        JSArrayBufferView::set_buffer(raw.op_arrow(), buffer.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
        JSArrayBufferView::set_byte_offset(raw.op_arrow(), byte_offset);
        JSArrayBufferView::set_byte_length(raw.op_arrow(), byte_length);
        JSArrayBufferView::set_bit_field(raw.op_arrow(), JSArrayBufferView_Bits::new(0));
        JSArrayBuffer::AttachView(
            buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            array_buffer_view.internal_op_deref_const_a21ff(),
        );
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        InitEmbedderFields(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSArrayBufferView>(raw),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
        array_buffer_view
    }

    /// Creates a new JSTypedArray with the specified buffer.
    pub unsafe fn NewJSTypedArray(
        this: *mut Self,
        type_: ExternalArrayType,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        mut length: usize,
        is_length_tracking: bool,
    ) -> Handle<JSTypedArray> {
        let mut element_size: usize = 0;
        let mut elements_kind: ElementsKind = 0;
        JSTypedArray::ForFixedTypedArray(type_, &raw mut element_size, &raw mut elements_kind);
        let is_backed_by_rab = *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
            buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let map: DirectHandle<Map> = if is_backed_by_rab || is_length_tracking {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                NativeContext::TypedArrayElementsKindToRabGsabCtorMap(
                    Isolate::raw_native_context(Self::isolate(this)).op_arrow(),
                    elements_kind,
                ),
                Self::isolate(this),
            )
        } else {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                NativeContext::TypedArrayElementsKindToCtorMap(
                    Isolate::raw_native_context(Self::isolate(this)).op_arrow(),
                    elements_kind,
                ),
                Self::isolate(this),
            )
        };
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking TypedArrays have
            // their length and byte_length set to 0.
            length = 0;
        }
        let _cmp = CmpLEImpl_usize_usize(length, rt::div(JSTypedArray::kMaxByteLength, element_size));
        rt::check!(_cmp, V8_Fatal, c"length <= JSTypedArray::kMaxByteLength / element_size");
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(byte_offset, element_size));
        rt::check!(_cmp, V8_Fatal, c"0 == byte_offset % element_size");
        let byte_length = length.wrapping_mul(element_size);
        let typed_array = internal_Cast_T_SourceLocation_520_d4b93::<JSArrayBufferView, JSTypedArray>(
            Self::NewJSArrayBufferView(
                this,
                map,
                DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<ByteArray>(
                    FactoryBase::<Self>::internal_empty_byte_array_cd95e(this as *mut FactoryBase<Self>),
                ),
                buffer,
                byte_offset,
                byte_length,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw = typed_array.internal_op_deref_const_a21ff();
        JSTypedArray::SetOffHeapDataPtr(
            raw.op_arrow(),
            Self::isolate(this),
            JSArrayBuffer::backing_store(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            byte_offset,
        );
        JSArrayBufferView::set_is_length_tracking(raw.op_arrow() as *mut JSArrayBufferView, is_length_tracking);
        JSArrayBufferView::set_is_backed_by_rab(raw.op_arrow() as *mut JSArrayBufferView, is_backed_by_rab);
        typed_array
    }

    pub unsafe fn NewJSDataViewOrRabGsabDataView(
        this: *mut Self,
        buffer: DirectHandle<JSArrayBuffer>,
        byte_offset: usize,
        mut byte_length: usize,
        is_length_tracking: bool,
    ) -> Handle<JSDataViewOrRabGsabDataView> {
        if is_length_tracking {
            // Security: enforce the invariant that length-tracking DataViews have their
            // byte_length set to 0.
            byte_length = 0;
        }
        let is_backed_by_rab = !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(
            &JSArrayBuffer::is_resizable_by_js(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        let map: DirectHandle<Map> = if is_backed_by_rab || is_length_tracking {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                Context::js_rab_gsab_data_view_map(
                    Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                        as *const Context,
                ),
                Self::isolate(this),
            )
        } else {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                JSFunction::initial_map(
                    Context::data_view_fun(
                        Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                            as *const Context,
                    )
                    .op_arrow(),
                ),
                Self::isolate(this),
            )
        };
        let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSArrayBufferView, JSDataViewOrRabGsabDataView>(
            Self::NewJSArrayBufferView(
                this,
                map,
                DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                    FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>),
                ),
                buffer,
                byte_offset,
                byte_length,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSDataViewOrRabGsabDataView::set_data_pointer(
            obj.internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            (JSArrayBuffer::backing_store(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8)
                .add(byte_offset) as *mut rt::c_void,
        );
        JSArrayBufferView::set_is_length_tracking(
            obj.internal_op_arrow_const_e867b().op_arrow() as *mut JSArrayBufferView,
            is_length_tracking,
        );
        JSArrayBufferView::set_is_backed_by_rab(
            obj.internal_op_arrow_const_e867b().op_arrow() as *mut JSArrayBufferView,
            is_backed_by_rab,
        );
        obj
    }

    pub unsafe fn NewJSUint8ArraySetFromResult(
        this: *mut Self,
        read: DirectHandle_Number,
        written: DirectHandle_Number,
    ) -> DirectHandle<JSUint8ArraySetFromResult> {
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::set_unit8_array_result_map(
                Isolate::native_context(Self::isolate(this)).internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
            Self::isolate(this),
        );
        let js_uint8_array_set_from_result = DirectHandle::<JSUint8ArraySetFromResult>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSUint8ArraySetFromResult>(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let raw = js_uint8_array_set_from_result.internal_op_deref_const_6bcd5();
        JSUint8ArraySetFromResult::set_read(
            raw.op_arrow(),
            read.internal_op_deref_const_8c205().base,
            SKIP_WRITE_BARRIER,
        );
        JSUint8ArraySetFromResult::set_written(
            raw.op_arrow(),
            written.internal_op_deref_const_8c205().base,
            SKIP_WRITE_BARRIER,
        );
        js_uint8_array_set_from_result
    }

    /// Allocates a bound function. If direct handles are enabled, it is the
    /// responsibility of the caller to ensure that the memory pointed to by
    /// `bound_args` is scanned during CSS, e.g., it comes from a
    /// `DirectHandleVector<Object>`.
    pub unsafe fn NewJSBoundFunction(
        this: *mut Self,
        target_function: DirectHandle<JSReceiver>,
        bound_this: DirectHandle<JSAny>,
        bound_args: base_Vector_02473<DirectHandle<Object>>,
        prototype: DirectHandle_JSPrototype,
    ) -> MaybeDirectHandle<JSBoundFunction> {
        if bound_args.length() >= Code::kMaxArguments {
            let isolate = Self::isolate(this);
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Self::NewRangeError(Isolate::factory(isolate), message_template::kTooManyArguments)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<JSBoundFunction>::new_NullMaybeType(kNullMaybe);
        }
        rt::local!(save, SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(
            save,
            Self::isolate(this),
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                *optional_Tagged_NativeContext::__Cr_value_35947(&mut JSReceiver::GetCreationContext(
                    target_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
            ),
        );
        let _save = rt::guard(save);
        // Create the [[BoundArguments]] for the result.
        let bound_arguments: DirectHandle<FixedArray>;
        if bound_args.empty() {
            bound_arguments = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>),
            );
        } else {
            bound_arguments = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Self>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    this as *mut FactoryBase<Self>,
                    bound_args.length() as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            let mut i: i32 = 0;
            while i < bound_args.length() {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    bound_arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    (*bound_args.op_index(i as usize)).internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
                i = i.wrapping_add(1);
            }
        }
        // Setup the map for the JSBoundFunction instance.
        let mut map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            if IsConstructor_Tagged_HeapObject(target_function.internal_op_deref_const_6bcd5().base) {
                Isolate::bound_function_with_constructor_map(Self::isolate(this))
            } else {
                Isolate::bound_function_without_constructor_map(Self::isolate(this))
            },
        );
        if Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(prototype.internal_op_deref_const_5a375().base.base)
        {
            map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::TransitionRootMapToPrototypeForNewObject(
                Self::isolate(this),
                map,
                prototype,
            ));
        }
        // Setup the JSBoundFunction instance.
        let result =
            DirectHandle::<JSBoundFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                JSBoundFunction,
            >(
                Self::NewJSObjectFromMap(
                    this,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        let raw = result.internal_op_deref_const_6bcd5();
        JSBoundFunction::set_bound_target_function(
            raw.op_arrow(),
            internal_Cast_T_SourceLocation_520_1039d::<JSReceiver, JSCallable>(
                target_function.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
            SKIP_WRITE_BARRIER,
        );
        JSBoundFunction::set_bound_this(
            raw.op_arrow(),
            internal_Tagged_351e1::<Union_Smi_HeapNumber_66d4, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(
                bound_this.internal_op_deref_const_8c205(),
            ),
            SKIP_WRITE_BARRIER,
        );
        JSBoundFunction::set_bound_arguments(
            raw.op_arrow(),
            bound_arguments.internal_op_deref_const_6bcd5(),
            SKIP_WRITE_BARRIER,
        );
        MaybeDirectHandle::<JSBoundFunction>::new_T_259::<JSBoundFunction>(result)
    }

    /// Allocates a Harmony proxy.
    /// ES6 section 9.5.15 ProxyCreate (target, handler)
    pub unsafe fn NewJSProxy(
        this: *mut Self,
        target: DirectHandle<JSReceiver>,
        handler: DirectHandle<JSReceiver>,
        revocable: bool,
    ) -> Handle<JSProxy> {
        // Allocate the proxy object.
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            if IsCallable_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base) {
                if IsConstructor_Tagged_HeapObject(target.internal_op_deref_const_6bcd5().base) {
                    Isolate::proxy_constructor_map(Self::isolate(this))
                } else {
                    Isolate::proxy_callable_map(Self::isolate(this))
                }
            } else {
                Isolate::proxy_map(Self::isolate(this))
            },
        );
        let result = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSProxy>(
            Self::New(this, map, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        JSReceiver::initialize_properties(result.op_arrow() as *mut JSReceiver, Self::isolate(this));
        JSProxy::set_target(
            result.op_arrow(),
            Tagged_JSPrototype::internal_new_T_674_418ab::<JSReceiver>(target.internal_op_deref_const_6bcd5()),
            SKIP_WRITE_BARRIER,
        );
        JSProxy::set_handler(
            result.op_arrow(),
            Tagged_JSPrototype::internal_new_T_674_418ab::<JSReceiver>(handler.internal_op_deref_const_6bcd5()),
            SKIP_WRITE_BARRIER,
        );
        JSProxy::set_flags(
            result.op_arrow(),
            BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(revocable) as i32,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<JSProxy>(result, Self::isolate(this))
    }

    pub unsafe fn NewUninitializedJSGlobalProxy(this: *mut Self, size: i32) -> Handle<JSGlobalProxy> {
        // Create an empty shell of a JSGlobalProxy that needs to be reinitialized
        // via ReinitializeJSGlobalProxy later.
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::NewContextlessMap(
            this,
            instance_types::JS_GLOBAL_PROXY_TYPE,
            size,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        // Maintain invariant expected from any JSGlobalProxy.
        let raw = map.internal_op_deref_const_6bcd5();
        Map::set_is_access_check_needed(raw.op_arrow(), true);
        Map::set_may_have_interesting_properties(raw.op_arrow(), true);
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), raw);
        }
        let proxy = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSGlobalProxy>(
            Self::NewJSObjectFromMap(
                this,
                map,
                allocation_type::kOld,
                MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
                new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Create identity hash early in case there is any JS collection containing
        // a global proxy key and needs to be rehashed after deserialization.
        JSReceiver::GetOrCreateIdentityHash(
            proxy.internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            Self::isolate(this),
        );
        proxy
    }

    /// Reinitialize an JSGlobalProxy based on a constructor.  The object
    /// must have the same size as objects allocated using the
    /// constructor.  The object is reinitialized and behaves as an
    /// object that has been freshly allocated using the constructor.
    pub unsafe fn ReinitializeJSGlobalProxy(
        this: *mut Self,
        object: DirectHandle<JSGlobalProxy>,
        constructor: DirectHandle<JSFunction>,
    ) {
        let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Self::isolate(this),
        );
        let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            Self::isolate(this),
        );
        // The proxy's hash should be retained across reinitialization.
        let raw_properties_or_hash = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            JSReceiver::raw_properties_or_hash(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            )
            .base,
            Self::isolate(this),
        );
        if Map::is_prototype_map(old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Copy_(
                Self::isolate(this),
                map,
                c"CopyAsPrototypeForJSGlobalProxy".as_ptr(),
                SPECIAL_TRANSITION,
            ));
            Map::set_is_prototype_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        }
        JSObject::NotifyMapChange(old_map, map, Self::isolate(this));
        Map::NotifyLeafMapLayoutChange(
            old_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
        );
        // Check that the already allocated object has the same size and type as
        // objects allocated using the constructor.
        // In order to keep heap in consistent state there must be no allocations
        // before object re-initialization is finished.
        // Reset the map for the object.
        let raw = object.internal_op_deref_const_6bcd5();
        HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
            raw.op_arrow() as *mut HeapObject,
            Self::isolate(this),
            map.internal_op_deref_const_6bcd5(),
            kReleaseStore,
        );
        // Reinitialize the object from the constructor map.
        Self::InitializeJSObjectFromMap(
            this,
            map.internal_op_deref_const_6bcd5(),
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(raw),
            optional_cd02::__Cr_new_T_389_124fd(internal_UncheckedCast_Tagged_Object_244_822fb::<Union_Smi_b316>(
                raw_properties_or_hash.internal_op_deref_const_1a7e3(),
            )),
            new_js_object_type::kMaybeEmbedderFieldsAndApiWrapper,
        );
        // Ensure that the object and constructor belongs to the same native context.
    }

    /// Allocates a new JSMessageObject object.
    pub unsafe fn NewJSMessageObject(
        this: *mut Self,
        message: MessageTemplate,
        argument: DirectHandle<Object>,
        start_position: i32,
        end_position: i32,
        shared_info: DirectHandle<SharedFunctionInfo>,
        bytecode_offset: i32,
        script: DirectHandle<Script>,
        stack_trace: DirectHandle<StackTraceInfo>,
    ) -> Handle<JSMessageObject> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_message_object_map_a2d11(this as *mut FactoryBase<Self>),
        );
        let message_obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSMessageObject>(
            Self::New(this, map, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        JSReceiver::set_raw_properties_or_hash(
            message_obj.op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<FixedArray>(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            SKIP_WRITE_BARRIER,
        );
        JSObject::initialize_elements(message_obj.op_arrow() as *mut JSObject);
        JSObject::set_elements(
            message_obj.op_arrow() as *mut JSObject,
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            SKIP_WRITE_BARRIER,
        );
        JSMessageObject::set_type(message_obj.op_arrow(), message);
        if argument.is_null() {
            JSMessageObject::set_argument(
                message_obj.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    FactoryBase::<Self>::internal_the_hole_value_53af7(this as *mut FactoryBase<Self>)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            JSMessageObject::set_argument(
                message_obj.op_arrow(),
                argument.internal_op_deref_const_1a7e3(),
                SKIP_WRITE_BARRIER,
            );
        }
        JSMessageObject::set_start_position(message_obj.op_arrow(), start_position);
        JSMessageObject::set_end_position(message_obj.op_arrow(), end_position);
        JSMessageObject::set_script(message_obj.op_arrow(), script.internal_op_deref_const_6bcd5(), SKIP_WRITE_BARRIER);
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
                    Tagged_Object::new_TaggedImpl_1_usize(shared_info.internal_op_deref_const_6bcd5().base.base),
                    SKIP_WRITE_BARRIER,
                );
            }
        }
        if stack_trace.is_null() {
            JSMessageObject::set_stack_trace(
                message_obj.op_arrow(),
                Tagged_Union_StackTraceInfo_TheHole::internal_new_T_674_418ab::<TheHole>(
                    FactoryBase::<Self>::internal_the_hole_value_53af7(this as *mut FactoryBase<Self>)
                        .internal_op_deref_const_a21ff(),
                ),
                SKIP_WRITE_BARRIER,
            );
        } else {
            JSMessageObject::set_stack_trace(
                message_obj.op_arrow(),
                Tagged_Union_StackTraceInfo_TheHole::internal_new_T_674_418ab::<StackTraceInfo>(
                    stack_trace.internal_op_deref_const_6bcd5(),
                ),
                SKIP_WRITE_BARRIER,
            );
        }
        JSMessageObject::set_error_level(
            message_obj.op_arrow(),
            crate::include::v8_isolate::Isolate::kMessageError as i32,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<JSMessageObject>(message_obj, Self::isolate(this))
    }

    /// Allocates a new SharedFunctionInfo object.
    pub unsafe fn NewSharedFunctionInfoForApiFunction(
        this: *mut Self,
        maybe_name: MaybeDirectHandle<String_>,
        function_template_info: DirectHandle<FunctionTemplateInfo>,
        kind: FunctionKind,
    ) -> Handle<SharedFunctionInfo> {
        FactoryBase::<Self>::internal_NewSharedFunctionInfo_MaybeDirectHandle_String__MaybeDirectHandle_Hea_ce4cd(
            this as *mut FactoryBase<Self>,
            maybe_name,
            MaybeDirectHandle::<HeapObject>::new_T_259::<FunctionTemplateInfo>(function_template_info),
            builtin::NoBuiltinId,
            FunctionTemplateInfo::length(function_template_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as i32,
            kDontAdapt,
            kind,
        )
    }

    pub unsafe fn NewSharedFunctionInfoForBuiltin(
        this: *mut Self,
        maybe_name: MaybeDirectHandle<String_>,
        builtin: Builtin,
        len: i32,
        adapt: StrongAlias<AdaptArgumentsTag, bool>,
        kind: FunctionKind,
    ) -> Handle<SharedFunctionInfo> {
        FactoryBase::<Self>::internal_NewSharedFunctionInfo_MaybeDirectHandle_String__MaybeDirectHandle_Hea_ce4cd(
            this as *mut FactoryBase<Self>,
            maybe_name,
            MaybeDirectHandle::<HeapObject>::new(),
            builtin,
            len,
            adapt,
            kind,
        )
    }

    pub unsafe fn NewInterpreterData(
        this: *mut Self,
        bytecode_array: DirectHandle<BytecodeArray>,
        code: DirectHandle<Code>,
    ) -> DirectHandle<InterpreterData> {
        let map = FactoryBase::<Self>::internal_interpreter_data_map_65283(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let interpreter_data = TrustedCast_Tagged_HeapObject::<InterpreterData>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kTrusted, FactoryBase::<Self>::internal_interpreter_data_map_65283(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        InterpreterData::set_bytecode_array(
            interpreter_data.op_arrow(),
            bytecode_array.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        InterpreterData::set_interpreter_trampoline(
            interpreter_data.op_arrow(),
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::InitAndPublish(
            interpreter_data.op_arrow() as *mut ExposedTrustedObject,
            Self::isolate(this),
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InterpreterData>(interpreter_data, Self::isolate(this))
    }

    pub unsafe fn SizeToString(this: *mut Self, value: usize, check_cache: bool) -> Handle<String_> {
        let cache_mode: NumberCacheMode =
            if check_cache { number_cache_mode::kBoth } else { number_cache_mode::kIgnore };
        let result: Handle<String_> = if value <= Smi::kMaxValue as usize {
            let int32v = value as i32;
            // SmiToString sets the hash when needed, we can return immediately.
            return FactoryBase::<Self>::internal_SmiToString_Tagged_Smi_NumberCacheMode_265c7(
                this as *mut FactoryBase<Self>,
                Smi::FromInt(int32v),
                cache_mode,
            );
        } else if value as f64 <= kMaxSafeInteger {
            let double_value = value as f64;
            // The value is already out of Smi range, so canonicalization can't
            // succeed. Skip it.
            FactoryBase::<Self>::internal_DoubleToString_f64_bool_NumberCacheMode_758b2(
                this as *mut FactoryBase<Self>,
                double_value,
                false,
                cache_mode,
            )
        } else {
            rt::local!(arr, [i8; kNumberToStringBufferSize as usize]);
            let buffer = base_Vector_02473::<i8>::new_T_usize(arr as *mut i8, rt::len(arr));
            // Build the string backwards from the least significant digit.
            let mut i = buffer.length();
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
            let string = buffer.begin().offset(i as isize);
            // No way to cache this; we'd need an {Object} to use as key.
            FactoryBase::<Self>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                this as *mut FactoryBase<Self>,
                string,
                allocation_type::kYoung,
            )
        };
        let raw = result.internal_op_deref_const_a21ff();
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

    pub unsafe fn NewDebugInfo(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> Handle<DebugInfo> {
        let debug_info = TrustedCast_Tagged_HeapObject::<DebugInfo>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<DebugInfo>() as i32, allocation_type::kTrusted, FactoryBase::<Self>::internal_debug_info_map_22590(this as *mut FactoryBase<Self>).internal_op_deref_const_a21ff(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        let raw_shared = shared.internal_op_deref_const_6bcd5();
        DebugInfo::set_flags(debug_info.op_arrow(), DebugInfo_Flags::new(DebugInfo::kNone), kRelaxedStore);
        DebugInfo::set_shared(debug_info.op_arrow(), raw_shared, UPDATE_WRITE_BARRIER);
        DebugInfo::set_debugger_hints(debug_info.op_arrow(), DebugInfo_DebuggerHints::new(0));
        DebugInfo::set_break_points(
            debug_info.op_arrow(),
            FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                .internal_op_deref_const_a21ff(),
            SKIP_WRITE_BARRIER,
        );
        DebugInfo::set_coverage_info(
            debug_info.op_arrow(),
            Tagged_Union_CoverageInfo_Undefined::internal_new_T_674_418ab::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff(),
            ),
            SKIP_WRITE_BARRIER,
        );
        DebugInfo::clear_original_bytecode_array(debug_info.op_arrow());
        DebugInfo::clear_debug_bytecode_array(debug_info.op_arrow());
        ExposedTrustedObject::InitAndPublish(debug_info.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        internal_handle_T_Isolate_ptr_72_3c72b::<DebugInfo>(debug_info, Self::isolate(this))
    }

    pub unsafe fn NewBreakPointInfo(this: *mut Self, mut source_position: i32) -> DirectHandle<BreakPointInfo> {
        FactoryBase::<Self>::New_BreakPointInfo_1_i32_ref(this as *mut FactoryBase<Self>, &raw mut source_position)
    }

    pub unsafe fn NewBreakPoint(
        this: *mut Self,
        mut id: i32,
        mut condition: DirectHandle<String_>,
    ) -> Handle<BreakPoint> {
        indirect_handle_Isolate_ptr::<BreakPoint>(
            FactoryBase::<Self>::New_BreakPoint_1_6a87(this as *mut FactoryBase<Self>, &raw mut id, &raw mut condition),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewCallSiteInfo(
        this: *mut Self,
        mut receiver_or_instance: DirectHandle<JSAny>,
        mut function: DirectHandle_Union_Smi_JSFunction,
        mut code_object: DirectHandle<Union_Code_BytecodeArray_Undefined>,
        mut code_offset_or_source_position: i32,
        mut flags: i32,
    ) -> Handle<CallSiteInfo> {
        indirect_handle_Isolate_ptr::<CallSiteInfo>(
            FactoryBase::<Self>::New_CallSiteInfo_0_4b36(
                this as *mut FactoryBase<Self>,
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
        mut function_name: DirectHandle<String_>,
        mut is_constructor: bool,
    ) -> DirectHandle<StackFrameInfo> {
        FactoryBase::<Self>::New_StackFrameInfo_0_a87e(
            this as *mut FactoryBase<Self>,
            &raw mut shared_or_script,
            &raw mut bytecode_offset_or_source_position,
            &raw mut function_name,
            &raw mut is_constructor,
        )
    }

    pub unsafe fn NewStackTraceInfo(this: *mut Self, mut frames: DirectHandle<FixedArray>) -> Handle<StackTraceInfo> {
        indirect_handle_Isolate_ptr::<StackTraceInfo>(
            FactoryBase::<Self>::New_StackTraceInfo_0_47d2(
                this as *mut FactoryBase<Self>,
                &mut Heap::NextStackTraceId(Isolate::heap(Self::isolate(this))),
                &raw mut frames,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewDebugScriptScopeInfo(
        this: *mut Self,
        mut numeric_data: DirectHandle<ByteArray>,
        mut string_table: DirectHandle<FixedArray>,
    ) -> Handle<DebugScriptScopeInfo> {
        indirect_handle_Isolate_ptr::<DebugScriptScopeInfo>(
            FactoryBase::<Self>::New_8dba(this as *mut FactoryBase<Self>, &raw mut numeric_data, &raw mut string_table),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewArgumentsObject(
        this: *mut Self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle<JSObject> {
        let strict_mode_callee = is_strict(SharedFunctionInfo::language_mode(
            JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )) || !SharedFunctionInfo::has_simple_parameters(
            JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        if strict_mode_callee {
            Self::NewStrictArgumentsObject(this, callee, length)
        } else {
            Self::NewSloppyArgumentsObject(this, callee, length)
        }
    }

    pub unsafe fn NewStrictArgumentsObject(
        this: *mut Self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle<JSObject> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::strict_arguments_map(Self::isolate(this)));
        let result = Self::NewJSObjectFromMap(
            this,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(length), Self::isolate(this));
        Object::SetProperty_Isolate_ptr(
            Self::isolate(this),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(result),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_length_string_e82f3(this as *mut FactoryBase<Self>),
            ),
            DirectHandle::<Object>::new_T_669::<Smi>(value),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Assert();
        result
    }

    pub unsafe fn NewSloppyArgumentsObject(
        this: *mut Self,
        callee: DirectHandle<JSFunction>,
        length: i32,
    ) -> Handle<JSObject> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::sloppy_arguments_map(Self::isolate(this)));
        let result = Self::NewJSObjectFromMap(
            this,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(length), Self::isolate(this));
        Object::SetProperty_Isolate_ptr(
            Self::isolate(this),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(result),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_length_string_e82f3(this as *mut FactoryBase<Self>),
            ),
            DirectHandle::<Object>::new_T_669::<Smi>(value),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Assert();
        Object::SetProperty_Isolate_ptr(
            Self::isolate(this),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>(result),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_callee_string_0d67c(this as *mut FactoryBase<Self>),
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(callee),
            store_origin::kMaybeKeyed,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        )
        .Assert();
        result
    }

    /// Return a map for given number of properties using the map cache in the
    /// native context.
    pub unsafe fn ObjectLiteralMapFromCache(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        number_of_properties: i32,
    ) -> Handle<Map> {
        // Use initial slow object proto map for too many properties.
        if number_of_properties >= JSObject::kMapCacheSize {
            return internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                Context::slow_object_with_object_prototype_map(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                Self::isolate(this),
            );
        }
        // TODO(chromium:1503456): remove once fixed.
        let _cmp = CmpLEImpl_i32_i32(0, number_of_properties);
        rt::check!(_cmp, V8_Fatal, c"0 <= number_of_properties");
        let cache = DirectHandle::<WeakFixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
                Context::map_cache(context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        // Check to see whether there is a matching element in the cache.
        let result = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            number_of_properties as u32,
        );
        let mut heap_object = Tagged_HeapObject::new();
        if result
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
        {
            let map = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                heap_object,
                SourceLocation::CurrentIfDebug(),
            );
            return internal_handle_T_Isolate_ptr_72_3c72b::<Map>(map, Self::isolate(this));
        }
        // Create a new map and add it to the cache.
        let map = Map::Create(Self::isolate(this), number_of_properties);
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            number_of_properties as u32,
            Tagged_MaybeObject::internal_new_T_674_249b7::<Map>(MakeWeak::<Map>(map.internal_op_deref_const_a21ff())),
            kDefaultMode,
        );
        map
    }

    pub unsafe fn NewMegaDomHandler(
        this: *mut Self,
        accessor: MaybeObjectDirectHandle,
        context: MaybeObjectDirectHandle,
    ) -> DirectHandle<MegaDomHandler> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_mega_dom_handler_map_f67b7(this as *mut FactoryBase<Self>),
        );
        let handler = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<MegaDomHandler>(
            Self::New(this, map, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        MegaDomHandler::set_accessor(handler.op_arrow(), accessor.op_deref(), kReleaseStore, UPDATE_WRITE_BARRIER);
        MegaDomHandler::set_context(handler.op_arrow(), context.op_deref(), UPDATE_WRITE_BARRIER);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<MegaDomHandler>(handler, Self::isolate(this))
    }

    pub unsafe fn NewLoadHandler(this: *mut Self, data_count: i32, allocation: AllocationType) -> Handle<LoadHandler> {
        let map: DirectHandle<Map> = match data_count {
            1 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_load_handler1_map_2fc60(
                this as *mut FactoryBase<Self>,
            )),
            2 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_load_handler2_map_2e7dc(
                this as *mut FactoryBase<Self>,
            )),
            3 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_load_handler3_map_35ec6(
                this as *mut FactoryBase<Self>,
            )),
            4 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_load_handler4_map_9b006(
                this as *mut FactoryBase<Self>,
            )),
            5 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_load_handler5_map_25098(
                this as *mut FactoryBase<Self>,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        internal_handle_T_Isolate_ptr_72_3c72b::<LoadHandler>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<LoadHandler>(
                Self::New(this, map, allocation),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewStoreHandler(this: *mut Self, data_count: i32) -> Handle<StoreHandler> {
        let map: DirectHandle<Map> = match data_count {
            0 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_store_handler0_map_49739(
                this as *mut FactoryBase<Self>,
            )),
            1 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_store_handler1_map_8fefe(
                this as *mut FactoryBase<Self>,
            )),
            2 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_store_handler2_map_38dc7(
                this as *mut FactoryBase<Self>,
            )),
            3 => DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Self>::internal_store_handler3_map_447eb(
                this as *mut FactoryBase<Self>,
            )),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        internal_handle_T_Isolate_ptr_72_3c72b::<StoreHandler>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<StoreHandler>(
                Self::New(this, map, allocation_type::kOld),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        )
    }

    /// Creates a new FixedArray that holds the data associated with the
    /// atom regexp and stores it in the regexp.
    pub unsafe fn SetRegExpAtomData(
        this: *mut Self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<u32, u32>,
        pattern: DirectHandle<String_>,
    ) {
        let regexp_data = Self::NewAtomRegExpData(this, original_source, escaped_source, flags, pattern);
        JSRegExp::set_data(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            regexp_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Creates a new IrRegExpData associated with the irregexp regexp and stores
    /// it in the regexp.
    pub unsafe fn SetRegExpIrregexpData(
        this: *mut Self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<u32, u32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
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
        JSRegExp::set_data(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            regexp_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Creates a new IrRegExpData associated with the experimental regexp and
    /// stores it in the regexp.
    pub unsafe fn SetRegExpExperimentalData(
        this: *mut Self,
        regexp: DirectHandle<JSRegExp>,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<u32, u32>,
        capture_count: i32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) {
        let regexp_data = Self::NewExperimentalRegExpData(
            this,
            original_source,
            escaped_source,
            flags,
            capture_count,
            capture_name_map,
        );
        JSRegExp::set_data(
            regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            regexp_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn NewAtomRegExpData(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<u32, u32>,
        pattern: DirectHandle<String_>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = FactoryBase::<Self>::internal_NewRegExpDataWrapper_04e95(this as *mut FactoryBase<Self>);
        let size = size_of::<AtomRegExpData>() as i32;
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation_type::kTrusted, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).atom_regexp_data_map()), kTaggedAligned, AllocationHint::new());
        let instance = TrustedCast_Tagged_HeapObject::<AtomRegExpData>(result, SourceLocation::CurrentIfDebug());
        RegExpData::set_type_tag(instance.op_arrow() as *mut RegExpData, reg_exp_data_type::ATOM);
        RegExpData::set_original_source(
            instance.op_arrow() as *mut RegExpData,
            original_source.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.op_arrow() as *mut RegExpData,
            escaped_source.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_flags(instance.op_arrow() as *mut RegExpData, flags);
        AtomRegExpData::set_pattern(instance.op_arrow(), pattern.internal_op_deref_const_6bcd5(), UPDATE_WRITE_BARRIER);
        RegExpData::clear_quick_check(instance.op_arrow() as *mut RegExpData);
        let raw_wrapper = wrapper.internal_op_deref_const_6bcd5();
        RegExpData::set_wrapper(instance.op_arrow() as *mut RegExpData, raw_wrapper, UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.op_arrow(),
            internal_Tagged_c3d49::<RegExpData, Tagged_HeapObject>::internal_new_T_768_2b277::<AtomRegExpData>(
                instance,
            ),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<RegExpData>::new_T_669::<AtomRegExpData>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            AtomRegExpData,
        >(instance, Self::isolate(this)))
    }

    pub unsafe fn NewIrRegExpData(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<u32, u32>,
        capture_count: i32,
        backtrack_limit: u32,
        bit_field: u32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = FactoryBase::<Self>::internal_NewRegExpDataWrapper_04e95(this as *mut FactoryBase<Self>);
        let size = size_of::<IrRegExpData>() as i32;
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation_type::kTrusted, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).ir_regexp_data_map()), kTaggedAligned, AllocationHint::new());
        let instance = TrustedCast_Tagged_HeapObject::<IrRegExpData>(result, SourceLocation::CurrentIfDebug());
        RegExpData::set_type_tag(instance.op_arrow() as *mut RegExpData, reg_exp_data_type::IRREGEXP);
        RegExpData::set_original_source(
            instance.op_arrow() as *mut RegExpData,
            original_source.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.op_arrow() as *mut RegExpData,
            escaped_source.internal_op_deref_const_6bcd5(),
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
        let raw_wrapper = wrapper.internal_op_deref_const_6bcd5();
        RegExpData::set_wrapper(instance.op_arrow() as *mut RegExpData, raw_wrapper, UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.op_arrow(),
            internal_Tagged_c3d49::<RegExpData, Tagged_HeapObject>::internal_new_T_768_2b277::<IrRegExpData>(instance),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            IrRegExpData,
        >(instance, Self::isolate(this)))
    }

    pub unsafe fn NewExperimentalRegExpData(
        this: *mut Self,
        original_source: DirectHandle<String_>,
        escaped_source: DirectHandle<String_>,
        flags: Flags<u32, u32>,
        capture_count: i32,
        capture_name_map: DirectHandle<TrustedFixedArray>,
    ) -> DirectHandle<RegExpData> {
        let wrapper = FactoryBase::<Self>::internal_NewRegExpDataWrapper_04e95(this as *mut FactoryBase<Self>);
        let size = size_of::<IrRegExpData>() as i32;
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size, allocation_type::kTrusted, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).ir_regexp_data_map()), kTaggedAligned, AllocationHint::new());
        let instance = TrustedCast_Tagged_HeapObject::<IrRegExpData>(result, SourceLocation::CurrentIfDebug());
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
            original_source.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        RegExpData::set_escaped_source(
            instance.op_arrow() as *mut RegExpData,
            escaped_source.internal_op_deref_const_6bcd5(),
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
        let raw_wrapper = wrapper.internal_op_deref_const_6bcd5();
        RegExpData::set_wrapper(instance.op_arrow() as *mut RegExpData, raw_wrapper, UPDATE_WRITE_BARRIER);
        ExposedTrustedObject::InitAndPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        RegExpDataWrapper::set_data(
            raw_wrapper.op_arrow(),
            internal_Tagged_c3d49::<RegExpData, Tagged_HeapObject>::internal_new_T_768_2b277::<IrRegExpData>(instance),
            UPDATE_WRITE_BARRIER,
        );
        DirectHandle::<RegExpData>::new_T_669::<IrRegExpData>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            IrRegExpData,
        >(instance, Self::isolate(this)))
    }

    /// Returns the value for a known global constant (a property of the global
    /// object which is neither configurable nor writable) like 'undefined'.
    /// Returns a null handle when the given name is unknown.
    pub unsafe fn GlobalConstantFor(this: *mut Self, name: DirectHandle<Name>) -> DirectHandle<Object> {
        if Name::Equals_Isolate_ptr(
            Self::isolate(this),
            name,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_undefined_string_21d3e(this as *mut FactoryBase<Self>),
            ),
        ) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>),
            );
        }
        if Name::Equals_Isolate_ptr(
            Self::isolate(this),
            name,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_NaN_string_18e0c(this as *mut FactoryBase<Self>),
            ),
        ) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                FactoryBase::<Self>::internal_nan_value_cf2f3(this as *mut FactoryBase<Self>),
            );
        }
        if Name::Equals_Isolate_ptr(
            Self::isolate(this),
            name,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_Infinity_string_26a46(this as *mut FactoryBase<Self>),
            ),
        ) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                FactoryBase::<Self>::internal_infinity_value_ce223(this as *mut FactoryBase<Self>),
            );
        }
        DirectHandle::<Object>::internal_new_T_674_f08ef(Handle::<Object>::null())
    }

    /// Converts the given ToPrimitive hint to its string representation.
    pub unsafe fn ToPrimitiveHintString(this: *mut Self, hint: ToPrimitiveHint) -> DirectHandle<String_> {
        match hint {
            to_primitive_hint::kDefault => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Self>::internal_default_string_79294(this as *mut FactoryBase<Self>),
                );
            }
            to_primitive_hint::kNumber => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Self>::internal_number_string_71e69(this as *mut FactoryBase<Self>),
                );
            }
            to_primitive_hint::kString => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Self>::internal_string_string_0c1bb(this as *mut FactoryBase<Self>),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CreateFunctionMap(
        this: *mut Self,
        function_mode: FunctionMode,
        maybe_empty_function: MaybeDirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        let has_prototype = IsFunctionModeWithPrototype(function_mode);
        let instance_type: InstanceType;
        let header_size: i32;
        if has_prototype {
            instance_type = instance_types::JS_FUNCTION_TYPE;
            header_size = JSFunctionWithPrototype::kHeaderSize;
        } else {
            instance_type = instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE;
            header_size = JSFunctionWithoutPrototype::kHeaderSize;
        }
        let descriptors_count: i32 = if has_prototype { 3 } else { 2 };
        let mut inobject_properties_count: i32 = 0;
        if IsFunctionModeWithName(function_mode) {
            inobject_properties_count = inobject_properties_count.wrapping_add(1);
        }
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::NewContextfulMapForCurrentContext(
            this,
            instance_type,
            header_size.wrapping_add(inobject_properties_count.wrapping_mul(kTaggedSize)),
            TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties_count,
            allocation_type::kMap,
        ));
        let raw_map = map.internal_op_deref_const_6bcd5();
        Map::set_is_constructor(raw_map.op_arrow(), has_prototype);
        Map::set_is_callable(raw_map.op_arrow(), true);
        let mut empty_function = DirectHandle::<JSFunction>::new();
        if maybe_empty_function.internal_ToHandle_T_const_282_87837(&raw mut empty_function) {
            // Temporarily set constructor to empty function to calm down map verifier.
            Map::SetConstructor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(empty_function.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
            Map::SetPrototype(
                Self::isolate(this),
                map,
                DirectHandle_JSPrototype::new_T_669::<JSFunction>(empty_function),
                true,
            );
        } else {
            // |maybe_empty_function| is allowed to be empty only during empty function
            // creation.
        }
        //
        // Setup descriptors array.
        //
        Map::EnsureDescriptorSlack(Self::isolate(this), map, descriptors_count);
        let ro_attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        let rw_attribs = DONT_ENUM | DONT_DELETE;
        let roc_attribs = DONT_ENUM | READ_ONLY;
        let mut field_index: i32 = 0;
        // Add length accessor.
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_length_string_e82f3(this as *mut FactoryBase<Self>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Self::function_length_accessor(this)),
            roc_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        if IsFunctionModeWithName(function_mode) {
            // Add name field.
            let name = DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_name_string_1aaa9(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Self>
                ),
            );
            let mut d = Descriptor::DataField(
                Self::isolate(this),
                name,
                Map::GetInObjectPropertyOffset(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), field_index),
                roc_attribs,
                Representation::Tagged(),
                true,
            );
            field_index = field_index.wrapping_add(1);
            Map::AppendDescriptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::isolate(this),
                &raw mut d,
            );
        } else {
            // Add name accessor.
            let mut d = Descriptor::AccessorConstant(
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Self>::internal_name_string_1aaa9(this as *mut FactoryBase<Self>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Self::function_name_accessor(this)),
                roc_attribs,
            );
            Map::AppendDescriptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::isolate(this),
                &raw mut d,
            );
        }
        if IsFunctionModeWithPrototype(function_mode) {
            // Add prototype accessor.
            let attribs: PropertyAttributes =
                if IsFunctionModeWithWritablePrototype(function_mode) { rw_attribs } else { ro_attribs };
            let mut d = Descriptor::AccessorConstant(
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Self>::internal_prototype_string_dca74(this as *mut FactoryBase<Self>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Self::function_prototype_accessor(
                    this,
                )),
                attribs,
            );
            Map::AppendDescriptor(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::isolate(this),
                &raw mut d,
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), map.internal_op_deref_const_6bcd5());
        }
        map
    }

    pub unsafe fn CreateClassFunctionMap(
        this: *mut Self,
        empty_function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Self::NewContextfulMapForCurrentContext(
            this,
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE,
            JSFunctionWithPrototype::kMinSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        let raw_map = map.internal_op_deref_const_6bcd5();
        Map::set_is_constructor(raw_map.op_arrow(), true);
        Map::set_is_prototype_map(raw_map.op_arrow(), true);
        Map::set_is_callable(raw_map.op_arrow(), true);
        // Temporarily set constructor to empty function to calm down map verifier.
        Map::SetConstructor(
            raw_map.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(empty_function.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Map::SetPrototype(
            Self::isolate(this),
            map,
            DirectHandle_JSPrototype::new_T_669::<JSFunction>(empty_function),
            true,
        );
        //
        // Setup descriptors array.
        //
        Map::EnsureDescriptorSlack(Self::isolate(this), map, 2);
        let ro_attribs = DONT_ENUM | DONT_DELETE | READ_ONLY;
        let roc_attribs = DONT_ENUM | READ_ONLY;
        // Add length accessor.
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_length_string_e82f3(this as *mut FactoryBase<Self>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Self::function_length_accessor(this)),
            roc_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        // Add prototype accessor.
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Self>::internal_prototype_string_dca74(this as *mut FactoryBase<Self>),
            ),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<AccessorInfo>(Self::function_prototype_accessor(this)),
            ro_attribs,
        );
        Map::AppendDescriptor(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::isolate(this),
            &raw mut d,
        );
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), map.internal_op_deref_const_6bcd5());
        }
        map
    }

    pub unsafe fn NewJSPromiseWithoutHook(this: *mut Self) -> Handle<JSPromise> {
        let promise = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPromise>(
            Self::NewJSObject(
                this,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::promise_function(Self::isolate(this))),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let raw = promise.internal_op_deref_const_a21ff();
        JSPromise::set_reactions_or_result(
            raw.op_arrow(),
            internal_Tagged_351e1::<Union_Smi_79d6, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            SKIP_WRITE_BARRIER,
        );
        JSPromise::set_flags(raw.op_arrow(), JSPromise_Flags::new());
        // TODO(v8) remove once embedder data slots are always zero-initialized.
        InitEmbedderFields(
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSPromise>(
                promise.internal_op_deref_const_a21ff(),
            ),
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        );
        promise
    }

    /// Creates a new JSPromise and runs the PromiseHook kInit event. If `parent`
    /// is non-null it is reported as the parent promise (e.g. for promise chains
    /// created via Promise.prototype.then); otherwise the parent is undefined.
    pub unsafe fn NewJSPromise(this: *mut Self, parent: DirectHandle<Object>) -> Handle<JSPromise> {
        let promise = Self::NewJSPromiseWithoutHook(this);
        let hook_parent: DirectHandle<Object> = if parent.is_null() {
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Self>::internal_undefined_value_cd139(this as *mut FactoryBase<Self>),
            )
        } else {
            parent
        };
        Isolate::RunAllPromiseHooks(
            Self::isolate(this),
            promise_hook_type::kInit,
            DirectHandle::<JSPromise>::internal_new_T_674_f08ef(promise),
            hook_parent,
        );
        promise
    }

    pub unsafe fn CreatePromiseAllResolveElementContext(
        this: *mut Self,
        capability: DirectHandle<PromiseCapability>,
    ) -> DirectHandle<Context> {
        let context = Self::NewBuiltinContext(
            Isolate::factory(Self::isolate(this)),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(Self::isolate(this))),
            PromiseBuiltins::kPromiseAllResolveElementLength as i32,
        );
        Context::SetNoCell(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kPromiseAllResolveElementRemainingSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
            UPDATE_WRITE_BARRIER,
        );
        Context::SetNoCell(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kPromiseAllResolveElementCapabilitySlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(capability.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::SetNoCell(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kPromiseAllResolveElementValuesSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Self>::internal_empty_fixed_array_fccb0(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn CreatePromiseResolvingFunctionsContext(
        this: *mut Self,
        promise: DirectHandle<JSPromise>,
    ) -> DirectHandle<Context> {
        let context = Self::NewBuiltinContext(
            Isolate::factory(Self::isolate(this)),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(Self::isolate(this))),
            PromiseBuiltins::kPromiseContextLength as i32,
        );
        Context::SetNoCell(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kPromiseIfNotResolvedSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(promise.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Context::SetNoCell(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            PromiseBuiltins::kDebugEventSlot as i32,
            Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Self>::internal_false_value_4ebcb(this as *mut FactoryBase<Self>)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        context
    }

    pub unsafe fn CreatePromiseAllResolveElementFunction(
        this: *mut Self,
        context: DirectHandle<Context>,
        index: i32,
    ) -> DirectHandle<JSFunction> {
        let sfi = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
            Heap::promise_all_resolve_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        );
        let function: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, Self::isolate(this), sfi, context);
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
        };
        JSReceiver::set_raw_properties_or_hash(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(
                index,
            )),
            UPDATE_WRITE_BARRIER,
        );
        function
    }

    pub unsafe fn CreatePromiseCapabilityObject(
        this: *mut Self,
        mut promise: DirectHandle<JSPromise>,
        mut resolve: DirectHandle<JSFunction>,
        mut reject: DirectHandle<JSFunction>,
    ) -> DirectHandle<PromiseCapability> {
        FactoryBase::<Self>::New_4c59(
            this as *mut FactoryBase<Self>,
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

    /// For testing only. Creates a sloppy function without code.
    pub unsafe fn NewFunctionForTesting(this: *mut Self, name: DirectHandle<String_>) -> Handle<JSFunction> {
        let info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Self::NewSharedFunctionInfoForBuiltin(
            this,
            MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
            builtin::Illegal,
            0,
            kDontAdapt,
            function_kind::kNormalFunction,
        ));
        SharedFunctionInfo::set_language_mode(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            language_mode::kSloppy,
        );
        {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                Self::isolate(this),
                info,
                DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(
                    Self::isolate(this),
                )),
            );
            Factory_JSFunctionBuilder::Build(t_1)
        }
    }
}

#[inline]
pub unsafe fn InitializeTemplate(that: internal_Tagged_c3d49<TemplateInfo, Tagged_HeapObject>, is_cacheable: bool) {
    TemplateInfo::set_template_info_flags(that.op_arrow(), TemplateInfo_Flags::new(0));
    TemplateInfo::set_serial_number(that.op_arrow(), TemplateInfo::kUninitializedSerialNumber as u32);
    TemplateInfo::set_is_cacheable(that.op_arrow(), is_cacheable);
}

#[inline]
pub unsafe fn InitializeTemplateWithProperties(
    that: internal_Tagged_c3d49<TemplateInfoWithProperties, Tagged_HeapObject>,
    roots: ReadOnlyRoots,
    is_cacheable: bool,
) {
    InitializeTemplate(
        internal_Tagged_c3d49::<TemplateInfo, Tagged_HeapObject>::internal_new_T_768_2b277::<TemplateInfoWithProperties>(
            that,
        ),
        is_cacheable,
    );
    TemplateInfoWithProperties::set_number_of_properties(that.op_arrow(), 0);
    TemplateInfoWithProperties::set_property_list(
        that.op_arrow(),
        Tagged_Union_ArrayList_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
        SKIP_WRITE_BARRIER,
    );
    TemplateInfoWithProperties::set_property_accessors(
        that.op_arrow(),
        Tagged_Union_ArrayList_Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
        SKIP_WRITE_BARRIER,
    );
}

impl Factory {
    pub unsafe fn NewFunctionTemplateInfo(
        this: *mut Self,
        length: i32,
        do_not_cache: bool,
    ) -> DirectHandle<FunctionTemplateInfo> {
        let obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<FunctionTemplateInfo>() as i32, allocation_type::kOld, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).function_template_info_map()), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        InitializeTemplateWithProperties(
            internal_Tagged_c3d49::<TemplateInfoWithProperties, Tagged_HeapObject>::internal_new_T_768_2b277::<
                FunctionTemplateInfo,
            >(raw),
            roots,
            !do_not_cache,
        );
        FunctionTemplateInfo::set_class_name(
            raw.op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_interface_name(
            raw.op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_signature(
            raw.op_arrow(),
            Tagged_24bc::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_rare_data(
            raw.op_arrow(),
            Tagged_17a2::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
            kReleaseStore,
            SKIP_WRITE_BARRIER,
        );
        FunctionTemplateInfo::set_shared_function_info(
            raw.op_arrow(),
            Tagged_99d4::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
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
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(obj, Self::isolate(this))
    }

    pub unsafe fn NewObjectTemplateInfo(
        this: *mut Self,
        constructor: DirectHandle<FunctionTemplateInfo>,
        do_not_cache: bool,
    ) -> DirectHandle<ObjectTemplateInfo> {
        let obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectTemplateInfo>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<ObjectTemplateInfo>() as i32, allocation_type::kOld, internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(Self::read_only_roots(this).object_template_info_map()), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        // Disallow GC until all fields of obj have acceptable types.
        let raw = obj;
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        InitializeTemplateWithProperties(
            internal_Tagged_c3d49::<TemplateInfoWithProperties, Tagged_HeapObject>::internal_new_T_768_2b277::<
                ObjectTemplateInfo,
            >(raw),
            roots,
            !do_not_cache,
        );
        if constructor.is_null() {
            ObjectTemplateInfo::set_constructor(
                raw.op_arrow(),
                Tagged_24bc::internal_new_T_674_75701::<Undefined>(roots.undefined_value()),
                SKIP_WRITE_BARRIER,
            );
        } else {
            ObjectTemplateInfo::set_constructor(
                raw.op_arrow(),
                Tagged_24bc::internal_new_T_674_418ab::<FunctionTemplateInfo>(
                    constructor.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        ObjectTemplateInfo::set_data(raw.op_arrow(), ObjectTemplateInfo_Flags::new(0));
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ObjectTemplateInfo>(obj, Self::isolate(this))
    }

    pub unsafe fn NewDictionaryTemplateInfo(
        this: *mut Self,
        property_names: DirectHandle<FixedArray>,
    ) -> DirectHandle<DictionaryTemplateInfo> {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            FactoryBase::<Self>::internal_dictionary_template_info_map_0a6e1(this as *mut FactoryBase<Self>),
        );
        let obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DictionaryTemplateInfo>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<DictionaryTemplateInfo>() as i32, allocation_type::kOld, map.internal_op_deref_const_6bcd5(), kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        InitializeTemplate(
            internal_Tagged_c3d49::<TemplateInfo, Tagged_HeapObject>::internal_new_T_768_2b277::<DictionaryTemplateInfo>(
                obj,
            ),
            true,
        );
        DictionaryTemplateInfo::set_property_names(
            obj.op_arrow(),
            property_names.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<DictionaryTemplateInfo>(obj, Self::isolate(this))
    }

    pub unsafe fn NewTrustedForeign(this: *mut Self, addr: usize) -> Handle<TrustedForeign> {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map = FactoryBase::<Self>::internal_trusted_foreign_map_318df(this as *mut FactoryBase<Self>)
            .internal_op_deref_const_a21ff();
        let foreign = TrustedCast_Tagged_HeapObject::<TrustedForeign>(FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, Map::instance_size(map.op_arrow()), allocation_type::kTrusted, map, kTaggedAligned, AllocationHint::new()), SourceLocation::CurrentIfDebug());
        TrustedForeign::set_foreign_address(foreign.op_arrow(), addr);
        internal_handle_T_Isolate_ptr_72_3c72b::<TrustedForeign>(foreign, Self::isolate(this))
    }
}

impl Factory_JSFunctionBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: DirectHandle<SharedFunctionInfo>,
        context: DirectHandle<Context>,
    ) {
        (*this).isolate_ = isolate;
        (*this).sfi_ = sfi;
        (*this).context_ = context;
        (*this).maybe_map_ = MaybeDirectHandle::<Map>::new();
        (*this).maybe_feedback_cell_ = MaybeDirectHandle::<FeedbackCell>::new();
        (*this).maybe_code_ = MaybeDirectHandle::<Code>::new();
        (*this).allocation_type_ = allocation_type::kOld;
    }

    pub unsafe fn Build(this: *mut Self) -> Handle<JSFunction> {
        let mut code = DirectHandle::<Code>::new();
        if !(*this).maybe_code_.internal_ToHandle_T_const_282_87837(&raw mut code) {
            code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>(
                SharedFunctionInfo::GetCode(
                    (*this).sfi_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                ),
                (*this).isolate_,
            );
        }
        // Retain the code across the call to BuildRaw, because it allocates and can
        // trigger code to be flushed. Otherwise the SFI's compiled state and the
        // function's compiled state can diverge, and the call to PostInstantiation
        // below can fail to initialize the feedback vector.
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            (*this).sfi_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
        );
        let result = Self::BuildRaw(this, code);
        if Code::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == code_kind::BASELINE {
            JSFunction::EnsureFeedbackVector(
                (*this).isolate_,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(result),
                &raw mut is_compiled_scope,
            );
        }
        Compiler::PostInstantiation(
            (*this).isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(result),
            &raw mut is_compiled_scope,
        );
        result
    }

    pub unsafe fn BuildRaw(this: *mut Self, code: DirectHandle<Code>) -> Handle<JSFunction> {
        let isolate = (*this).isolate_;
        let factory = Isolate::factory((*this).isolate_);
        let mut map = DirectHandle::<Map>::new();
        if !(*this).maybe_map_.internal_ToHandle_T_const_282_87837(&raw mut map) {
            // No specific map requested, use the default.
            map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                    Context::GetNoCell(
                        Context::native_context((*this).context_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow() as *mut Context,
                        SharedFunctionInfo::function_map_index(
                            (*this).sfi_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
        }
        let mut many_closures_cell = false;
        // Allocation.
        let function = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
            Factory::New(factory, map, (*this).allocation_type_),
            SourceLocation::CurrentIfDebug(),
        );
        // Transition the feedback cell after allocating the JSFunction. This is so
        // that the leap-tiering-relevant one-to-many feedback cell mutation below
        // happens atomically with the closure count increase here, without the
        // object verifier potentially observing a many-closures cell with context
        // specialised code.
        let mut feedback_cell = DirectHandle::<FeedbackCell>::new();
        let cell_transition: FeedbackCell_ClosureCountTransition;
        if (*this).maybe_feedback_cell_.internal_ToHandle_T_const_282_87837(&raw mut feedback_cell) {
            // Track the newly-created closure.
            cell_transition = FeedbackCell::IncrementClosureCount(
                feedback_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            );
        } else {
            // Fall back to the many_closures_cell.
            feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_many_closures_cell_60126(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
            cell_transition = FeedbackCell::kMany;
            many_closures_cell = true;
        }
        let mode: WriteBarrierMode =
            if (*this).allocation_type_ == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        // Header initialization.
        JSReceiver::initialize_properties(function.op_arrow() as *mut JSReceiver, isolate);
        JSObject::initialize_elements(function.op_arrow() as *mut JSObject);
        JSFunction::set_shared(function.op_arrow(), (*this).sfi_.internal_op_deref_const_6bcd5(), mode);
        JSFunction::set_context_ReleaseStoreTag(
            function.op_arrow(),
            (*this).context_.internal_op_deref_const_6bcd5(),
            kReleaseStore,
            mode,
        );
        JSFunction::set_raw_feedback_cell(function.op_arrow(), feedback_cell.internal_op_deref_const_6bcd5(), mode);
        if !many_closures_cell {
            // TODO(olivf, 42204201): Here we are explicitly not updating (only
            // potentially initializing) the code. Worst case the dispatch handle
            // still contains bytecode or CompileLazy and we'll tier on the next call.
            // Otoh, if we would UpdateCode we would risk tiering down already
            // existing closures with optimized code installed.
            let dispatch_handle =
                FeedbackCell::dispatch_handle(feedback_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let jdt = Isolate::js_dispatch_table((*this).isolate_);
            let old_code = JSDispatchTable::GetCode(jdt, dispatch_handle);
            // TODO(olivf): We should go through the cases where this is still
            // needed and maybe find some alternative to initialize it correctly
            // from the beginning.
            if Code::is_builtin(old_code.op_arrow()) {
                JSDispatchTable::SetCodeKeepTieringRequest(
                    jdt,
                    dispatch_handle,
                    code.internal_op_deref_const_6bcd5(),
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
                        code.internal_op_deref_const_6bcd5(),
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
        let header_size: i32;
        if JSFunction::has_prototype_slot(function.op_arrow()) {
            header_size = JSFunctionWithPrototype::kHeaderSize;
            JSFunction::set_prototype_or_initial_map(function.op_arrow(), internal_Tagged_351e1::<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>::internal_new_T_674_75701::<TheHole>(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value()), kReleaseStore, SKIP_WRITE_BARRIER);
        } else {
            header_size = JSFunctionWithoutPrototype::kHeaderSize;
        }
        // Potentially body initialization.
        Factory::InitializeJSObjectBody(
            factory,
            internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSFunction>(function),
            map.internal_op_deref_const_6bcd5(),
            header_size,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let function_handle = internal_handle_T_Isolate_ptr_72_3c72b::<JSFunction>(function, (*this).isolate_);
        // If the FeedbackCell doesn't have a dispatch handle, we need to allocate a
        // dispatch entry now. This should only be the case for functions using the
        // generic many_closures_cell (for example builtin functions), and only for
        // functions using certain kinds of code.
        if many_closures_cell {
            // We currently only expect to see these kinds of Code here. For BASELINE
            // code, we will allocate a FeedbackCell after building the JSFunction. See
            // JSFunctionBuilder::Build.
            // TODO(saelo): in the future, we probably want to use
            // code->parameter_count() here instead, but not all Code objects know
            // their parameter count yet.
            JSFunction::clear_dispatch_handle(function_handle.internal_op_arrow_const_e867b().op_arrow());
            JSFunction::AllocateDispatchHandle(
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function_handle),
                isolate,
                SharedFunctionInfo::internal_formal_parameter_count_with_receiver(
                    (*this).sfi_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                code,
                UPDATE_WRITE_BARRIER,
            );
        }
        function_handle
    }
}

impl Factory {
    pub unsafe fn NewHashSeedWrapper(this: *mut Self) -> Handle<HashSeedWrapper> {
        let map = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
            Self::read_only_roots(this).hash_seed_wrapper_map(),
        );
        let data_offset: usize = offset_of!(HashSeedWrapper, data_);
        let alignment: AllocationAlignment = if data_offset == 4 { kDoubleUnaligned } else { kDoubleAligned };
        let result = FactoryBase::<Self>::internal_AllocateRawWithImmortalMap_i32_AllocationType_Tagged_Map_AllocationAlignme_5f7d6(this as *mut FactoryBase<Self>, size_of::<HashSeedWrapper>() as i32, allocation_type::kReadOnly, map, alignment, AllocationHint::new());
        internal_handle_T_Isolate_ptr_72_3c72b::<HashSeedWrapper>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<HashSeedWrapper>(
                result,
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn NewJSDispatchHandle(
        this: *mut Self,
        parameter_count: u16,
        code: DirectHandle<Code>,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let gc_interval = Heap::dispatch_table_gc_interval(Isolate::heap(Self::isolate(this)));
        if gc_interval > 0 {
            if rt::rem(Heap::increment_dispatch_table_allocations(Isolate::heap(Self::isolate(this))), gc_interval) == 0
            {
                Heap::CollectAllGarbage(
                    Isolate::heap(Self::isolate(this)),
                    Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
                    garbage_collection_reason::kTesting,
                    kNoGCCallbackFlags,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                );
            }
        }
        FactoryBase::<Self>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_74719(
            this as *mut FactoryBase<Self>,
            parameter_count,
            code,
            space,
        )
    }
}

pub type FunctionMode = u32;
pub const kWithNameBit: FunctionMode = 1 << 0;
pub const kWithWritablePrototypeBit: FunctionMode = 1 << 1;
pub const kWithReadonlyPrototypeBit: FunctionMode = 1 << 2;
pub const kWithPrototypeBits: FunctionMode = kWithWritablePrototypeBit | kWithReadonlyPrototypeBit;
/// Without prototype.
pub const FUNCTION_WITHOUT_PROTOTYPE: FunctionMode = 0;
pub const METHOD_WITH_NAME: FunctionMode = kWithNameBit;
/// With writable prototype.
pub const FUNCTION_WITH_WRITEABLE_PROTOTYPE: FunctionMode = kWithWritablePrototypeBit;
pub const FUNCTION_WITH_NAME_AND_WRITEABLE_PROTOTYPE: FunctionMode = kWithWritablePrototypeBit | kWithNameBit;
/// With readonly prototype.
pub const FUNCTION_WITH_READONLY_PROTOTYPE: FunctionMode = kWithReadonlyPrototypeBit;
pub const FUNCTION_WITH_NAME_AND_READONLY_PROTOTYPE: FunctionMode = kWithReadonlyPrototypeBit | kWithNameBit;

#[inline]
pub unsafe fn IsFunctionModeWithPrototype(function_mode: FunctionMode) -> bool {
    (function_mode & kWithPrototypeBits) != 0
}

#[inline]
pub unsafe fn IsFunctionModeWithWritablePrototype(function_mode: FunctionMode) -> bool {
    (function_mode & kWithWritablePrototypeBit) != 0
}

#[inline]
pub unsafe fn IsFunctionModeWithName(function_mode: FunctionMode) -> bool { (function_mode & kWithNameBit) != 0 }

pub type ArrayStorageAllocationMode = i32;
pub mod array_storage_allocation_mode {
    pub const DONT_INITIALIZE_ARRAY_ELEMENTS: i32 = 0;
    pub const INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE: i32 = 1;
}

/// Interface for handle based allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory {
    pub _empty: u8,
}

impl Factory {
    #[inline]
    pub unsafe fn NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
        this: *mut Self,
        str_: base_Vector_d161b<u8>,
        utf8_variant: Utf8Variant,
        allocation: AllocationType,
    ) -> MaybeHandle<String_> {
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
        meta_map: DirectHandle<Map>,
        type_: InstanceType,
        instance_size: i32,
        elements_kind: ElementsKind,
        inobject_properties: i32,
        allocation_type: AllocationType,
    ) -> DirectHandle<Map> {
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
    ) -> Handle<JSArray> {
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
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
    ) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
                this,
                constructor,
                template_index,
                VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
            ),
        )
    }

    #[inline]
    pub unsafe fn NewError_Handle_Object_DirectHandle_JSFunction(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
                this,
                constructor,
                template_index,
                VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                    __begin_: &[DirectHandle::<Object>::internal_new_T_674_f08ef(args)]
                        as *const [DirectHandle<Object>; 1]
                        as *const DirectHandle<Object>,
                    __size_: 1,
                }),
            ),
        )
    }

    #[inline]
    pub unsafe fn NewError_Handle_String_(
        this: *mut Self,
        constructor: DirectHandle<JSFunction>,
        template_index: MessageTemplate,
        args: Handle<String_>,
    ) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Self::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
                this,
                constructor,
                template_index,
                VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                    __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args)]
                        as *const [DirectHandle<Object>; 1]
                        as *const DirectHandle<Object>,
                    __size_: 1,
                }),
            ),
        )
    }

    #[inline]
    pub unsafe fn ShadowRealmNewTypeErrorCopy_DirectHandle_String_(
        this: *mut Self,
        original: DirectHandle<Object>,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
    ) -> DirectHandle<JSObject> {
        Self::ShadowRealmNewTypeErrorCopy(
            this,
            original,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<String_>(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<String_>(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_f08ef(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewError_Handle_String__Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewEvalError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewEvalError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewEvalError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewEvalError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_f08ef(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewEvalError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewEvalError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_76d3(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: Handle<String_>,
        args_4: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    args,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                    DirectHandle::<Object>::new_T_669::<String_>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_DirectHandle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[args] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_5e7b(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
        args_3: DirectHandle<String_>,
        args_4: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<String_>(args),
                    DirectHandle::<Object>::new_T_669::<String_>(args_3),
                    DirectHandle::<Object>::new_T_669::<String_>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_3487(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(args), args_3]
                    as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__b82b(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: Handle<String_>,
        args_4: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewRangeError_Handle_String__Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewRangeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewReferenceError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewReferenceError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_f08ef(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSuppressedError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewSuppressedError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_5d75(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
        args_3: DirectHandle<String_>,
        args_4: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<String_>(args),
                    DirectHandle::<Object>::new_T_669::<String_>(args_3),
                    DirectHandle::<Object>::new_T_669::<String_>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_d5f4(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
        args_3: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<String_>(args),
                    DirectHandle::<Object>::new_T_669::<String_>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_cd22(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
        args_3: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_DirectHandle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::new_T_669::<String_>(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_Handle_String__cee4(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: DirectHandle<String_>,
    ) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::new_T_669::<String_>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewSyntaxError_Handle_String_(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewSyntaxError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args)]
                    as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_254d(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Name>,
        args_3: Handle<JSAny>,
        args_4: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<Name>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(args_3),
                    args_4,
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_f36f(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[args, args_3] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_1e0f(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
        args_3: Handle<String_>,
        args_4: DirectHandle<JSAny>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    args,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                    DirectHandle::<Object>::new_T_669::<JSAny>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[args] as *const [DirectHandle<Object>; 1] as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_d8f2(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
        args_3: DirectHandle<String_>,
        args_4: DirectHandle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<String_>(args),
                    DirectHandle::<Object>::new_T_669::<String_>(args_3),
                    args_4,
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_9a41(
        this: *mut Self,
        template_index: MessageTemplate,
        args: DirectHandle<String_>,
        args_3: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::new_T_669::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_32ef(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<InternalizedString>,
        args_3: Handle<String_>,
        args_4: DirectHandle<JSArray>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(args),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_3),
                    DirectHandle::<Object>::new_T_669::<JSArray>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Object_4c1c(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
        args_3: DirectHandle<Name>,
        args_4: DirectHandle<JSReceiver>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args),
                    DirectHandle::<Object>::new_T_669::<Name>(args_3),
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Object_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
        args_3: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[DirectHandle::<Object>::internal_new_T_674_f08ef(args)] as *const [DirectHandle<Object>; 1]
                    as *const DirectHandle<Object>,
                __size_: 1,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__ae2f(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: Handle<Object>,
        args_4: Handle<String_>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args_4),
                ] as *const [DirectHandle<Object>; 3] as *const DirectHandle<Object>,
                __size_: 3,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewTypeError_Handle_String__Handle_Object(
        this: *mut Self,
        template_index: MessageTemplate,
        args: Handle<String_>,
        args_3: Handle<Object>,
    ) -> Handle<JSObject> {
        Self::NewTypeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                __begin_: &[
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(args),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
                ] as *const [DirectHandle<Object>; 2] as *const DirectHandle<Object>,
                __size_: 2,
            }),
        )
    }

    #[inline]
    pub unsafe fn NewWasmSuspendError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewWasmSuspendError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn NewWasmRuntimeError(this: *mut Self, template_index: MessageTemplate) -> Handle<JSObject> {
        Self::NewWasmRuntimeError_Vector_const_DirectHandle_Object(
            this,
            template_index,
            VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>>::new()),
        )
    }

    #[inline]
    pub unsafe fn Uint32ToString(this: *mut Self, value: u32, check_cache: bool) -> DirectHandle<String_> {
        DirectHandle::<String_>::internal_new_T_674_f08ef(Self::SizeToString(this, value as usize, check_cache))
    }

    #[inline]
    pub unsafe fn NewForTest(this: *mut Self, map: DirectHandle<Map>, allocation: AllocationType) -> Tagged_HeapObject {
        Self::New(this, map, allocation)
    }
}

/// Helper class for creating JSFunction objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_JSFunctionBuilder {
    pub isolate_: *mut Isolate,
    pub sfi_: DirectHandle<SharedFunctionInfo>,
    pub context_: DirectHandle<Context>,
    pub maybe_map_: MaybeDirectHandle<Map>,
    pub maybe_feedback_cell_: MaybeDirectHandle<FeedbackCell>,
    pub maybe_code_: MaybeDirectHandle<Code>,
    pub allocation_type_: AllocationType,
}

impl Factory_JSFunctionBuilder {
    #[inline]
    pub unsafe fn set_map(this: *mut Self, v: DirectHandle<Map>) -> *mut Self {
        (*this).maybe_map_ = MaybeDirectHandle::<Map>::new_T_259::<Map>(v);
        this
    }

    #[inline]
    pub unsafe fn set_allocation_type(this: *mut Self, v: AllocationType) -> *mut Self {
        (*this).allocation_type_ = v;
        this
    }

    #[inline]
    pub unsafe fn set_feedback_cell(this: *mut Self, v: DirectHandle<FeedbackCell>) -> *mut Self {
        (*this).maybe_feedback_cell_ = MaybeDirectHandle::<FeedbackCell>::new_T_259::<FeedbackCell>(v);
        this
    }

    /// Explicitly sets the initial Code object installed into the
    /// JSDispatchTable instead of querying SharedFunctionInfo::GetCode.
    #[inline]
    pub unsafe fn set_code(this: *mut Self, v: DirectHandle<Code>) -> *mut Self {
        (*this).maybe_code_ = MaybeDirectHandle::<Code>::new_T_259::<Code>(v);
        this
    }
}

/// Allows creation of InstructionStream objects. It provides two build
/// methods, one of which tries to gracefully handle allocation failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Factory_CodeBuilder {
    pub isolate_: *mut Isolate,
    pub local_isolate_: *mut LocalIsolate,
    pub code_desc_: *const CodeDesc,
    pub kind_: CodeKind,
    pub self_reference_: MaybeHandle<Object>,
    pub builtin_: Builtin,
    pub inlined_bytecode_size_: u32,
    pub osr_offset_: BytecodeOffset,
    pub bytecode_offset_table_: MaybeHandle<TrustedByteArray>,
    pub source_position_table_: MaybeHandle<TrustedByteArray>,
    pub deoptimization_data_: MaybeHandle<DeoptimizationData>,
    pub interpreter_data_: MaybeHandle_3b26,
    pub profiler_data_: *mut BasicBlockProfilerData,
    pub is_context_specialized_: bool,
    pub is_turbofanned_: bool,
    pub stack_slots_: u32,
    pub parameter_count_: u16,
}

impl Factory_CodeBuilder {
    /// Sets the self-reference object in which a reference to the code object is
    /// stored. This allows generated code to reference its own InstructionStream
    /// object by using this handle.
    #[inline]
    pub unsafe fn set_self_reference(this: *mut Self, self_reference: Handle<Object>) -> *mut Self {
        (*this).self_reference_ = MaybeHandle::<Object>::new_T_39::<Object>(self_reference);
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
    pub unsafe fn set_source_position_table(this: *mut Self, table: Handle<TrustedByteArray>) -> *mut Self {
        (*this).source_position_table_ = MaybeHandle::<TrustedByteArray>::new_T_39::<TrustedByteArray>(table);
        this
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_table(this: *mut Self, table: Handle<TrustedByteArray>) -> *mut Self {
        (*this).bytecode_offset_table_ = MaybeHandle::<TrustedByteArray>::new_T_39::<TrustedByteArray>(table);
        this
    }

    #[inline]
    pub unsafe fn set_deoptimization_data(this: *mut Self, deopt_data: Handle<DeoptimizationData>) -> *mut Self {
        (*this).deoptimization_data_ = MaybeHandle::<DeoptimizationData>::new_T_39::<DeoptimizationData>(deopt_data);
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
        // NOLINT(readability/casting)
        this as *mut Isolate
    }
}
