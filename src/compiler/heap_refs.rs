// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/heap-refs.cc, src/compiler/heap-refs.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{kBoundedSizeShift, kCFunctionTag};
use crate::include::v8_maybe::{Maybe, Nothing_f64, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::any_of::__Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_094e0;
use crate::lib::__functional::function::__Cr_function_fn_4630d;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_ref_T_570_0a0c1, endl_i8_char_traits_i8, op_shl_StdoutStream_Brief_0,
    op_shl_StdoutStream_JSObjectRef_0, op_shl_StdoutStream_MapRef_0, op_shl_StdoutStream_Representation_0,
    op_shl_StdoutStream_StringRef_0, op_shl_StdoutStream_Tagged_HeapObject_0, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_string_0, op_shl_StdoutStream_usize_0, op_shl_i8_array_ref, op_shl_i8_ptr_ref, op_shl_u32_ref,
};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::unordered_map_FeedbackSource_0edb;
use crate::opaque::{HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::bit_field::{
    BitField_ElementsKind_2_6_u8, BitField_Kind_0_4, BitField_bool_27_1, BitField_i32_29_3, base_kMask_06b60,
    base_kShift_185f4, base_kShift_445f6, base_kShift_e82a8,
};
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5, base_op_and_T_T_da37f};
use crate::src::base::hashing::hash_value_i32;
use crate::src::base::hashmap::TemplateHashMapImpl_usize_3d41;
use crate::src::base::logging::{
    CmpGTImpl_i32_i32, CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_870b5,
    base_CmpEQImpl_T_T_424_b1995,
};
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::common::globals::{
    LanguageMode, MaybeAssignedFlag, RelaxedLoadTag, ScopeType, VariableMode, concurrency_mode, kAcquireLoad,
    kFunctionLiteralIdTopLevel, kRelaxedLoad, kSystemPointerSize, kTaggedSize, kTaggedSizeLog2,
};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, JSHeapBroker_MapUpdaterGuardIfNeeded, MakeRefAssumeMemoryFence_BytecodeArray,
    MakeRefAssumeMemoryFence_ClosureFeedbackCellArray, MakeRefAssumeMemoryFence_Context,
    MakeRefAssumeMemoryFence_DescriptorArray_Tagged_DescriptorArray,
    MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell, MakeRefAssumeMemoryFence_FixedArray_Tagged_FixedArray,
    MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject,
    MakeRefAssumeMemoryFence_InternalizedString_Tagged_InternalizedString, MakeRefAssumeMemoryFence_JSCallable,
    MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction, MakeRefAssumeMemoryFence_JSGlobalObject,
    MakeRefAssumeMemoryFence_JSGlobalProxy, MakeRefAssumeMemoryFence_JSObject, MakeRefAssumeMemoryFence_Map_Tagged_Map,
    MakeRefAssumeMemoryFence_Name_Tagged_Name, MakeRefAssumeMemoryFence_NativeContext,
    MakeRefAssumeMemoryFence_Object_Tagged_Object, MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo,
    MakeRefAssumeMemoryFence_ScriptContextTable, MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo,
    MakeRefAssumeMemoryFence_Smi, MakeRef_Context_Tagged_Context, MakeRef_FeedbackCell_Tagged_FeedbackCell,
    MakeRef_HeapObject_Tagged_HeapObject, MakeRef_Map, MakeRef_Map_Tagged_Map, MakeRef_Object_Tagged_Object,
    MakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo, TraceScope, TryMakeRefFromData_Map,
    TryMakeRef_Cell_Tagged_Cell, TryMakeRef_Code, TryMakeRef_FixedArrayBase, TryMakeRef_FunctionTemplateInfo,
    TryMakeRef_HeapObject_Tagged_HeapObject, TryMakeRef_JSObject_Tagged_JSObject, TryMakeRef_Map_Tagged_Map,
    TryMakeRef_Object, TryMakeRef_Object_Tagged_Object, TryMakeRef_PropertyCell_Tagged_PropertyCell,
    TryMakeRef_String__Tagged_String_, compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_0684f,
    compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_6f233,
    compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_1b8eb,
    compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_d1013, kAssumeMemoryFence, kCrashOnError,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::copies::base::hashing::hash_combine_usize;
use crate::src::copies::base::logging::{CmpEQImpl_ee2b, CmpLTImpl_u32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, UncheckedCast, op_shl_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::ic::call_optimization::{CallOptimization, CallOptimization_HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, load_handler_kind};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::numbers::conversions::{TryStringToDouble, TryStringToInt};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_Object_Object_Tagged, Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_00f89,
    internal_Cast_T_SourceLocation_520_16ead, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_97cd9, internal_Cast_T_SourceLocation_520_c6a5f,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextCell, ContextCell_State, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, ElementsKindToByteSize, FAST_STRING_WRAPPER_ELEMENTS,
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, IsFastElementsKind,
    IsFastOrNonextensibleOrSealedElementsKind, IsRabGsabTypedArrayElementsKind, IsSmiOrObjectElementsKind,
    IsStringWrapperElementsKind, IsTypedArrayElementsKind, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS, SLOW_STRING_WRAPPER_ELEMENTS,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    FixedDoubleArray, PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray,
};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo, IsAllocationSite, IsArrayBoilerplateDescription, IsBigInt, IsBytecodeArray, IsCell,
    IsCode, IsContext, IsContextCell, IsDataHandler, IsDescriptorArray, IsExternalString_Tagged_HeapObject,
    IsFeedbackCell, IsFeedbackVector, IsFixedArray, IsFixedArrayBase, IsFixedDoubleArray, IsFunctionTemplateInfo,
    IsHeapNumber, IsInternalizedString, IsJSArray, IsJSArray_Tagged_HeapObject, IsJSBoundFunction, IsJSDataView,
    IsJSFunction, IsJSFunctionWithPrototype, IsJSFunctionWithoutPrototype, IsJSGlobalObject, IsJSGlobalProxy,
    IsJSObject, IsJSPrimitiveWrapper, IsJSProxy, IsJSReceiver, IsJSTypedArray, IsMap, IsName, IsNativeContext,
    IsObjectBoilerplateDescription, IsPropertyArray, IsPropertyCell, IsRegExpBoilerplateDescription, IsScopeInfo,
    IsScriptContextTable, IsSeqString_Tagged_HeapObject, IsSharedFunctionInfo, IsSourceTextModule, IsString, IsSymbol,
    IsTemplateObjectDescription, IsThinString_Tagged_HeapObject, IsTuple2, IsUninitializedHeapNumber,
    IsWeakHomomorphicFixedArray,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::{
    InstanceType, IsAbstractCode, IsAccessCheckInfo, IsAccessorInfo_InstanceType, IsAccessorPair,
    IsAliasedArgumentsEntry, IsAllocationSite_InstanceType, IsArrayBoilerplateDescription_InstanceType, IsArrayList,
    IsAsyncGeneratorRequest, IsAsyncResumeTask, IsAtomRegExpData, IsAwaitContext, IsBigIntBase, IsBigInt_InstanceType,
    IsBigint64TypedArrayConstructor, IsBiguint64TypedArrayConstructor, IsBlockContext, IsBreakPoint, IsBreakPointInfo,
    IsByteArray, IsBytecodeArray_InstanceType, IsBytecodeWrapper, IsCallSiteInfo, IsCallableJSFunction, IsCallableTask,
    IsCallbackTask, IsCatchContext, IsCell_InstanceType, IsClassBoilerplate, IsClassPositions,
    IsClosureFeedbackCellArray, IsCodeWrapper, IsCode_InstanceType, IsConsString, IsContextCell_InstanceType,
    IsContext_InstanceType, IsCoverageInfo, IsCppGCManagedBase, IsCppHeapExternalObject, IsCppHeapPointerWrapperObject,
    IsDataHandler_InstanceType, IsDebugEvaluateContext, IsDebugInfo, IsDebugScriptScopeInfo,
    IsDescriptorArray_InstanceType, IsDictionaryTemplateInfo, IsDoubleStringCache, IsEmbedderDataArray, IsEnumCache,
    IsEphemeronHashTable, IsErrorStackData, IsEvalContext, IsExposedTrustedObject, IsExternalOneByteString,
    IsExternalString, IsExternalTwoByteString, IsFeedbackCell_InstanceType, IsFeedbackMetadata,
    IsFeedbackVector_InstanceType, IsFiller, IsFixedArrayBase_InstanceType, IsFixedArrayExact,
    IsFixedArray_InstanceType, IsFixedDoubleArray_InstanceType, IsFloat16TypedArrayConstructor,
    IsFloat32TypedArrayConstructor, IsFloat64TypedArrayConstructor, IsForInEnumeratorHolder, IsForeign, IsFreeSpace,
    IsFreeSpaceOrFiller, IsFunctionContext, IsFunctionTemplateInfo_InstanceType, IsFunctionTemplateRareData,
    IsGcSafeCode, IsGlobalDictionary, IsHashSeedWrapper, IsHashTable, IsHeapNumber_InstanceType, IsHole,
    IsInstructionStream, IsInt16TypedArrayConstructor, IsInt32TypedArrayConstructor, IsInt8TypedArrayConstructor,
    IsInterceptorInfo, IsInternalizedString_InstanceType, IsInterpreterData, IsIrRegExpData,
    IsJSAPIObjectWithEmbedderSlots, IsJSApiObject, IsJSApiWrapperObject, IsJSArgumentsObject, IsJSArrayBuffer,
    IsJSArrayBufferView, IsJSArrayConstructor, IsJSArrayIterator, IsJSArrayIteratorPrototype, IsJSArray_InstanceType,
    IsJSAsyncDisposableStack, IsJSAsyncFromSyncIterator, IsJSAsyncFunctionObject, IsJSAsyncGeneratorObject,
    IsJSBoundFunction_InstanceType, IsJSClassConstructor, IsJSCollator, IsJSCollection, IsJSCollectionIterator,
    IsJSContextExtensionObject, IsJSCustomElementsObject, IsJSDataViewOrRabGsabDataView, IsJSDataView_InstanceType,
    IsJSDate, IsJSDateTimeFormat, IsJSDeferredModuleNamespace, IsJSDetachedTypedArray, IsJSDisplayNames,
    IsJSDisposableStackBase, IsJSDurationFormat, IsJSError, IsJSExternalObject, IsJSFinalizationRegistry,
    IsJSFunctionOrBoundFunctionOrWrappedFunction, IsJSFunctionWithPrototype_InstanceType,
    IsJSFunctionWithoutPrototype_InstanceType, IsJSFunction_InstanceType, IsJSGeneratorObject,
    IsJSGlobalObject_InstanceType, IsJSGlobalProxy_InstanceType, IsJSInternalPrototypeBase, IsJSIteratorConcatHelper,
    IsJSIteratorDropHelper, IsJSIteratorFilterHelper, IsJSIteratorFlatMapHelper, IsJSIteratorHelper,
    IsJSIteratorHelperSimple, IsJSIteratorMapHelper, IsJSIteratorPrototype, IsJSIteratorTakeHelper,
    IsJSIteratorZipHelper, IsJSIteratorZipKeyedHelper, IsJSLastDummyApiObject, IsJSListFormat, IsJSLocale, IsJSMap,
    IsJSMapIterator, IsJSMapIteratorPrototype, IsJSMapKeyIterator, IsJSMapKeyValueIterator, IsJSMapValueIterator,
    IsJSMessageObject, IsJSModuleNamespace, IsJSNumberFormat, IsJSObjectExact, IsJSObjectPrototype,
    IsJSObjectWithEmbedderSlots, IsJSObject_InstanceType, IsJSPluralRules, IsJSPrimitiveWrapper_InstanceType,
    IsJSPromise, IsJSPromiseConstructor, IsJSPromisePrototype, IsJSProxy_InstanceType, IsJSRabGsabDataView,
    IsJSRawJson, IsJSReceiver_InstanceType, IsJSRegExp, IsJSRegExpConstructor, IsJSRegExpPrototype,
    IsJSRegExpStringIterator, IsJSRelativeTimeFormat, IsJSSegmentIterator, IsJSSegmenter, IsJSSegments, IsJSSet,
    IsJSSetIterator, IsJSSetIteratorPrototype, IsJSSetKeyValueIterator, IsJSSetPrototype, IsJSSetValueIterator,
    IsJSShadowRealm, IsJSSpecialApiObject, IsJSSpecialObject, IsJSStringIterator, IsJSStringIteratorPrototype,
    IsJSSyncDisposableStack, IsJSTemporalDuration, IsJSTemporalInstant, IsJSTemporalPlainDate,
    IsJSTemporalPlainDateTime, IsJSTemporalPlainMonthDay, IsJSTemporalPlainTime, IsJSTemporalPlainYearMonth,
    IsJSTemporalZonedDateTime, IsJSTypedArrayPrototype, IsJSTypedArray_InstanceType, IsJSV8BreakIterator,
    IsJSValidIteratorWrapper, IsJSWeakCollection, IsJSWeakMap, IsJSWeakRef, IsJSWeakSet, IsJSWrappedFunction,
    IsLoadHandler, IsMap_InstanceType, IsMaybeReadOnlyJSObject, IsMaybeReadOnlyJSObject_InstanceType, IsMegaDomHandler,
    IsMicrotask, IsModule, IsModuleContext, IsModuleRequest, IsNameDictionary, IsNameToIndexHashTable,
    IsName_InstanceType, IsNativeContext_InstanceType, IsNumberDictionary, IsObjectBoilerplateDescription_InstanceType,
    IsObjectTemplateInfo, IsOddball, IsOnHeapBasicBlockProfilerData, IsOneByteString_InstanceType, IsOrderedHashMap,
    IsOrderedHashSet, IsOrderedNameDictionary, IsPreparseData, IsPrimitiveHeapObject, IsPromiseCapability,
    IsPromiseFulfillReactionJobTask, IsPromiseReaction, IsPromiseReactionJobTask, IsPromiseRejectReactionJobTask,
    IsPromiseResolveThenableJobTask, IsPropertyCell_InstanceType, IsPropertyDescriptorObject, IsPropertyDictionary,
    IsProtectedFixedArray, IsProtectedWeakFixedArray, IsPrototypeInfo, IsPrototypeSharedClosureInfo,
    IsRegExpBoilerplateDescription_InstanceType, IsRegExpData, IsRegExpDataWrapper, IsRegExpMatchInfo,
    IsRegisteredSymbolTable, IsScopeInfo_InstanceType, IsScript, IsScriptContext, IsScriptContextTable_InstanceType,
    IsScriptOrModule, IsSeqOneByteString, IsSeqString, IsSeqTwoByteString, IsSharedFunctionInfoWrapper,
    IsSharedFunctionInfo_InstanceType, IsSimpleNameDictionary, IsSimpleNumberDictionary, IsSlicedString,
    IsSloppyArgumentsElements, IsSmallOrderedHashMap, IsSmallOrderedHashSet, IsSmallOrderedHashTable,
    IsSmallOrderedNameDictionary, IsSortState, IsSourceTextModuleInfoEntry, IsSourceTextModule_InstanceType,
    IsStackFrameInfo, IsStackTraceInfo, IsStoreHandler, IsString_InstanceType, IsStruct, IsSwissNameDictionary,
    IsSymbol_InstanceType, IsSyntheticModule, IsTemplateInfo, IsTemplateInfoWithProperties,
    IsTemplateObjectDescription_InstanceType, IsThinString, IsTransitionArray, IsTrustedByteArray, IsTrustedFixedArray,
    IsTrustedFixedArrayBase, IsTrustedForeign, IsTrustedObject, IsTrustedWeakFixedArray, IsTuple2_InstanceType,
    IsTurbofanBitsetType, IsTurbofanHeapConstantType, IsTurbofanOtherNumberConstantType, IsTurbofanRangeType,
    IsTurbofanType, IsTurbofanUnionType, IsTurboshaftFloat64RangeType, IsTurboshaftFloat64SetType,
    IsTurboshaftFloat64Type, IsTurboshaftType, IsTurboshaftWord32RangeType, IsTurboshaftWord32SetType,
    IsTurboshaftWord32Type, IsTurboshaftWord64RangeType, IsTurboshaftWord64SetType, IsTurboshaftWord64Type,
    IsTwoByteString_InstanceType, IsTypedArrayConstructor, IsUint16TypedArrayConstructor,
    IsUint32TypedArrayConstructor, IsUint8ClampedTypedArrayConstructor, IsUint8TypedArrayConstructor, IsUncompiledData,
    IsUncompiledDataWithPreparseData, IsUncompiledDataWithPreparseDataAndJob, IsUncompiledDataWithoutPreparseData,
    IsUncompiledDataWithoutPreparseDataWithJob, IsUninitializedHeapNumber_InstanceType, IsWasmArray,
    IsWasmCapiFunctionData, IsWasmContinuationObject, IsWasmCustomMap, IsWasmCustomMapWrapper, IsWasmDispatchTable,
    IsWasmDispatchTableForImports, IsWasmExceptionPackage, IsWasmExceptionTag, IsWasmExportedFunctionData,
    IsWasmFastApiCallData, IsWasmFuncRef, IsWasmFunctionData, IsWasmGlobalObject, IsWasmImportData,
    IsWasmInstanceObject, IsWasmInternalFunction, IsWasmMemoryObject, IsWasmModuleObject, IsWasmObject,
    IsWasmResumeData, IsWasmStackObject, IsWasmStringViewIter, IsWasmStruct, IsWasmSuspenderObject,
    IsWasmSuspendingObject, IsWasmTableObject, IsWasmTagObject, IsWasmTrustedInstanceData, IsWasmTypeInfo,
    IsWasmValueObject, IsWeakArrayList, IsWeakCell, IsWeakFixedArray, IsWeakHomomorphicFixedArray_InstanceType,
    IsWithContext,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::lookup::{ConcurrentLookupIterator, concurrent_lookup_iterator_search_cached_property};
use crate::src::objects::map::{Map, Map_Bits2, Map_Bits3};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{
    IsAnyHole, IsArgumentsMarker, IsBasicBlockCountersMarker, IsExceptionHole, IsFalse, IsHashTableHole, IsNull,
    IsNullOrUndefined, IsOptimizedOut, IsPromiseHole, IsPropertyCellHole, IsSelfReferenceMarker, IsStaleRegister,
    IsTdzHole, IsTerminationException, IsTheHole, IsTrue, IsUndefined, IsUndefinedContextCell,
    IsUndefined_Tagged_HeapObject, IsUninitializedHole,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{FieldStorageLocation, PropertyDetails, Representation, property_cell_type};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String_, ThinString};
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{
    JSAny, MaybeObject, Union_Smi_4234, Union_Smi_HeapNumber_66d4, Union_Smi_b316, Union_Undefined_b0bf,
    internal_Union_e13b5,
};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

/// There are several kinds of ObjectData values.
///
/// kSmi: The underlying V8 object is a Smi and the data is an instance of the
///   base class (ObjectData), i.e. it's basically just the handle.  Because the
///   object is a Smi, it's safe to access the handle in order to extract the
///   number value, and AsSmi() does exactly that.
///
/// kBackgroundSerializedHeapObject: The underlying V8 object is a HeapObject
///   and the data is an instance of the corresponding (most-specific) subclass,
///   e.g. JSFunctionData, which provides serialized information about the
///   object. Allows serialization from the background thread.
///
/// kUnserializedHeapObject: The underlying V8 object is a HeapObject and the
///   data is an instance of the base class (ObjectData), i.e. it basically
///   carries no information other than the handle.
///
/// kNeverSerializedHeapObject: The underlying V8 object is a (potentially
///   mutable) HeapObject and the data is an instance of ObjectData. Its handle
///   must be persistent so that the GC can update it at a safepoint. Via this
///   handle, the object can be accessed concurrently to the main thread.
///
/// kUnserializedReadOnlyHeapObject: The underlying V8 object is a read-only
///   HeapObject and the data is an instance of ObjectData. For
///   ReadOnlyHeapObjects, it is OK to access heap even from off-thread, so
///   these objects need not be serialized.
pub type ObjectDataKind = u8;
pub const kSmi: ObjectDataKind = 0;
pub const kBackgroundSerializedHeapObject: ObjectDataKind = 1;
pub const kUnserializedHeapObject: ObjectDataKind = 2;
pub const kNeverSerializedHeapObject: ObjectDataKind = 3;
pub const kUnserializedReadOnlyHeapObject: ObjectDataKind = 4;

pub unsafe fn Is64() -> bool { kSystemPointerSize == 8 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectData {
    pub object_: Handle<Object>,
    pub kind_: ObjectDataKind,
}

impl ObjectData {
    /// This constructor is called from CREATE_DATA macro and exists just for
    /// signature compatibility with HeapObjectData's constructor. We create
    /// ObjectData for Smis and never serialized/unserialized HeapObjects.
    #[inline]
    pub unsafe fn ctor_InstanceType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut Self,
        p3: InstanceType,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) {
        Self::ctor(this, broker, storage, object, kind);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut Self,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) {
        (*this).object_ = object;
        (*this).kind_ = kind;
        // This assignment ensures we don't end up inserting the same object
        // in an endless recursion.
        *storage = this;
        if JSHeapBroker::tracing_enabled(broker) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::ctor(t_1.p());
                crate::lib::__ostream::basic_ostream::op_shl::<StdoutStream>(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_Brief_0(
                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                op_shl_StdoutStream_usize_0(
                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                        __Cr_op_shl_StdoutStream_ref_T_570_0a0c1::<Self>(
                                            op_shl_i8_array_ref::<StdoutStream, 15>(
                                                op_shl_StdoutStream_string_0(t_1.live(), {
                                                    JSHeapBroker::Trace(t_2.p(), broker);
                                                    t_2.live()
                                                }),
                                                rt::literal(b"Creating data \0"),
                                            ),
                                            this,
                                        ),
                                        rt::literal(b" for handle \0"),
                                    ),
                                    object.base.address(),
                                ),
                                rt::literal(b" (\0"),
                            ),
                            &Brief::new::<1>(object.internal_op_deref_const_2e33d().base),
                        ),
                        rt::literal(b")\0"),
                    ),
                    b'\n' as i8,
                );
            }
        }
        // It is safe to access read only heap objects and builtins from a
        // background thread. When we read fields of these objects, we may create
        // ObjectData on the background thread.
        // This is safe too since we don't create handles but just get handles from
        // read only root table or builtins table.
        // All other objects need to be canonicalized in a persistent handle scope.
        // See CanonicalPersistentHandle().
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<Object> { self.object_ }

    #[inline]
    pub unsafe fn kind(self) -> ObjectDataKind { self.kind_ }

    #[inline]
    pub unsafe fn is_smi(self) -> bool { self.kind_ == kSmi }

    #[inline]
    pub unsafe fn should_access_heap(self) -> bool {
        const {
            assert!(
                (kUnserializedHeapObject as i32) < kNeverSerializedHeapObject as i32
                    && (kUnserializedHeapObject as i32) < kUnserializedReadOnlyHeapObject as i32
            )
        };
        self.kind_ >= kUnserializedHeapObject
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectData {
    pub object_: Handle<Object>,
    pub kind_: ObjectDataKind,
    /// This instance type defines HeapObjectData's subclass type and used by
    /// ObjectData::IsBlah() predicates. This works since usually we don't expect
    /// objects to drastically change their instance types - i.e. JSArray objects
    /// should always match IsJSArray(object) predicate even if V8 decides to
    /// change the object's instance type "a little bit". Example of an instance
    /// type change is JS_TYPED_ARRAY_TYPE -> JS_DETACHED_TYPED_ARRAY_TYPE.
    pub data_instance_type_: InstanceType,
    pub map_: *mut ObjectData,
}

impl HeapObjectData {
    #[inline]
    pub unsafe fn data_instance_type(this: *const Self) -> InstanceType { (*this).data_instance_type_ }

    #[inline]
    pub unsafe fn map(this: *const Self) -> *mut ObjectData { (*this).map_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellData {
    pub base: HeapObjectData,
    pub property_details_: PropertyDetails,
    pub value_: *mut ObjectData,
}

impl PropertyCellData {
    #[inline]
    pub unsafe fn property_details(this: *const Self) -> PropertyDetails {
        rt::check!(Self::serialized(this), V8_Fatal, c"serialized()");
        (*this).property_details_
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut ObjectData { (*this).value_ }

    #[inline]
    pub unsafe fn serialized(this: *const Self) -> bool { !(*this).value_.is_null() }
}

pub unsafe fn GetCFunctionsWithSignatures(
    ret: *mut ZoneVector<CFunctionInfoWithDetails>,
    function_overloads: internal_Tagged_c3d49<FixedArray>,
    isolate: *mut Isolate,
    zone: *mut Zone,
) {
    let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        function_overloads.op_arrow() as *const FixedArrayBase,
    ));
    *ret = ZoneVector::<CFunctionInfoWithDetails>::internal_new_usize_Zone_ptr_0b163(len as usize, zone);
    for i in 0..len {
        let c_function = Foreign::foreign_address::<{ kCFunctionTag }>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Foreign>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    function_overloads.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ) as *const CFunction;
        *ZoneVector::<CFunctionInfoWithDetails>::op_index(ret, i as usize) = CFunctionInfoWithDetails {
            address: (*c_function).GetAddress() as usize,
            signature: (*c_function).GetTypeInfo(),
        };
    }
}

impl PropertyCellData {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<PropertyCell>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::new_T_172::<PropertyCell>(object),
            kind,
        );
        (*this).property_details_ = PropertyDetails::Empty(property_cell_type::kNoCell);
        (*this).value_ = std::ptr::null_mut::<ObjectData>();
    }

    pub unsafe fn Cache(this: *mut Self, broker: *mut JSHeapBroker) -> bool {
        if Self::serialized(this) {
            return true;
        }
        let _tracer = rt::scoped(TraceScope::new_ObjectData_ptr(
            broker,
            this as *mut ObjectData,
            c"PropertyCellData::Serialize".as_ptr(),
        ));
        let cell = internal_Cast_T_SourceLocation_520_d4b93::<Object, PropertyCell>(
            (*(this as *const ObjectData)).object(),
            SourceLocation::CurrentIfDebug(),
        );
        // While this code runs on a background thread, the property cell might
        // undergo state transitions via calls to PropertyCell::Transition. These
        // transitions follow a certain protocol on which we rely here to ensure that
        // we only report success when we can guarantee consistent data. A key
        // property is that after transitioning from cell type A to B (A != B), there
        // will never be a transition back to A, unless A is kConstant and the new
        // value is the hole (i.e. the property cell was invalidated, which is a final
        // state).

        let property_details = PropertyCell::property_details_AcquireLoadTag(
            cell.internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        );
        let value = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            broker,
            PropertyCell::value_AcquireLoadTag(cell.internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad),
        );
        if JSHeapBroker::ObjectMayBeUninitialized_DirectHandle_Object(
            broker,
            DirectHandle::<Object>::internal_new_T_674_f08ef(value),
        ) {
            return false;
        }
        let property_details_again = PropertyCell::property_details_AcquireLoadTag(
            cell.internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        );
        if property_details.op_ne(property_details_again) {
            return false;
        }
        if property_details.cell_type() == property_cell_type::kInTransition {
            return false;
        }
        let value_data = JSHeapBroker::TryGetOrCreateData(broker, value, <Flags<u32>>::base_new_fa6b1());
        if value_data.is_null() {
            return false;
        }
        PropertyCell::CheckDataIsCompatible(property_details, value.internal_op_deref_const_2e33d());
        (*this).property_details_ = property_details;
        (*this).value_ = value_data;
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiverData {
    pub base: HeapObjectData,
}

impl JSReceiverData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSReceiver>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::new_T_172::<JSReceiver>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectData {
    pub base: JSReceiverData,
}

impl JSObjectData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSObject>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::ctor(
            this as *mut JSReceiverData,
            broker,
            storage,
            instance_type,
            Handle::<JSReceiver>::new_T_172::<JSObject>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyData {
    pub base: JSReceiverData,
}

impl JSProxyData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSProxy>,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::ctor(
            this as *mut JSReceiverData,
            broker,
            storage,
            instance_type,
            Handle::<JSReceiver>::new_T_172::<JSProxy>(object),
            kind,
        );
    }
}

/// Separate function for racy HeapNumber value read, so that we can explicitly
/// suppress it in TSAN.
pub unsafe fn RacyReadHeapNumberBits(value: internal_Tagged_c3d49<HeapNumber>) -> usize {
    let result = HeapNumber::value_as_bits(value.op_arrow());
    result
}

pub unsafe fn GetOwnFastConstantDataPropertyFromHeap(
    broker: *mut JSHeapBroker,
    holder: JSObjectRef,
    representation: Representation,
    field_index: FieldIndex,
) -> __Cr_optional_15d95<Tagged_Object> {
    let mut constant = __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
    // This check to ensure the live map is the same as the cached map to
    // to protect us against reads outside the bounds of the heap. This could
    // happen if the Ref was created in a prior GC epoch, and the object
    // shrunk in size. It might end up at the edge of a heap boundary. If
    // we see that the map is the same in this GC epoch, we are safe.
    let map = HeapObject::map_AcquireLoadTag(
        JSObjectRef::object(&raw const holder).internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        kAcquireLoad,
    );
    if MapRef::object(&HeapObjectRef::map(&raw const holder.base.base, broker))
        .internal_op_deref_const_a21ff()
        .base
        .base
        .op_ne::<1>(map.base.base)
    {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_1, StdoutStream);
                rt::temp!(t_2, basic_string<i8>);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 32>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_JSObjectRef_0(
                                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"Map changed for \0"),
                                            ),
                                            holder,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            348,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
    }
    if field_index.is_inobject() {
        // The main thread can store into this field while we read it. The race is
        // benign: the snapshot protocol keeps the load in bounds, and
        // OwnConstantDataPropertyDependency revalidates the value on the main
        // thread.
        constant = JSObject::RawInobjectPropertyAt(
            JSObjectRef::object(&raw const holder).internal_op_arrow_const_e867b().op_arrow(),
            map,
            field_index,
        );
        if !constant.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, basic_string<i8>);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_i8_array_ref::<StdoutStream, 19>(
                                                op_shl_StdoutStream_JSObjectRef_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 19>(
                                                        op_shl_i8_array_ref::<StdoutStream, 9>(
                                                            op_shl_StdoutStream_string_0(t_3.live(), {
                                                                JSHeapBroker::Trace(t_4.p(), broker);
                                                                t_4.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Constant field in \0"),
                                                    ),
                                                    holder,
                                                ),
                                                rt::literal(b" is unsafe to read\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                362,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
    } else {
        let raw_properties_or_hash = JSReceiver::raw_properties_or_hash_RelaxedLoadTag(
            JSObjectRef::object(&raw const holder).internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
            kRelaxedLoad,
        );
        // Ensure that the object is safe to inspect.
        if JSHeapBroker::ObjectMayBeUninitialized(broker, raw_properties_or_hash.base) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        if !IsPropertyArray(raw_properties_or_hash.base) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_5, StdoutStream);
                    rt::temp!(t_6, basic_string<i8>);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                                op_shl_StdoutStream_JSObjectRef_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 45>(
                                                        op_shl_i8_array_ref::<StdoutStream, 9>(
                                                            op_shl_StdoutStream_string_0(t_5.live(), {
                                                                JSHeapBroker::Trace(t_6.p(), broker);
                                                                t_6.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Expected PropertyArray for backing store in \0"),
                                                    ),
                                                    holder,
                                                ),
                                                rt::literal(b".\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                375,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        let properties = internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_b316, PropertyArray>(
            raw_properties_or_hash,
            SourceLocation::CurrentIfDebug(),
        );
        let array_index = field_index.outobject_array_index();
        if (array_index as u32)
            < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length_AcquireLoadTag(
                properties.op_arrow(),
                kAcquireLoad,
            ))
        {
            __Cr_optional_15d95::<Tagged_Object>::__Cr_op_assign_T_444_1bbeb(
                &raw mut constant,
                PropertyArray::get(properties.op_arrow(), array_index),
            );
        } else {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_7, StdoutStream);
                    rt::temp!(t_8, basic_string<i8>);
                    StdoutStream::ctor(t_7.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_i8_array_ref::<StdoutStream, 18>(
                                                op_shl_StdoutStream_JSObjectRef_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 19>(
                                                        op_shl_i8_array_ref::<StdoutStream, 9>(
                                                            op_shl_StdoutStream_string_0(t_7.live(), {
                                                                JSHeapBroker::Trace(t_8.p(), broker);
                                                                t_8.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"Backing store for \0"),
                                                    ),
                                                    holder,
                                                ),
                                                rt::literal(b" not long enough.\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                386,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
    }
    // We might read the uninitialized sentinel, if we race with the main
    // thread adding a new property to the object (having set the map, but not
    // yet initialised the property value). Since this is a tight race, it won't
    // happen very often, so we can just abort the load.
    // TODO(leszeks): We could instead sleep/yield and spin the load, since the
    // timing on this is tight enough that we wouldn't delay the compiler thread
    // by much.
    if IsUninitializedHole(*__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut constant))
        || IsUninitializedHeapNumber(*__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut constant))
    {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_9, StdoutStream);
                rt::temp!(t_10, basic_string<i8>);
                StdoutStream::ctor(t_9.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 32>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_i8_array_ref::<StdoutStream, 29>(
                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                op_shl_StdoutStream_string_0(t_9.live(), {
                                                    JSHeapBroker::Trace(t_10.p(), broker);
                                                    t_10.live()
                                                }),
                                                rt::literal(b"Missing \0"),
                                            ),
                                            rt::literal(b"Read uninitialized property.\0"),
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            399,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
    }
    // {constant} needs to pass the gc predicate before we can introspect on it.
    if JSHeapBroker::ObjectMayBeUninitialized(
        broker,
        *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut constant),
    ) {
        return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
    }
    // Ensure that {constant} matches the {representation} we expect for the
    // field.
    if !Object::FitsRepresentation(
        *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_67575(&raw mut constant),
        representation,
        false,
    ) {
        let repString: *const i8 =
            if IsSmi_Tagged_Object(*__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_67575(&raw mut constant)) {
                c"Smi".as_ptr()
            } else {
                (if IsHeapNumber(*__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_67575(&raw mut constant)) {
                    rt::literal(b"HeapNumber\0")
                } else {
                    rt::literal(b"HeapObject\0")
                }) as *const i8
            };
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::temp!(t_11, StdoutStream);
                rt::temp!(t_12, basic_string<i8>);
                StdoutStream::ctor(t_11.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_StdoutStream_i32_0(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_i8_array_ref::<StdoutStream, 32>(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_i8_ptr_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 19>(
                                                op_shl_StdoutStream_Representation_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 12>(
                                                        op_shl_StdoutStream_JSObjectRef_0(
                                                            op_shl_i8_array_ref::<StdoutStream, 31>(
                                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                    op_shl_StdoutStream_string_0(t_11.live(), {
                                                                        JSHeapBroker::Trace(t_12.p(), broker);
                                                                        t_12.live()
                                                                    }),
                                                                    rt::literal(b"Missing \0"),
                                                                ),
                                                                rt::literal(b"Mismatched representation for \0"),
                                                            ),
                                                            holder,
                                                        ),
                                                        rt::literal(b". Expected \0"),
                                                    ),
                                                    &raw const representation,
                                                ),
                                                rt::literal(b", but object is a \0"),
                                            ),
                                            repString,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                ),
                                rt::literal(b":\0"),
                            ),
                            415,
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
    }
    constant
}

/// Tries to get the property at {dict_index}. If we are within bounds of the
/// object, we are guaranteed to see valid heap words even if the data is wrong.
pub unsafe fn GetOwnDictionaryPropertyFromHeap(
    broker: *mut JSHeapBroker,
    receiver: DirectHandle<JSObject>,
    dict_index: InternalIndex,
) -> OptionalRef<ObjectRef> {
    // DictionaryPropertyAt will check that we are within the bounds of the
    // object.
    let mut maybe_constant =
        JSObject::DictionaryPropertyAt(receiver, dict_index, Isolate::heap(JSHeapBroker::isolate(broker)));
    if !maybe_constant.__Cr_to_bool_const_b2e93() {
        return OptionalRef::<ObjectRef>::new();
    }
    let constant = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
        broker,
        *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut maybe_constant),
    );
    TryMakeRef_Object(broker, constant, <Flags<u32>>::base_new_fa6b1())
}

/// Separate function for racy JSTypedArray length read, so that we can
/// explicitly suppress it in TSAN.
pub unsafe fn RacyReadJSTypedArrayLength(object: internal_Tagged_c3d49<JSTypedArray>) -> usize {
    let field_address = HeapObject::address(object.op_arrow() as *const HeapObject)
        .wrapping_add(offset_of!(JSArrayBufferView, raw_byte_length_));
    let raw_value = base_ReadUnalignedValue_usize_28_77a81::<usize>(field_address);
    let result = raw_value >> kBoundedSizeShift;
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayData {
    pub base: JSObjectData,
    pub byte_length_: usize,
}

impl JSTypedArrayData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSTypedArray>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSTypedArray>(object),
            kind,
        );
        let length = RacyReadJSTypedArrayLength(object.internal_op_deref_const_a21ff());
        if JSArrayBuffer::was_detached_AcquireLoadTag(
            JSArrayBufferView::buffer(object.internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView)
                .op_arrow(),
            kAcquireLoad,
        ) {
            (*this).byte_length_ = 0;
        } else {
            (*this).byte_length_ = length;
        }
    }

    #[inline]
    pub unsafe fn byte_length(this: *const Self) -> usize { (*this).byte_length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewData {
    pub base: JSObjectData,
}

impl JSDataViewData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSDataView>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSDataView>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapperData {
    pub base: JSObjectData,
}

impl JSPrimitiveWrapperData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSPrimitiveWrapper>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSPrimitiveWrapper>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunctionData {
    pub base: JSObjectData,
}

impl JSBoundFunctionData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSBoundFunction>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSBoundFunction>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionData {
    pub base: JSObjectData,
    /// Only used while this data is queued for caching, see
    /// JSHeapBroker::DrainJSFunctionCacheWorklist.
    pub next_in_cache_worklist_: *mut JSFunctionData,
    pub used_fields_: Flags<u32>,
    pub prototype_or_initial_map_: *mut ObjectData,
    pub has_initial_map_: bool,
    pub has_instance_prototype_: bool,
    pub PrototypeRequiresRuntimeLookup_: bool,
    pub context_: *mut ObjectData,
    /// Derives from prototype_or_initial_map_.
    pub initial_map_: *mut MapData,
    /// Derives from prototype_or_initial_map_.
    pub instance_prototype_: *mut ObjectData,
    pub shared_: *mut ObjectData,
    pub feedback_cell_: *mut ObjectData,
    /// Derives from
    /// prototype_or_initial_map_.
    pub initial_map_instance_size_with_min_slack_: i32,
}

impl JSFunctionData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSFunction>(object),
            kind,
        );
        (*this).next_in_cache_worklist_ = std::ptr::null_mut::<Self>();
        (*this).used_fields_ = <Flags<u32>>::base_new_fa6b1();
        (*this).prototype_or_initial_map_ = std::ptr::null_mut::<ObjectData>();
        (*this).has_initial_map_ = false;
        (*this).has_instance_prototype_ = false;
        (*this).PrototypeRequiresRuntimeLookup_ = false;
        (*this).context_ = std::ptr::null_mut::<ObjectData>();
        (*this).initial_map_ = std::ptr::null_mut::<MapData>();
        (*this).instance_prototype_ = std::ptr::null_mut::<ObjectData>();
        (*this).shared_ = std::ptr::null_mut::<ObjectData>();
        (*this).feedback_cell_ = std::ptr::null_mut::<ObjectData>();
        JSHeapBroker::AddToJSFunctionCacheWorklist(broker, this);
    }

    #[inline]
    pub unsafe fn has_initial_map(this: *const Self) -> bool { (*this).has_initial_map_ }

    #[inline]
    pub unsafe fn has_instance_prototype(this: *const Self) -> bool { (*this).has_instance_prototype_ }

    #[inline]
    pub unsafe fn PrototypeRequiresRuntimeLookup(this: *const Self) -> bool { (*this).PrototypeRequiresRuntimeLookup_ }

    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut ObjectData { (*this).context_ }

    #[inline]
    pub unsafe fn initial_map(this: *const Self) -> *mut MapData { (*this).initial_map_ }

    #[inline]
    pub unsafe fn instance_prototype(this: *const Self) -> *mut ObjectData { (*this).instance_prototype_ }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> *mut ObjectData { (*this).shared_ }

    #[inline]
    pub unsafe fn raw_feedback_cell(this: *const Self) -> *mut ObjectData { (*this).feedback_cell_ }

    #[inline]
    pub unsafe fn initial_map_instance_size_with_min_slack(this: *const Self) -> i32 {
        (*this).initial_map_instance_size_with_min_slack_
    }
}

/// Track serialized fields that are actually used, in order to relax
/// ConsistentJSFunctionView dependency validation as much as possible.
pub type JSFunctionData_UsedField = u32;
impl JSFunctionData {
    pub const kHasFeedbackVector: JSFunctionData_UsedField = 1 << 0;
    pub const kPrototypeOrInitialMap: JSFunctionData_UsedField = 1 << 1;
    pub const kHasInitialMap: JSFunctionData_UsedField = 1 << 2;
    pub const kHasInstancePrototype: JSFunctionData_UsedField = 1 << 3;
    pub const kPrototypeRequiresRuntimeLookup: JSFunctionData_UsedField = 1 << 4;
    pub const kInitialMap: JSFunctionData_UsedField = 1 << 5;
    pub const kInstancePrototype: JSFunctionData_UsedField = 1 << 6;
    pub const kFeedbackVector: JSFunctionData_UsedField = 1 << 7;
    pub const kFeedbackCell: JSFunctionData_UsedField = 1 << 8;
    pub const kInitialMapInstanceSizeWithMinSlack: JSFunctionData_UsedField = 1 << 9;

    #[inline]
    pub unsafe fn has_any_used_field(this: *const Self) -> bool { (*this).used_fields_.to_u32() != 0 }

    #[inline]
    pub unsafe fn has_used_field(this: *const Self, used_field: JSFunctionData_UsedField) -> bool {
        base_op_and_T_T_26ac5((*this).used_fields_, used_field).to_u32() != 0
    }

    #[inline]
    pub unsafe fn set_used_field(this: *mut Self, used_field: JSFunctionData_UsedField) {
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut (*this).used_fields_, used_field);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototypeData {
    pub base: JSFunctionData,
}

impl JSFunctionWithoutPrototypeData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::ctor(this as *mut JSFunctionData, broker, storage, instance_type, object, kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototypeData {
    pub base: JSFunctionData,
}

impl JSFunctionWithPrototypeData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) {
        JSFunctionData::ctor(this as *mut JSFunctionData, broker, storage, instance_type, object, kind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntData {
    pub base: HeapObjectData,
    pub as_uint64_: usize,
    pub as_int64_: isize,
    pub lossless_: bool,
}

impl BigIntData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<BigInt>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::new_T_172::<BigInt>(object),
            kind,
        );
        (*this).as_uint64_ =
            BigInt::AsUint64(object.internal_op_arrow_const_e867b().op_arrow(), std::ptr::null_mut::<bool>());
        (*this).as_int64_ =
            BigInt::AsInt64(object.internal_op_arrow_const_e867b().op_arrow(), &raw mut (*this).lossless_);
    }

    #[inline]
    pub unsafe fn AsUint64(this: *const Self) -> usize { (*this).as_uint64_ }

    #[inline]
    pub unsafe fn AsInt64(this: *const Self, lossless: *mut bool) -> isize {
        *lossless = (*this).lossless_;
        (*this).as_int64_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapData {
    pub base: HeapObjectData,
    // The following fields should be const in principle, but construction
    // requires locking the MapUpdater lock. For this reason, it's easier to
    // initialize these inside the constructor body, not in the initializer list.
    pub instance_type_: InstanceType,
    pub instance_size_: i32,
    pub inobject_properties_start_or_constructor_function_index_: u8,
    pub bit_field2_: Map_Bits2,
    pub bit_field3_: Map_Bits3,
    pub unused_property_fields_: i32,
    pub is_abandoned_prototype_map_: bool,
    pub in_object_properties_: i32,
}

impl MapData {
    #[inline]
    pub unsafe fn instance_type(this: *const Self) -> InstanceType { (*this).instance_type_ }

    #[inline]
    pub unsafe fn instance_size(this: *const Self) -> i32 { (*this).instance_size_ }

    #[inline]
    pub unsafe fn bit_field2(this: *const Self) -> Map_Bits2 { (*this).bit_field2_ }

    #[inline]
    pub unsafe fn bit_field3(this: *const Self) -> Map_Bits3 { (*this).bit_field3_ }

    #[inline]
    pub unsafe fn in_object_properties(this: *const Self) -> i32 {
        rt::check!(
            IsJSObject_InstanceType(Self::instance_type(this)),
            V8_Fatal,
            c"InstanceTypeChecker::IsJSObject(instance_type())"
        );
        (*this).in_object_properties_
    }

    #[inline]
    pub unsafe fn GetInObjectPropertiesStartInWords(this: *const Self) -> u8 {
        (*this).inobject_properties_start_or_constructor_function_index_
    }

    #[inline]
    pub unsafe fn GetConstructorFunctionIndex(this: *const Self) -> i32 {
        (*this).inobject_properties_start_or_constructor_function_index_ as i32
    }

    #[inline]
    pub unsafe fn UnusedPropertyFields(this: *const Self) -> i32 { (*this).unused_property_fields_ }

    #[inline]
    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool { (*this).is_abandoned_prototype_map_ }
}

pub unsafe fn InstanceSizeWithMinSlack(mut broker: *mut JSHeapBroker, map: MapRef) -> i32 {
    // This operation is split into two phases (1. map collection, 2. map
    // processing). This is to avoid having to take two locks
    // (full_transition_array_access and map_updater_access) at once and thus
    // having to deal with related deadlock issues.
    let mut maps = ZoneVector::<Handle<Map>>::new(JSHeapBroker::zone(broker));
    ZoneVector::<Handle<Map>>::internal_push_back_T_ed28d(&raw mut maps, &mut MapRef::object(&raw const map));
    // Has to be an initial map.
    {
        rt::temp!(t_1, __Cr_function_fn_4630d);
        TransitionsAccessor::TraverseTransitionTree(
            &mut TransitionsAccessor::new(
                JSHeapBroker::isolate(broker),
                MapRef::object(&raw const map).internal_op_deref_const_a21ff(),
                InstanceSizeWithMinSlack_kConcurrentAccess,
            ),
            {
                __Cr_function_fn_4630d::__Cr_ctor_Lambda_void_Lambda_647_a6fd7(
                    t_1.p(),
                    InstanceSizeWithMinSlack_Lambda { maps: &raw mut maps, broker: &raw mut broker },
                );
                t_1.live()
            },
        );
    }
    // The lock is needed for UnusedPropertyFields and InstanceSizeFromSlack.
    rt::local!(mumd_scope, JSHeapBroker_MapUpdaterGuardIfNeeded);
    JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(mumd_scope, broker);
    let _mumd_scope = rt::guard(mumd_scope);
    let mut slack: i32 = i32::MAX;
    for at_1 in rt::each(ZoneVector::<Handle<Map>>::begin(&raw mut maps), ZoneVector::<Handle<Map>>::end(&raw mut maps))
    {
        let m = DirectHandle::<Map>::internal_new_T_674_f08ef(*at_1);
        slack = slack.min(Map::UnusedPropertyFields(m.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
    }
    Map::InstanceSizeFromSlack(MapRef::object(&raw const map).internal_op_arrow_const_e867b().op_arrow(), slack)
}

pub const InstanceSizeWithMinSlack_kConcurrentAccess: bool = true;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceSizeWithMinSlack_Lambda {
    pub maps: *mut ZoneVector<Handle<Map>>,
    pub broker: *mut *mut JSHeapBroker,
}

impl InstanceSizeWithMinSlack_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, m: internal_Tagged_c3d49<Map>) {
        ZoneVector::<Handle<Map>>::internal_push_back_T_ed28d(
            (*this).maps,
            &mut JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<Map>(*(*this).broker, m),
        );
    }
}

impl JSFunctionData {
    /// IMPORTANT: Keep this sync'd with JSFunctionData::IsConsistentWithHeapState.
    /// IMPORTANT: This runs deferred (see
    /// JSHeapBroker::DrainJSFunctionCacheWorklist) and must therefore not read
    /// cached fields of another JSFunctionData, which may not be cached yet; the
    /// DCHECKs in the accessors guard against that. Reading ObjectData kinds and
    /// MapData is fine, both are complete once their constructor has run.
    pub unsafe fn Cache(this: *mut Self, broker: *mut JSHeapBroker) {
        let _tracer = rt::scoped(TraceScope::new_ObjectData_ptr(
            broker,
            this as *mut ObjectData,
            c"JSFunctionData::Cache".as_ptr(),
        ));
        let function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                JSFunction,
            >(
                (*(this as *const ObjectData)).object(),
                SourceLocation::CurrentIfDebug(),
            ));
        // This function may run on the background thread and thus must be individual
        // fields in a thread-safe manner. Consistency between fields is *not*
        // guaranteed here, instead we verify it in `IsConsistentWithHeapState`,
        // called during job finalization. Relaxed loads are thus okay: we're
        // guaranteed to see an initialized JSFunction object, and after
        // initialization fields remain in a valid state.

        // `context` can be updated in-place with a newly allocated Context by
        // `Compiler::GetFunctionFromEval` using `kReleaseStore`, so it needs
        // `kAcquireLoad` to synchronize with the new Context's initialization.
        let context = MakeRefAssumeMemoryFence_Context(
            broker,
            JSFunction::context_AcquireLoadTag(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        (*this).context_ = ObjectRef::data(&raw const context.base.base);
        let shared = MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo(
            broker,
            JSFunction::shared_RelaxedLoadTag(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kRelaxedLoad,
            ),
        );
        (*this).shared_ = ObjectRef::data(&raw const shared.base.base);
        if JSFunction::has_prototype_slot(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            (*this).prototype_or_initial_map_ = JSHeapBroker::GetOrCreateData_eb42(
                broker,
                JSFunction::prototype_or_initial_map(
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
                <Flags<u32>>::base_new_T_a7beb(kAssumeMemoryFence),
            );
            // See JSFunctionWithPrototype::has_instance_prototype().
            (*this).has_instance_prototype_ =
                (*this).prototype_or_initial_map_ != ObjectRef::data(&JSHeapBroker::the_hole_value(broker).base);
            if (*this).has_instance_prototype_ {
                // Unwrap prototype_or_initial_map_ to get initial map and instance
                // prototype values. See JSFunction::initial_map() and
                // JSFunction::instance_prototype().
                let mut proto_or_map = (*this).prototype_or_initial_map_;
                if ObjectData::IsTuple2(proto_or_map) {
                    let tuple = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Tuple2>(
                        (*proto_or_map).object().internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    proto_or_map = JSHeapBroker::GetOrCreateData_Object(
                        broker,
                        Tuple2::value1_AcquireLoadTag(tuple.op_arrow(), kAcquireLoad),
                        <Flags<u32>>::base_new_T_a7beb(kAssumeMemoryFence),
                    );
                }
                (*this).has_initial_map_ = ObjectData::IsMap(proto_or_map);
                if (*this).has_initial_map_ {
                    (*this).initial_map_ = ObjectData::AsMap(proto_or_map);
                    let initial_map_ref = TryMakeRefFromData_Map(broker, (*this).initial_map_ as *mut ObjectData)
                        .compiler_value_const_c8d05();
                    if MapRef::IsInobjectSlackTrackingInProgress(&raw const initial_map_ref) {
                        (*this).initial_map_instance_size_with_min_slack_ =
                            InstanceSizeWithMinSlack(broker, initial_map_ref);
                    } else {
                        (*this).initial_map_instance_size_with_min_slack_ =
                            MapRef::instance_size(&raw const initial_map_ref);
                    }
                    let _cmp = CmpGTImpl_i32_i32((*this).initial_map_instance_size_with_min_slack_, 0);
                    rt::check!(_cmp, V8_Fatal, c"initial_map_instance_size_with_min_slack_ > 0");
                    (*this).instance_prototype_ =
                        ObjectRef::data(&compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_0684f::<
                            internal_Union_e13b5<JSReceiver, Null>,
                        >(
                            broker,
                            Map::prototype(
                                internal_Cast_T_SourceLocation_520_d4b93::<Object, Map>(
                                    (*((*this).initial_map_ as *const ObjectData)).object(),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                            ),
                        ));
                } else {
                    (*this).instance_prototype_ = proto_or_map;
                }
            }
        }
        (*this).PrototypeRequiresRuntimeLookup_ =
            JSFunction::PrototypeRequiresRuntimeLookup(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let feedback_cell = MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell(
            broker,
            JSFunction::raw_feedback_cell_AcquireLoadTag(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        (*this).feedback_cell_ = ObjectRef::data(&raw const feedback_cell.base.base);
    }

    /// IMPORTANT: Keep this sync'd with JSFunctionData::Cache.
    pub unsafe fn IsConsistentWithHeapState(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let f = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSFunction,
        >(
            (*(this as *const ObjectData)).object(),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*(*this).context_)
            .object()
            .internal_op_deref_const_2e33d()
            .base
            .op_ne::<1>(JSFunction::context(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_i8_array_ref::<StdoutStream, 20>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_1.live(), {
                                                        JSHeapBroker::Trace(t_2.p(), broker);
                                                        t_2.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"JSFunction::context\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                828,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        let _cmp = CmpEQImpl_ee2b(
            (*(*this).shared_).object().internal_op_deref_const_2e33d(),
            JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"*shared_->object() == f->shared()");
        if JSFunction::has_prototype_slot(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            if Self::has_used_field(this, Self::kPrototypeOrInitialMap)
                && (*(*this).prototype_or_initial_map_).object().internal_op_deref_const_2e33d().base.op_ne::<1>(
                    JSFunction::prototype_or_initial_map(
                        f.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        kAcquireLoad,
                    )
                    .base
                    .base,
                )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_3, StdoutStream);
                        rt::temp!(t_4, basic_string<i8>);
                        StdoutStream::ctor(t_3.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 37>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_3.live(), {
                                                            JSHeapBroker::Trace(t_4.p(), broker);
                                                            t_4.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::prototype_or_initial_map\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    838,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return false;
            }
            if Self::has_used_field(this, Self::kHasInitialMap)
                && (*this).has_initial_map_
                    != JSFunction::has_initial_map(f.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_5, StdoutStream);
                        rt::temp!(t_6, basic_string<i8>);
                        StdoutStream::ctor(t_5.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 28>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_5.live(), {
                                                            JSHeapBroker::Trace(t_6.p(), broker);
                                                            t_6.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::has_initial_map\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    843,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return false;
            }
            if Self::has_used_field(this, Self::kHasInstancePrototype)
                && (*this).has_instance_prototype_
                    != JSFunction::has_instance_prototype(f.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_7, StdoutStream);
                        rt::temp!(t_8, basic_string<i8>);
                        StdoutStream::ctor(t_7.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 35>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_7.live(), {
                                                            JSHeapBroker::Trace(t_8.p(), broker);
                                                            t_8.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::has_instance_prototype\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    848,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return false;
            }
        }
        if Self::has_initial_map(this) {
            if Self::has_used_field(this, Self::kInitialMap)
                && (*((*this).initial_map_ as *const ObjectData))
                    .object()
                    .internal_op_deref_const_2e33d()
                    .base
                    .op_ne::<1>(
                        JSFunction::initial_map(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
                    )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_9, StdoutStream);
                        rt::temp!(t_10, basic_string<i8>);
                        StdoutStream::ctor(t_9.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 24>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_9.live(), {
                                                            JSHeapBroker::Trace(t_10.p(), broker);
                                                            t_10.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::initial_map\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    859,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return false;
            }
            if Self::has_used_field(this, Self::kInitialMapInstanceSizeWithMinSlack)
                && (*this).initial_map_instance_size_with_min_slack_
                    != JSFunction::ComputeInstanceSizeWithMinSlack(
                        f.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        JSHeapBroker::isolate(broker),
                    )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_11, StdoutStream);
                        rt::temp!(t_12, basic_string<i8>);
                        StdoutStream::ctor(t_11.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 44>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_11.live(), {
                                                            JSHeapBroker::Trace(t_12.p(), broker);
                                                            t_12.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::ComputeInstanceSizeWithMinSlack\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    866,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return false;
            }
        }
        if (*this).has_instance_prototype_ {
            if Self::has_used_field(this, Self::kInstancePrototype)
                && (*(*this).instance_prototype_).object().internal_op_deref_const_2e33d().base.op_ne::<1>(
                    JSFunction::instance_prototype(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
                )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::temp!(t_13, StdoutStream);
                        rt::temp!(t_14, basic_string<i8>);
                        StdoutStream::ctor(t_13.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_i32_0(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_i8_array_ref::<StdoutStream, 32>(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_i8_array_ref::<StdoutStream, 31>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_13.live(), {
                                                            JSHeapBroker::Trace(t_14.p(), broker);
                                                            t_14.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"JSFunction::instance_prototype\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    876,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return false;
            }
        }
        if Self::has_used_field(this, Self::kPrototypeRequiresRuntimeLookup)
            && (*this).PrototypeRequiresRuntimeLookup_
                != JSFunction::PrototypeRequiresRuntimeLookup(f.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_15, StdoutStream);
                    rt::temp!(t_16, basic_string<i8>);
                    StdoutStream::ctor(t_15.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_i8_array_ref::<StdoutStream, 43>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_15.live(), {
                                                        JSHeapBroker::Trace(t_16.p(), broker);
                                                        t_16.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"JSFunction::PrototypeRequiresRuntimeLookup\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                885,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        if Self::has_used_field(this, Self::kFeedbackCell)
            && (*(*this).feedback_cell_).object().internal_op_deref_const_2e33d().base.op_ne::<1>(
                JSFunction::raw_feedback_cell(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            )
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_17, StdoutStream);
                    rt::temp!(t_18, basic_string<i8>);
                    StdoutStream::ctor(t_17.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_i8_array_ref::<StdoutStream, 30>(
                                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                                    op_shl_StdoutStream_string_0(t_17.live(), {
                                                        JSHeapBroker::Trace(t_18.p(), broker);
                                                        t_18.live()
                                                    }),
                                                    rt::literal(b"Missing \0"),
                                                ),
                                                rt::literal(b"JSFunction::raw_feedback_cell\0"),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                891,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return false;
        }
        true
    }
}

impl JSFunctionRef {
    /// Returns true, iff the serialized JSFunctionData contents are consistent
    /// with the state of the underlying JSFunction object. Must be called from
    /// the main thread.
    pub unsafe fn IsConsistentWithHeapState(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        JSFunctionData::IsConsistentWithHeapState(
            ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
            broker,
        )
    }
}

impl HeapObjectData {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<HeapObject>,
        kind: ObjectDataKind,
    ) {
        ObjectData::ctor(
            this as *mut ObjectData,
            broker,
            storage,
            Handle::<Object>::new_T_172::<HeapObject>(object),
            kind,
        );
        (*this).data_instance_type_ = instance_type;
        (*this).map_ = std::ptr::null_mut::<ObjectData>();
        // At this point, this object may already be in the RefsMap. GetOrCreateData
        // will lookup objects in there. If (e.g. due to in-sandbox corruption) the
        // object graph is such that we end up retrieving ourselves from the RefsMap
        // in the recursive GetOrCreateData call, then we'll see uninitialized data
        // for the map_ field. To avoid this, initialize it to nullptr first.
        (*this).map_ = JSHeapBroker::GetOrCreateData_Map(
            broker,
            HeapObject::map_AcquireLoadTag(object.internal_op_arrow_const_3ce6b().op_arrow(), kAcquireLoad),
            <Flags<u32>>::base_new_T_a7beb(kAssumeMemoryFence),
        );
        rt::check!(
            JSHeapBroker::mode(broker) != JSHeapBroker::kSerialized || kind == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn ctor_MapRef(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<HeapObject>,
        map: MapRef,
        kind: ObjectDataKind,
    ) {
        ObjectData::ctor(
            this as *mut ObjectData,
            broker,
            storage,
            Handle::<Object>::new_T_172::<HeapObject>(object),
            kind,
        );
        (*this).data_instance_type_ = instance_type;
        (*this).map_ = ObjectRef::data(&raw const map.base.base);
        rt::check!(
            JSHeapBroker::mode(broker) != JSHeapBroker::kSerialized || kind == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn TryGetBooleanValue(this: *const Self, broker: *mut JSHeapBroker) -> __Cr_optional_15d95<bool> {
        // Keep in sync with Object::BooleanValue.
        let result = Self::TryGetBooleanValueImpl(this, broker);
        result
    }

    pub unsafe fn TryGetBooleanValueImpl(this: *const Self, broker: *mut JSHeapBroker) -> __Cr_optional_15d95<bool> {
        let o = (*(this as *const ObjectData)).object().internal_op_deref_const_2e33d();
        let t = Self::GetMapInstanceType(this);
        if IsTrue(o) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true);
        } else if IsFalse(o) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
        } else if IsNullOrUndefined(o) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
        } else if {
            rt::local!(t_1, MapRef);
            MapRef::ctor(t_1, Self::map(this), true);
            MapRef::is_undetectable(t_1)
        } {
            // Undetectable object is false.
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
        } else if IsString_InstanceType(t) {
            // TODO(jgruber): Implement in possible cases.
            return __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        } else if IsHeapNumber_InstanceType(t) {
            return __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        } else if IsBigInt_InstanceType(t) {
            return __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        }
        __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true)
    }

    pub unsafe fn GetMapInstanceType(this: *const Self) -> InstanceType {
        let map_data = Self::map(this);
        if (*map_data).should_access_heap() {
            // The map instance type is used to check if a static_cast to the right
            // subclass is valid. We shouldn't read the value from the heap except if
            // it's coming from the ReadOnly pages.
            let _cmp = base_CmpEQImpl_T_T_424_b1995((*map_data).kind(), kUnserializedReadOnlyHeapObject);
            rt::check!(_cmp, V8_Fatal, c"map_data->kind() == kUnserializedReadOnlyHeapObject");
            return Map::instance_type(
                internal_Cast_T_SourceLocation_520_d4b93::<Object, Map>(
                    (*map_data).object(),
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            );
        }
        if this as *const ObjectData == map_data as *const ObjectData {
            // Handle infinite recursion in case this object is a meta map (i.e. has
            // itself as a map) by customizing ObjectData::AsMap() implementation
            // for the meta map case and reading instance type from this MapData
            // object.
            rt::check!(
                IsMap_InstanceType((*this).data_instance_type_),
                V8_Fatal,
                c"InstanceTypeChecker::IsMap(data_instance_type_)"
            );
            let _cmp =
                base_CmpEQImpl_T_T_424_b1995((*(this as *const ObjectData)).kind(), kBackgroundSerializedHeapObject);
            rt::check!(_cmp, V8_Fatal, c"kind() == kBackgroundSerializedHeapObject");
            return MapData::instance_type(this as *const MapData);
        }
        MapData::instance_type(ObjectData::AsMap(map_data))
    }
}

pub unsafe fn IsReadOnlyLengthDescriptor(broker: *mut JSHeapBroker, jsarray_map: MapRef) -> bool {
    let descriptors = MapRef::instance_descriptors(&raw const jsarray_map, broker);
    const {
        assert!(
            offset_of!(JSArray, length_) == JSObject::kHeaderSize as usize,
            "The length should be the first property on the descriptor array"
        )
    };
    let offset = InternalIndex::new(0);
    DescriptorArrayRef::GetPropertyDetails(&raw const descriptors, offset).IsReadOnly()
}

/// Important: this predicate does not check Protectors::IsNoElementsIntact. The
/// compiler checks protectors through the compilation dependency mechanism; it
/// doesn't make sense to do that here as part of every MapData construction.
/// Callers *must* take care to take the correct dependency themselves.
pub unsafe fn SupportsFastArrayIteration(broker: *mut JSHeapBroker, map: MapRef) -> bool {
    if MapRef::instance_type(&raw const map) != instance_types::JS_ARRAY_TYPE
        || !IsFastElementsKind(MapRef::elements_kind(&raw const map))
    {
        return false;
    }
    let prototype = MapRef::prototype(&raw const map, broker);
    ObjectRef::IsJSArray(&raw const prototype.base)
        && JSObjectRef::IsArrayOrObjectPrototype(&ObjectRef::AsJSArray(&raw const prototype.base).base, broker)
}

pub unsafe fn SupportsFastArrayResize(broker: *mut JSHeapBroker, map: MapRef) -> bool {
    SupportsFastArrayIteration(broker, map)
        && MapRef::is_extensible(&raw const map)
        && !MapRef::is_dictionary_map(&raw const map)
        && !IsReadOnlyLengthDescriptor(broker, map)
}

impl MapData {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<Map>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::new_T_172::<Map>(object),
            kind,
        );
        (*this).bit_field2_ = Map_Bits2::new();
        (*this).bit_field3_ = Map_Bits3::new();
        // This lock ensure that MapData can always be background-serialized, i.e.
        // while the lock is held the Map object may not be modified (except in
        // benign ways).
        // TODO(jgruber): Consider removing this lock by being smrt.
        rt::local!(mumd_scope, JSHeapBroker_MapUpdaterGuardIfNeeded);
        JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(mumd_scope, broker);
        let _mumd_scope = rt::guard(mumd_scope);
        // When background serializing the map, we can perform a lite serialization
        // since the MapRef will read some of the Map's fields directly.
        (*this).instance_type_ = Map::instance_type(object.internal_op_arrow_const_e867b().op_arrow());
        (*this).instance_size_ = Map::instance_size(object.internal_op_arrow_const_e867b().op_arrow());
        (*this).inobject_properties_start_or_constructor_function_index_ =
            Map::inobject_properties_start_or_constructor_function_index(
                object.internal_op_arrow_const_e867b().op_arrow(),
            );
        (*this).bit_field2_ = Map::bit_field2(object.internal_op_arrow_const_e867b().op_arrow());
        // Both bit_field3 (and below bit_field) are special fields: Even though most
        // of the individual bits inside of the bitfield could be read / written
        // non-atomically, the bitfield itself has to use atomic relaxed accessors
        // since some fields since can be modified in live objects.
        // TODO(solanes, v8:7790): Assess if adding the exclusive lock in more places
        // (e.g for set_has_non_instance_prototype) makes sense. Pros: these fields
        // can use the non-atomic accessors. Cons: We would be acquiring an exclusive
        // lock in more places.
        (*this).bit_field3_ = Map::relaxed_bit_field3(object.internal_op_arrow_const_e867b().op_arrow());
        (*this).is_abandoned_prototype_map_ =
            Map::is_abandoned_prototype_map(object.internal_op_arrow_const_e867b().op_arrow());
        if IsJSObject_InstanceType((*this).instance_type_) {
            (*this).unused_property_fields_ =
                Map::UnusedPropertyFields(object.internal_op_arrow_const_e867b().op_arrow());
            (*this).in_object_properties_ = ((*this).instance_size_ >> kTaggedSizeLog2)
                - (*this).inobject_properties_start_or_constructor_function_index_ as i32;
        } else {
            (*this).unused_property_fields_ = 0;
            (*this).in_object_properties_ = 0;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBaseData {
    pub base: HeapObjectData,
    pub length_: u32,
}

impl FixedArrayBaseData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArrayBase>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::new_T_172::<FixedArrayBase>(object),
            kind,
        );
        (*this).length_ = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut FixedArrayBase::length_AcquireLoadTag(object.internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad),
        );
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayData {
    pub base: FixedArrayBaseData,
}

impl FixedArrayData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArray>,
        kind: ObjectDataKind,
    ) {
        FixedArrayBaseData::ctor(
            this as *mut FixedArrayBaseData,
            broker,
            storage,
            instance_type,
            Handle::<FixedArrayBase>::new_T_172::<FixedArray>(object),
            kind,
        );
    }
}

/// Only used in JSNativeContextSpecialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableData {
    pub base: HeapObjectData,
}

impl ScriptContextTableData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<ScriptContextTable>,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle::<HeapObject>::new_T_172::<ScriptContextTable>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayData {
    pub base: JSObjectData,
}

impl JSArrayData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSArray>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSArray>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObjectData {
    pub base: JSObjectData,
}

impl JSGlobalObjectData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalObject>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSGlobalObject>(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyData {
    pub base: JSObjectData,
}

impl JSGlobalProxyData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalProxy>,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle::<JSObject>::new_T_172::<JSGlobalProxy>(object),
            kind,
        );
    }
}

impl ObjectData {
    pub unsafe fn IsAccessorInfo(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsAccessorInfo((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsAccessorInfo_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsAccessorInfo_InstanceType(instance_type)
    }

    pub unsafe fn IsAllocationSite(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsAllocationSite((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsAllocationSite_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsAllocationSite_InstanceType(instance_type)
    }

    pub unsafe fn IsArrayBoilerplateDescription(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsArrayBoilerplateDescription((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsArrayBoilerplateDescription_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsArrayBoilerplateDescription_InstanceType(instance_type)
    }

    pub unsafe fn IsBigInt(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsBigInt((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsBigInt_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsBigInt_InstanceType(instance_type)
    }

    pub unsafe fn IsBytecodeArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsBytecodeArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsBytecodeArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsBytecodeArray_InstanceType(instance_type)
    }

    pub unsafe fn IsCell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsCell((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsCell_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsCell_InstanceType(instance_type)
    }

    pub unsafe fn IsCode(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsCode((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsCode_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsCode_InstanceType(instance_type)
    }

    pub unsafe fn IsContext(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsContext((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsContext_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsContext_InstanceType(instance_type)
    }

    pub unsafe fn IsContextCell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsContextCell((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsContextCell_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsContextCell_InstanceType(instance_type)
    }

    pub unsafe fn IsDataHandler(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsDataHandler((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsDataHandler_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsDataHandler_InstanceType(instance_type)
    }

    pub unsafe fn IsDescriptorArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsDescriptorArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsDescriptorArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsDescriptorArray_InstanceType(instance_type)
    }

    pub unsafe fn IsFeedbackCell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsFeedbackCell((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsFeedbackCell_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsFeedbackCell_InstanceType(instance_type)
    }

    pub unsafe fn IsFeedbackVector(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsFeedbackVector((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsFeedbackVector_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsFeedbackVector_InstanceType(instance_type)
    }

    pub unsafe fn IsFixedArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsFixedArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsFixedArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsFixedArray_InstanceType(instance_type)
    }

    pub unsafe fn IsFixedArrayBase(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsFixedArrayBase((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsFixedArrayBase_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsFixedArrayBase_InstanceType(instance_type)
    }

    pub unsafe fn IsFixedDoubleArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsFixedDoubleArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsFixedDoubleArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsFixedDoubleArray_InstanceType(instance_type)
    }

    pub unsafe fn IsFunctionTemplateInfo(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsFunctionTemplateInfo((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsFunctionTemplateInfo_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsFunctionTemplateInfo_InstanceType(instance_type)
    }

    pub unsafe fn IsHeapNumber(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsHeapNumber((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsHeapNumber_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsHeapNumber_InstanceType(instance_type)
    }

    pub unsafe fn IsHeapObject(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsHeapObject((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !crate::src::objects::instance_type::IsHeapObject(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        crate::src::objects::instance_type::IsHeapObject(instance_type)
    }

    pub unsafe fn IsInternalizedString(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsInternalizedString((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsInternalizedString_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsInternalizedString_InstanceType(instance_type)
    }

    pub unsafe fn IsJSArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSArray_InstanceType(instance_type)
    }

    pub unsafe fn IsJSBoundFunction(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSBoundFunction((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSBoundFunction_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSBoundFunction_InstanceType(instance_type)
    }

    pub unsafe fn IsJSDataView(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSDataView((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSDataView_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSDataView_InstanceType(instance_type)
    }

    pub unsafe fn IsJSFunction(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSFunction((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSFunction_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSFunction_InstanceType(instance_type)
    }

    pub unsafe fn IsJSFunctionWithPrototype(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSFunctionWithPrototype((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSFunctionWithPrototype_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSFunctionWithPrototype_InstanceType(instance_type)
    }

    pub unsafe fn IsJSFunctionWithoutPrototype(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSFunctionWithoutPrototype((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSFunctionWithoutPrototype_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSFunctionWithoutPrototype_InstanceType(instance_type)
    }

    pub unsafe fn IsJSGlobalObject(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSGlobalObject((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSGlobalObject_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSGlobalObject_InstanceType(instance_type)
    }

    pub unsafe fn IsJSGlobalProxy(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSGlobalProxy((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSGlobalProxy_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSGlobalProxy_InstanceType(instance_type)
    }

    pub unsafe fn IsJSObject(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSObject((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSObject_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSObject_InstanceType(instance_type)
    }

    pub unsafe fn IsJSPrimitiveWrapper(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSPrimitiveWrapper((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSPrimitiveWrapper_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSPrimitiveWrapper_InstanceType(instance_type)
    }

    pub unsafe fn IsJSProxy(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSProxy((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSProxy_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSProxy_InstanceType(instance_type)
    }

    pub unsafe fn IsJSReceiver(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSReceiver((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSReceiver_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSReceiver_InstanceType(instance_type)
    }

    pub unsafe fn IsJSTypedArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsJSTypedArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsJSTypedArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsJSTypedArray_InstanceType(instance_type)
    }

    pub unsafe fn IsMap(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsMap((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsMap_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsMap_InstanceType(instance_type)
    }

    pub unsafe fn IsName(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsName((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsName_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsName_InstanceType(instance_type)
    }

    pub unsafe fn IsNativeContext(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsNativeContext((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsNativeContext_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsNativeContext_InstanceType(instance_type)
    }

    pub unsafe fn IsObjectBoilerplateDescription(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsObjectBoilerplateDescription((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsObjectBoilerplateDescription_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsObjectBoilerplateDescription_InstanceType(instance_type)
    }

    pub unsafe fn IsPropertyCell(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsPropertyCell((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsPropertyCell_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsPropertyCell_InstanceType(instance_type)
    }

    pub unsafe fn IsRegExpBoilerplateDescription(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsRegExpBoilerplateDescription((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsRegExpBoilerplateDescription_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsRegExpBoilerplateDescription_InstanceType(instance_type)
    }

    pub unsafe fn IsScopeInfo(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsScopeInfo((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsScopeInfo_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsScopeInfo_InstanceType(instance_type)
    }

    pub unsafe fn IsScriptContextTable(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsScriptContextTable((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsScriptContextTable_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsScriptContextTable_InstanceType(instance_type)
    }

    pub unsafe fn IsSharedFunctionInfo(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsSharedFunctionInfo((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsSharedFunctionInfo_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsSharedFunctionInfo_InstanceType(instance_type)
    }

    pub unsafe fn IsSourceTextModule(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsSourceTextModule((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsSourceTextModule_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsSourceTextModule_InstanceType(instance_type)
    }

    pub unsafe fn IsString(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsString((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsString_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsString_InstanceType(instance_type)
    }

    pub unsafe fn IsSymbol(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsSymbol((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsSymbol_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsSymbol_InstanceType(instance_type)
    }

    pub unsafe fn IsTemplateObjectDescription(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsTemplateObjectDescription((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsTemplateObjectDescription_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsTemplateObjectDescription_InstanceType(instance_type)
    }

    pub unsafe fn IsTuple2(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsTuple2((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsTuple2_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsTuple2_InstanceType(instance_type)
    }

    pub unsafe fn IsUninitializedHeapNumber(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsUninitializedHeapNumber((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsUninitializedHeapNumber_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsUninitializedHeapNumber_InstanceType(instance_type)
    }

    pub unsafe fn IsWeakHomomorphicFixedArray(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsWeakHomomorphicFixedArray((*this).object().internal_op_deref_const_2e33d());
        }
        if (*this).is_smi() {
            return false;
        }
        let ho_data = this as *const HeapObjectData;
        let data_instance_type = HeapObjectData::data_instance_type(ho_data);
        if !IsWeakHomomorphicFixedArray_InstanceType(data_instance_type) {
            return false;
        }
        let instance_type = HeapObjectData::GetMapInstanceType(ho_data);
        IsWeakHomomorphicFixedArray_InstanceType(instance_type)
    }

    pub unsafe fn AsBigInt(this: *mut Self) -> *mut BigIntData {
        rt::check!(Self::IsBigInt(this), V8_Fatal, c"IsBigInt()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut BigIntData
    }

    pub unsafe fn AsFixedArray(this: *mut Self) -> *mut FixedArrayData {
        rt::check!(Self::IsFixedArray(this), V8_Fatal, c"IsFixedArray()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut FixedArrayData
    }

    pub unsafe fn AsFixedArrayBase(this: *mut Self) -> *mut FixedArrayBaseData {
        rt::check!(Self::IsFixedArrayBase(this), V8_Fatal, c"IsFixedArrayBase()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut FixedArrayBaseData
    }

    pub unsafe fn AsHeapObject(this: *mut Self) -> *mut HeapObjectData {
        rt::check!(Self::IsHeapObject(this), V8_Fatal, c"IsHeapObject()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut HeapObjectData
    }

    pub unsafe fn AsJSArray(this: *mut Self) -> *mut JSArrayData {
        rt::check!(Self::IsJSArray(this), V8_Fatal, c"IsJSArray()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSArrayData
    }

    pub unsafe fn AsJSBoundFunction(this: *mut Self) -> *mut JSBoundFunctionData {
        rt::check!(Self::IsJSBoundFunction(this), V8_Fatal, c"IsJSBoundFunction()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSBoundFunctionData
    }

    pub unsafe fn AsJSDataView(this: *mut Self) -> *mut JSDataViewData {
        rt::check!(Self::IsJSDataView(this), V8_Fatal, c"IsJSDataView()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSDataViewData
    }

    pub unsafe fn AsJSFunction(this: *mut Self) -> *mut JSFunctionData {
        rt::check!(Self::IsJSFunction(this), V8_Fatal, c"IsJSFunction()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSFunctionData
    }

    pub unsafe fn AsJSFunctionWithPrototype(this: *mut Self) -> *mut JSFunctionWithPrototypeData {
        rt::check!(Self::IsJSFunctionWithPrototype(this), V8_Fatal, c"IsJSFunctionWithPrototype()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSFunctionWithPrototypeData
    }

    pub unsafe fn AsJSFunctionWithoutPrototype(this: *mut Self) -> *mut JSFunctionWithoutPrototypeData {
        rt::check!(Self::IsJSFunctionWithoutPrototype(this), V8_Fatal, c"IsJSFunctionWithoutPrototype()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSFunctionWithoutPrototypeData
    }

    pub unsafe fn AsJSGlobalObject(this: *mut Self) -> *mut JSGlobalObjectData {
        rt::check!(Self::IsJSGlobalObject(this), V8_Fatal, c"IsJSGlobalObject()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSGlobalObjectData
    }

    pub unsafe fn AsJSGlobalProxy(this: *mut Self) -> *mut JSGlobalProxyData {
        rt::check!(Self::IsJSGlobalProxy(this), V8_Fatal, c"IsJSGlobalProxy()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSGlobalProxyData
    }

    pub unsafe fn AsJSObject(this: *mut Self) -> *mut JSObjectData {
        rt::check!(Self::IsJSObject(this), V8_Fatal, c"IsJSObject()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSObjectData
    }

    pub unsafe fn AsJSPrimitiveWrapper(this: *mut Self) -> *mut JSPrimitiveWrapperData {
        rt::check!(Self::IsJSPrimitiveWrapper(this), V8_Fatal, c"IsJSPrimitiveWrapper()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSPrimitiveWrapperData
    }

    pub unsafe fn AsJSProxy(this: *mut Self) -> *mut JSProxyData {
        rt::check!(Self::IsJSProxy(this), V8_Fatal, c"IsJSProxy()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSProxyData
    }

    pub unsafe fn AsJSReceiver(this: *mut Self) -> *mut JSReceiverData {
        rt::check!(Self::IsJSReceiver(this), V8_Fatal, c"IsJSReceiver()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSReceiverData
    }

    pub unsafe fn AsJSTypedArray(this: *mut Self) -> *mut JSTypedArrayData {
        rt::check!(Self::IsJSTypedArray(this), V8_Fatal, c"IsJSTypedArray()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut JSTypedArrayData
    }

    pub unsafe fn AsMap(this: *mut Self) -> *mut MapData {
        rt::check!(Self::IsMap(this), V8_Fatal, c"IsMap()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut MapData
    }

    pub unsafe fn AsPropertyCell(this: *mut Self) -> *mut PropertyCellData {
        rt::check!(Self::IsPropertyCell(this), V8_Fatal, c"IsPropertyCell()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut PropertyCellData
    }

    pub unsafe fn AsScriptContextTable(this: *mut Self) -> *mut ScriptContextTableData {
        rt::check!(Self::IsScriptContextTable(this), V8_Fatal, c"IsScriptContextTable()");
        rt::check!(
            (*this).kind_ == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"kind_ == kBackgroundSerializedHeapObject"
        );
        this as *mut ScriptContextTableData
    }
}

impl ObjectRef {
    pub unsafe fn equals(this: *const Self, other: Self) -> bool { (*this).data_ == other.data_ }
}

impl ContextRef {
    /// {previous} decrements {depth} by 1 for each previous link successfully
    /// followed. If {depth} != 0 on function return, then it only got partway to
    /// the desired depth.
    pub unsafe fn previous(this: *const Self, broker: *mut JSHeapBroker, depth: *mut usize) -> Self {
        if *depth == 0 {
            return *this;
        }
        let mut current = Self::object(this).internal_op_deref_const_a21ff();
        while *depth != 0 && IsContext(Context::unchecked_previous(current.op_arrow())) {
            current = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                Context::unchecked_previous(current.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            *depth = (*depth).wrapping_sub(1);
        }
        // The `previous` field is immutable after initialization and the
        // context itself is read through an atomic load.
        MakeRefAssumeMemoryFence_Context(broker, current)
    }

    /// Only returns a value if the index is valid for this ContextRef.
    pub unsafe fn get(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> OptionalRef<ObjectRef> {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        // Length is immutable after initialization.
        if index
            >= Context::length_RelaxedLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kRelaxedLoad,
            )
        {
            return OptionalRef::<ObjectRef>::new();
        }
        TryMakeRef_Object_Tagged_Object(
            broker,
            Context::get_RelaxedLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                index,
                kRelaxedLoad,
            ),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl JSHeapBroker {
    pub unsafe fn InitializeAndStartSerializing(this: *mut Self, target_native_context: DirectHandle<NativeContext>) {
        let _tracer = rt::scoped(TraceScope::new(this, c"JSHeapBroker::InitializeAndStartSerializing".as_ptr()));
        let _cmp = base_CmpEQImpl_T_T_424_870b5((*this).mode_, Self::kDisabled);
        rt::check!(_cmp, V8_Fatal, c"mode_ == kDisabled");
        (*this).mode_ = Self::kSerializing;
        // Throw away the dummy data that we created while disabled.
        unordered_map_FeedbackSource_0edb::clear(&raw mut (*this).feedback_.base);
        TemplateHashMapImpl_usize_3d41::base_Clear_d8aad((*this).refs_ as *mut TemplateHashMapImpl_usize_3d41);
        (*this).refs_ = Zone::New_RefsMap(
            Self::zone(this),
            Self::kInitialRefsBucketCount,
            rt::zeroed!(AddressMatcher),
            Self::zone(this),
        );
        Self::SetTargetNativeContextRef(this, target_native_context);
    }
}

#[inline]
pub unsafe fn ObjectDataKindFor(kind: RefSerializationKind) -> ObjectDataKind {
    match kind {
        ref_serialization_kind::kBackgroundSerialized => return kBackgroundSerializedHeapObject,
        ref_serialization_kind::kNeverSerialized => return kNeverSerializedHeapObject,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSHeapBroker {
    /// Gets data only if we have it. However, thin wrappers will be created for
    /// smis, read-only objects and never-serialized objects.
    pub unsafe fn TryGetOrCreateData(this: *mut Self, object: Handle<Object>, flags: Flags<u32>) -> *mut ObjectData {
        let mut entry = RefsMap::Lookup((*this).refs_, &object.base.address());
        if !entry.is_null() {
            return (*entry).value;
        }
        if Self::mode(this) == Self::kDisabled {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            return Zone::New_ObjectData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                object,
                if IsSmi_Tagged_Object(object.internal_op_deref_const_2e33d()) {
                    kSmi
                } else {
                    kUnserializedHeapObject
                },
            );
        }
        rt::check!(
            Self::mode(this) == Self::kSerializing || Self::mode(this) == Self::kSerialized,
            V8_Fatal,
            c"mode() == JSHeapBroker::kSerializing || mode() == JSHeapBroker::kSerialized"
        );
        if IsSmi_Tagged_Object(object.internal_op_deref_const_2e33d()) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            return Zone::New_ObjectData(Self::zone(this), this, &raw mut (*entry).value, object, kSmi);
        }
        let heap_object =
            internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(object, SourceLocation::CurrentIfDebug());
        let crash_on_error = base_op_and_T_T_26ac5(flags, kCrashOnError).to_u32() != 0;
        if base_op_and_T_T_26ac5(flags, kAssumeMemoryFence).to_u32() == 0
            && Self::ObjectMayBeUninitialized_DirectHandle_Object(
                this,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapObject>(heap_object),
            )
        {
            if Self::tracing_enabled(this) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_Tagged_HeapObject_0(
                                                op_shl_i8_array_ref::<StdoutStream, 29>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            Self::Trace(t_2.p(), this);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Object may be uninitialized \0"),
                                                ),
                                                heap_object.internal_op_deref_const_34859(),
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1235,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            rt::check!(!crash_on_error, V8_Fatal, c"Ref construction failed");
            return std::ptr::null_mut::<ObjectData>();
        }
        if ReadOnlyHeap::SandboxSafeContains(heap_object.internal_op_deref_const_34859()) {
            entry = RefsMap::InsertNew((*this).refs_, &heap_object.base.address());
            return Zone::New_ObjectData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                Handle::<Object>::new_T_172::<HeapObject>(heap_object),
                kUnserializedReadOnlyHeapObject,
            );
        }
        let instance_type =
            Map::instance_type(HeapObject::map(heap_object.internal_op_arrow_const_3ce6b().op_arrow()).op_arrow());
        let object_data: *mut ObjectData = if IsJSArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSArrayData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSArray>(object),
                ObjectDataKindFor(ref_traits_JSArray::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSBoundFunction_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSBoundFunctionData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSBoundFunction>(object),
                ObjectDataKindFor(ref_traits_JSBoundFunction::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSDataView_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSDataViewData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSDataView>(object),
                ObjectDataKindFor(ref_traits_JSDataView::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSFunction_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSFunctionData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSFunction>(object),
                ObjectDataKindFor(ref_traits_JSFunction::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSFunctionWithoutPrototype_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSFunctionWithoutPrototypeData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<JSFunction>::new_T_172::<JSFunctionWithoutPrototype>(UncheckedCast::<
                    Object,
                    JSFunctionWithoutPrototype,
                >(object)),
                ObjectDataKindFor(ref_traits_JSFunctionWithoutPrototype::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSFunctionWithPrototype_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSFunctionWithPrototypeData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<JSFunction>::new_T_172::<JSFunctionWithPrototype>(UncheckedCast::<
                    Object,
                    JSFunctionWithPrototype,
                >(object)),
                ObjectDataKindFor(ref_traits_JSFunctionWithPrototype::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSGlobalObject_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSGlobalObjectData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSGlobalObject>(object),
                ObjectDataKindFor(ref_traits_JSGlobalObject::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSGlobalProxy_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSGlobalProxyData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSGlobalProxy>(object),
                ObjectDataKindFor(ref_traits_JSGlobalProxy::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSTypedArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSTypedArrayData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSTypedArray>(object),
                ObjectDataKindFor(ref_traits_JSTypedArray::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSPrimitiveWrapper_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSPrimitiveWrapperData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSPrimitiveWrapper>(object),
                ObjectDataKindFor(ref_traits_JSPrimitiveWrapper::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsNativeContext_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<NativeContext>(UncheckedCast::<Object, NativeContext>(object)),
                ObjectDataKindFor(ref_traits_NativeContext::ref_serialization_kind),
            )
        } else if IsObjectBoilerplateDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(UncheckedCast::<
                    Object,
                    ObjectBoilerplateDescription,
                >(object)),
                ObjectDataKindFor(ref_traits_ObjectBoilerplateDescription::ref_serialization_kind),
            )
        } else if IsScriptContextTable_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ScriptContextTableData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, ScriptContextTable>(object),
                ObjectDataKindFor(ref_traits_ScriptContextTable::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsInternalizedString_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<InternalizedString>(UncheckedCast::<Object, InternalizedString>(object)),
                ObjectDataKindFor(ref_traits_InternalizedString::ref_serialization_kind),
            )
        } else if IsFixedArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_FixedArrayData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, FixedArray>(object),
                ObjectDataKindFor(ref_traits_FixedArray::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsFixedDoubleArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<FixedDoubleArray>(UncheckedCast::<Object, FixedDoubleArray>(object)),
                ObjectDataKindFor(ref_traits_FixedDoubleArray::ref_serialization_kind),
            )
        } else if IsString_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<String_>(UncheckedCast::<Object, String_>(object)),
                ObjectDataKindFor(ref_traits_String_::ref_serialization_kind),
            )
        } else if IsSymbol_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<Symbol>(UncheckedCast::<Object, Symbol>(object)),
                ObjectDataKindFor(ref_traits_Symbol::ref_serialization_kind),
            )
        } else if IsJSObject_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSObjectData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSObject>(object),
                ObjectDataKindFor(ref_traits_JSObject::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsJSProxy_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSProxyData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSProxy>(object),
                ObjectDataKindFor(ref_traits_JSProxy::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsAccessorInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<AccessorInfo>(UncheckedCast::<Object, AccessorInfo>(object)),
                ObjectDataKindFor(ref_traits_AccessorInfo::ref_serialization_kind),
            )
        } else if IsAllocationSite_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<AllocationSite>(UncheckedCast::<Object, AllocationSite>(object)),
                ObjectDataKindFor(ref_traits_AllocationSite::ref_serialization_kind),
            )
        } else if IsArrayBoilerplateDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<ArrayBoilerplateDescription>(UncheckedCast::<
                    Object,
                    ArrayBoilerplateDescription,
                >(object)),
                ObjectDataKindFor(ref_traits_ArrayBoilerplateDescription::ref_serialization_kind),
            )
        } else if IsBigInt_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_BigIntData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, BigInt>(object),
                ObjectDataKindFor(ref_traits_BigInt::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsBytecodeArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<BytecodeArray>(UncheckedCast::<Object, BytecodeArray>(object)),
                ObjectDataKindFor(ref_traits_BytecodeArray::ref_serialization_kind),
            )
        } else if IsCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<Cell>(UncheckedCast::<Object, Cell>(object)),
                ObjectDataKindFor(ref_traits_Cell::ref_serialization_kind),
            )
        } else if IsCode_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<Code>(UncheckedCast::<Object, Code>(object)),
                ObjectDataKindFor(ref_traits_Code::ref_serialization_kind),
            )
        } else if IsContext_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<Context>(UncheckedCast::<Object, Context>(object)),
                ObjectDataKindFor(ref_traits_Context::ref_serialization_kind),
            )
        } else if IsDataHandler_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<DataHandler>(UncheckedCast::<Object, DataHandler>(object)),
                ObjectDataKindFor(ref_traits_DataHandler::ref_serialization_kind),
            )
        } else if IsDescriptorArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<DescriptorArray>(UncheckedCast::<Object, DescriptorArray>(object)),
                ObjectDataKindFor(ref_traits_DescriptorArray::ref_serialization_kind),
            )
        } else if IsFeedbackCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<FeedbackCell>(UncheckedCast::<Object, FeedbackCell>(object)),
                ObjectDataKindFor(ref_traits_FeedbackCell::ref_serialization_kind),
            )
        } else if IsFeedbackVector_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<FeedbackVector>(UncheckedCast::<Object, FeedbackVector>(object)),
                ObjectDataKindFor(ref_traits_FeedbackVector::ref_serialization_kind),
            )
        } else if IsFixedArrayBase_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_FixedArrayBaseData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, FixedArrayBase>(object),
                ObjectDataKindFor(ref_traits_FixedArrayBase::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<FunctionTemplateInfo>(UncheckedCast::<Object, FunctionTemplateInfo>(
                    object,
                )),
                ObjectDataKindFor(ref_traits_FunctionTemplateInfo::ref_serialization_kind),
            )
        } else if IsHeapNumber_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<HeapNumber>(UncheckedCast::<Object, HeapNumber>(object)),
                ObjectDataKindFor(ref_traits_HeapNumber::ref_serialization_kind),
            )
        } else if IsUninitializedHeapNumber_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<UninitializedHeapNumber>(
                    UncheckedCast::<Object, UninitializedHeapNumber>(object),
                ),
                ObjectDataKindFor(ref_traits_UninitializedHeapNumber::ref_serialization_kind),
            )
        } else if IsContextCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<ContextCell>(UncheckedCast::<Object, ContextCell>(object)),
                ObjectDataKindFor(ref_traits_ContextCell::ref_serialization_kind),
            )
        } else if IsJSReceiver_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_JSReceiverData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, JSReceiver>(object),
                ObjectDataKindFor(ref_traits_JSReceiver::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsMap_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_MapData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, Map>(object),
                ObjectDataKindFor(ref_traits_Map::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsName_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<Name>(UncheckedCast::<Object, Name>(object)),
                ObjectDataKindFor(ref_traits_Name::ref_serialization_kind),
            )
        } else if IsPropertyCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_PropertyCellData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, PropertyCell>(object),
                ObjectDataKindFor(ref_traits_PropertyCell::ref_serialization_kind),
            ) as *mut ObjectData
        } else if IsRegExpBoilerplateDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<RegExpBoilerplateDescription>(UncheckedCast::<
                    Object,
                    RegExpBoilerplateDescription,
                >(object)),
                ObjectDataKindFor(ref_traits_RegExpBoilerplateDescription::ref_serialization_kind),
            )
        } else if IsScopeInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<ScopeInfo>(UncheckedCast::<Object, ScopeInfo>(object)),
                ObjectDataKindFor(ref_traits_ScopeInfo::ref_serialization_kind),
            )
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<SharedFunctionInfo>(UncheckedCast::<Object, SharedFunctionInfo>(object)),
                ObjectDataKindFor(ref_traits_SharedFunctionInfo::ref_serialization_kind),
            )
        } else if IsSourceTextModule_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<SourceTextModule>(UncheckedCast::<Object, SourceTextModule>(object)),
                ObjectDataKindFor(ref_traits_SourceTextModule::ref_serialization_kind),
            )
        } else if IsTemplateObjectDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<TemplateObjectDescription>(UncheckedCast::<
                    Object,
                    TemplateObjectDescription,
                >(object)),
                ObjectDataKindFor(ref_traits_TemplateObjectDescription::ref_serialization_kind),
            )
        } else if IsTuple2_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<Tuple2>(UncheckedCast::<Object, Tuple2>(object)),
                ObjectDataKindFor(ref_traits_Tuple2::ref_serialization_kind),
            )
        } else if IsWeakHomomorphicFixedArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_ObjectData_InstanceType(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                Handle::<Object>::new_T_172::<WeakHomomorphicFixedArray>(UncheckedCast::<
                    Object,
                    WeakHomomorphicFixedArray,
                >(object)),
                ObjectDataKindFor(ref_traits_WeakHomomorphicFixedArray::ref_serialization_kind),
            )
        } else if crate::src::objects::instance_type::IsHeapObject(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            Zone::New_HeapObjectData(
                Self::zone(this),
                this,
                &raw mut (*entry).value,
                instance_type,
                UncheckedCast::<Object, HeapObject>(object),
                ObjectDataKindFor(ref_traits_HeapObject::ref_serialization_kind),
            ) as *mut ObjectData
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        // At this point the entry pointer is not guaranteed to be valid as
        // the refs_ hash hable could be resized by one of the constructors above.
        Self::DrainJSFunctionCacheWorklist(this);
        object_data
    }

    /// JSFunctionData::Cache creates data for the function's prototype, which may
    /// be another JSFunction. Caching straight from the constructor would thus
    /// recurse once per link of a prototype chain whose length is under script
    /// control, and overflow the stack. Construction instead only adds to this
    /// worklist, which TryGetOrCreateData drains iteratively before returning; no
    /// caller can observe an uncached JSFunctionData.
    pub unsafe fn AddToJSFunctionCacheWorklist(this: *mut Self, data: *mut JSFunctionData) {
        (*data).next_in_cache_worklist_ = (*this).js_function_cache_worklist_;
        (*this).js_function_cache_worklist_ = data;
    }

    pub unsafe fn DrainJSFunctionCacheWorklist(this: *mut Self) {
        // Caching creates data for the function's prototype and thus reenters
        // TryGetOrCreateData. Such nested calls just add to the worklist; the
        // outermost call below drains it.
        if (*this).is_draining_js_function_cache_worklist_ {
            return;
        }
        let _is_draining =
            rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).is_draining_js_function_cache_worklist_, true));
        while !(*this).js_function_cache_worklist_.is_null() {
            let data = (*this).js_function_cache_worklist_;
            (*this).js_function_cache_worklist_ = (*data).next_in_cache_worklist_;
            (*data).next_in_cache_worklist_ = std::ptr::null_mut::<JSFunctionData>();
            JSFunctionData::Cache(data, this);
        }
    }
}

impl ObjectRef {
    pub unsafe fn As_AccessorInfo(this: *const Self) -> AccessorInfoRef { Self::AsAccessorInfo(this) }

    pub unsafe fn As_AllocationSite(this: *const Self) -> AllocationSiteRef { Self::AsAllocationSite(this) }

    pub unsafe fn As_ArrayBoilerplateDescription(this: *const Self) -> ArrayBoilerplateDescriptionRef {
        Self::AsArrayBoilerplateDescription(this)
    }

    pub unsafe fn As_BigInt(this: *const Self) -> BigIntRef { Self::AsBigInt(this) }

    pub unsafe fn As_BytecodeArray(this: *const Self) -> BytecodeArrayRef { Self::AsBytecodeArray(this) }

    pub unsafe fn As_Cell(this: *const Self) -> CellRef { Self::AsCell(this) }

    pub unsafe fn As_Code(this: *const Self) -> CodeRef { Self::AsCode(this) }

    pub unsafe fn As_Context(this: *const Self) -> ContextRef { Self::AsContext(this) }

    pub unsafe fn As_ContextCell(this: *const Self) -> ContextCellRef { Self::AsContextCell(this) }

    pub unsafe fn As_DataHandler(this: *const Self) -> DataHandlerRef { Self::AsDataHandler(this) }

    pub unsafe fn As_DescriptorArray(this: *const Self) -> DescriptorArrayRef { Self::AsDescriptorArray(this) }

    pub unsafe fn As_FeedbackCell(this: *const Self) -> FeedbackCellRef { Self::AsFeedbackCell(this) }

    pub unsafe fn As_FeedbackVector(this: *const Self) -> FeedbackVectorRef { Self::AsFeedbackVector(this) }

    pub unsafe fn As_FixedArray(this: *const Self) -> FixedArrayRef { Self::AsFixedArray(this) }

    pub unsafe fn As_FixedArrayBase(this: *const Self) -> FixedArrayBaseRef { Self::AsFixedArrayBase(this) }

    pub unsafe fn As_FixedDoubleArray(this: *const Self) -> FixedDoubleArrayRef { Self::AsFixedDoubleArray(this) }

    pub unsafe fn As_FunctionTemplateInfo(this: *const Self) -> FunctionTemplateInfoRef {
        Self::AsFunctionTemplateInfo(this)
    }

    pub unsafe fn As_HeapNumber(this: *const Self) -> HeapNumberRef { Self::AsHeapNumber(this) }

    pub unsafe fn As_HeapObject(this: *const Self) -> HeapObjectRef { Self::AsHeapObject(this) }

    pub unsafe fn As_InternalizedString(this: *const Self) -> InternalizedStringRef { Self::AsInternalizedString(this) }

    pub unsafe fn As_JSArray(this: *const Self) -> JSArrayRef { Self::AsJSArray(this) }

    pub unsafe fn As_JSBoundFunction(this: *const Self) -> JSBoundFunctionRef { Self::AsJSBoundFunction(this) }

    pub unsafe fn As_JSDataView(this: *const Self) -> JSDataViewRef { Self::AsJSDataView(this) }

    pub unsafe fn As_JSFunction(this: *const Self) -> JSFunctionRef { Self::AsJSFunction(this) }

    pub unsafe fn As_JSFunctionWithPrototype(this: *const Self) -> JSFunctionWithPrototypeRef {
        Self::AsJSFunctionWithPrototype(this)
    }

    pub unsafe fn As_JSFunctionWithoutPrototype(this: *const Self) -> JSFunctionWithoutPrototypeRef {
        Self::AsJSFunctionWithoutPrototype(this)
    }

    pub unsafe fn As_JSGlobalObject(this: *const Self) -> JSGlobalObjectRef { Self::AsJSGlobalObject(this) }

    pub unsafe fn As_JSGlobalProxy(this: *const Self) -> JSGlobalProxyRef { Self::AsJSGlobalProxy(this) }

    pub unsafe fn As_JSObject(this: *const Self) -> JSObjectRef { Self::AsJSObject(this) }

    pub unsafe fn As_JSPrimitiveWrapper(this: *const Self) -> JSPrimitiveWrapperRef { Self::AsJSPrimitiveWrapper(this) }

    pub unsafe fn As_JSProxy(this: *const Self) -> JSProxyRef { Self::AsJSProxy(this) }

    pub unsafe fn As_JSReceiver(this: *const Self) -> JSReceiverRef { Self::AsJSReceiver(this) }

    pub unsafe fn As_JSTypedArray(this: *const Self) -> JSTypedArrayRef { Self::AsJSTypedArray(this) }

    pub unsafe fn As_Map(this: *const Self) -> MapRef { Self::AsMap(this) }

    pub unsafe fn As_Name(this: *const Self) -> NameRef { Self::AsName(this) }

    pub unsafe fn As_NativeContext(this: *const Self) -> NativeContextRef { Self::AsNativeContext(this) }

    pub unsafe fn As_ObjectBoilerplateDescription(this: *const Self) -> ObjectBoilerplateDescriptionRef {
        Self::AsObjectBoilerplateDescription(this)
    }

    pub unsafe fn As_PropertyCell(this: *const Self) -> PropertyCellRef { Self::AsPropertyCell(this) }

    pub unsafe fn As_RegExpBoilerplateDescription(this: *const Self) -> RegExpBoilerplateDescriptionRef {
        Self::AsRegExpBoilerplateDescription(this)
    }

    pub unsafe fn As_ScopeInfo(this: *const Self) -> ScopeInfoRef { Self::AsScopeInfo(this) }

    pub unsafe fn As_ScriptContextTable(this: *const Self) -> ScriptContextTableRef { Self::AsScriptContextTable(this) }

    pub unsafe fn As_SharedFunctionInfo(this: *const Self) -> SharedFunctionInfoRef { Self::AsSharedFunctionInfo(this) }

    pub unsafe fn As_SourceTextModule(this: *const Self) -> SourceTextModuleRef { Self::AsSourceTextModule(this) }

    pub unsafe fn As_String_(this: *const Self) -> StringRef { Self::AsString(this) }

    pub unsafe fn As_Symbol(this: *const Self) -> SymbolRef { Self::AsSymbol(this) }

    pub unsafe fn As_TemplateObjectDescription(this: *const Self) -> TemplateObjectDescriptionRef {
        Self::AsTemplateObjectDescription(this)
    }

    pub unsafe fn As_Tuple2(this: *const Self) -> Tuple2Ref { Self::AsTuple2(this) }

    pub unsafe fn As_UninitializedHeapNumber(this: *const Self) -> UninitializedHeapNumberRef {
        Self::AsUninitializedHeapNumber(this)
    }

    pub unsafe fn As_WeakHomomorphicFixedArray(this: *const Self) -> WeakHomomorphicFixedArrayRef {
        Self::AsWeakHomomorphicFixedArray(this)
    }

    pub unsafe fn AsAccessorInfo(this: *const Self) -> AccessorInfoRef {
        rt::local!(v_1, AccessorInfoRef);
        AccessorInfoRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsAllocationSite(this: *const Self) -> AllocationSiteRef {
        rt::local!(v_1, AllocationSiteRef);
        AllocationSiteRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsArrayBoilerplateDescription(this: *const Self) -> ArrayBoilerplateDescriptionRef {
        rt::local!(v_1, ArrayBoilerplateDescriptionRef);
        ArrayBoilerplateDescriptionRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsBigInt(this: *const Self) -> BigIntRef {
        rt::local!(v_1, BigIntRef);
        BigIntRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsBytecodeArray(this: *const Self) -> BytecodeArrayRef {
        rt::local!(v_1, BytecodeArrayRef);
        BytecodeArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsCell(this: *const Self) -> CellRef {
        rt::local!(v_1, CellRef);
        CellRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsCode(this: *const Self) -> CodeRef {
        rt::local!(v_1, CodeRef);
        CodeRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsContext(this: *const Self) -> ContextRef {
        rt::local!(v_1, ContextRef);
        ContextRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsContextCell(this: *const Self) -> ContextCellRef {
        rt::local!(v_1, ContextCellRef);
        ContextCellRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsDataHandler(this: *const Self) -> DataHandlerRef {
        rt::local!(v_1, DataHandlerRef);
        DataHandlerRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsDescriptorArray(this: *const Self) -> DescriptorArrayRef {
        rt::local!(v_1, DescriptorArrayRef);
        DescriptorArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsFeedbackCell(this: *const Self) -> FeedbackCellRef {
        rt::local!(v_1, FeedbackCellRef);
        FeedbackCellRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsFeedbackVector(this: *const Self) -> FeedbackVectorRef {
        rt::local!(v_1, FeedbackVectorRef);
        FeedbackVectorRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsFixedArray(this: *const Self) -> FixedArrayRef {
        rt::local!(v_1, FixedArrayRef);
        FixedArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsFixedArrayBase(this: *const Self) -> FixedArrayBaseRef {
        rt::local!(v_1, FixedArrayBaseRef);
        FixedArrayBaseRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsFixedDoubleArray(this: *const Self) -> FixedDoubleArrayRef {
        rt::local!(v_1, FixedDoubleArrayRef);
        FixedDoubleArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsFunctionTemplateInfo(this: *const Self) -> FunctionTemplateInfoRef {
        rt::local!(v_1, FunctionTemplateInfoRef);
        FunctionTemplateInfoRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsHeapNumber(this: *const Self) -> HeapNumberRef {
        rt::local!(v_1, HeapNumberRef);
        HeapNumberRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsHeapObject(this: *const Self) -> HeapObjectRef {
        rt::local!(v_1, HeapObjectRef);
        HeapObjectRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsInternalizedString(this: *const Self) -> InternalizedStringRef {
        rt::local!(v_1, InternalizedStringRef);
        InternalizedStringRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSArray(this: *const Self) -> JSArrayRef {
        rt::local!(v_1, JSArrayRef);
        JSArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSBoundFunction(this: *const Self) -> JSBoundFunctionRef {
        rt::local!(v_1, JSBoundFunctionRef);
        JSBoundFunctionRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSDataView(this: *const Self) -> JSDataViewRef {
        rt::local!(v_1, JSDataViewRef);
        JSDataViewRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSFunction(this: *const Self) -> JSFunctionRef {
        rt::local!(v_1, JSFunctionRef);
        JSFunctionRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSFunctionWithPrototype(this: *const Self) -> JSFunctionWithPrototypeRef {
        rt::local!(v_1, JSFunctionWithPrototypeRef);
        JSFunctionWithPrototypeRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSFunctionWithoutPrototype(this: *const Self) -> JSFunctionWithoutPrototypeRef {
        rt::local!(v_1, JSFunctionWithoutPrototypeRef);
        JSFunctionWithoutPrototypeRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSGlobalObject(this: *const Self) -> JSGlobalObjectRef {
        rt::local!(v_1, JSGlobalObjectRef);
        JSGlobalObjectRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSGlobalProxy(this: *const Self) -> JSGlobalProxyRef {
        rt::local!(v_1, JSGlobalProxyRef);
        JSGlobalProxyRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSObject(this: *const Self) -> JSObjectRef {
        rt::local!(v_1, JSObjectRef);
        JSObjectRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSPrimitiveWrapper(this: *const Self) -> JSPrimitiveWrapperRef {
        rt::local!(v_1, JSPrimitiveWrapperRef);
        JSPrimitiveWrapperRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSProxy(this: *const Self) -> JSProxyRef {
        rt::local!(v_1, JSProxyRef);
        JSProxyRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSReceiver(this: *const Self) -> JSReceiverRef {
        rt::local!(v_1, JSReceiverRef);
        JSReceiverRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsJSTypedArray(this: *const Self) -> JSTypedArrayRef {
        rt::local!(v_1, JSTypedArrayRef);
        JSTypedArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsMap(this: *const Self) -> MapRef {
        rt::local!(v_1, MapRef);
        MapRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsName(this: *const Self) -> NameRef {
        rt::local!(v_1, NameRef);
        NameRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsNativeContext(this: *const Self) -> NativeContextRef {
        rt::local!(v_1, NativeContextRef);
        NativeContextRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsObjectBoilerplateDescription(this: *const Self) -> ObjectBoilerplateDescriptionRef {
        rt::local!(v_1, ObjectBoilerplateDescriptionRef);
        ObjectBoilerplateDescriptionRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsPropertyCell(this: *const Self) -> PropertyCellRef {
        rt::local!(v_1, PropertyCellRef);
        PropertyCellRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsRegExpBoilerplateDescription(this: *const Self) -> RegExpBoilerplateDescriptionRef {
        rt::local!(v_1, RegExpBoilerplateDescriptionRef);
        RegExpBoilerplateDescriptionRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsScopeInfo(this: *const Self) -> ScopeInfoRef {
        rt::local!(v_1, ScopeInfoRef);
        ScopeInfoRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsScriptContextTable(this: *const Self) -> ScriptContextTableRef {
        rt::local!(v_1, ScriptContextTableRef);
        ScriptContextTableRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsSharedFunctionInfo(this: *const Self) -> SharedFunctionInfoRef {
        rt::local!(v_1, SharedFunctionInfoRef);
        SharedFunctionInfoRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsSourceTextModule(this: *const Self) -> SourceTextModuleRef {
        rt::local!(v_1, SourceTextModuleRef);
        SourceTextModuleRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsString(this: *const Self) -> StringRef {
        rt::local!(v_1, StringRef);
        StringRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsSymbol(this: *const Self) -> SymbolRef {
        rt::local!(v_1, SymbolRef);
        SymbolRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsTemplateObjectDescription(this: *const Self) -> TemplateObjectDescriptionRef {
        rt::local!(v_1, TemplateObjectDescriptionRef);
        TemplateObjectDescriptionRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsTuple2(this: *const Self) -> Tuple2Ref {
        rt::local!(v_1, Tuple2Ref);
        Tuple2Ref::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsUninitializedHeapNumber(this: *const Self) -> UninitializedHeapNumberRef {
        rt::local!(v_1, UninitializedHeapNumberRef);
        UninitializedHeapNumberRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn AsWeakHomomorphicFixedArray(this: *const Self) -> WeakHomomorphicFixedArrayRef {
        rt::local!(v_1, WeakHomomorphicFixedArrayRef);
        WeakHomomorphicFixedArrayRef::ctor(v_1, Self::data(this), true);
        *v_1
    }

    pub unsafe fn Is_AccessorInfo(this: *const Self) -> bool { Self::IsAccessorInfo(this) }

    pub unsafe fn Is_AllocationSite(this: *const Self) -> bool { Self::IsAllocationSite(this) }

    pub unsafe fn Is_ArrayBoilerplateDescription(this: *const Self) -> bool {
        Self::IsArrayBoilerplateDescription(this)
    }

    pub unsafe fn Is_BigInt(this: *const Self) -> bool { Self::IsBigInt(this) }

    pub unsafe fn Is_BytecodeArray(this: *const Self) -> bool { Self::IsBytecodeArray(this) }

    pub unsafe fn Is_Cell(this: *const Self) -> bool { Self::IsCell(this) }

    pub unsafe fn Is_Code(this: *const Self) -> bool { Self::IsCode(this) }

    pub unsafe fn Is_Context(this: *const Self) -> bool { Self::IsContext(this) }

    pub unsafe fn Is_ContextCell(this: *const Self) -> bool { Self::IsContextCell(this) }

    pub unsafe fn Is_DataHandler(this: *const Self) -> bool { Self::IsDataHandler(this) }

    pub unsafe fn Is_DescriptorArray(this: *const Self) -> bool { Self::IsDescriptorArray(this) }

    pub unsafe fn Is_FeedbackCell(this: *const Self) -> bool { Self::IsFeedbackCell(this) }

    pub unsafe fn Is_FeedbackVector(this: *const Self) -> bool { Self::IsFeedbackVector(this) }

    pub unsafe fn Is_FixedArray(this: *const Self) -> bool { Self::IsFixedArray(this) }

    pub unsafe fn Is_FixedArrayBase(this: *const Self) -> bool { Self::IsFixedArrayBase(this) }

    pub unsafe fn Is_FixedDoubleArray(this: *const Self) -> bool { Self::IsFixedDoubleArray(this) }

    pub unsafe fn Is_FunctionTemplateInfo(this: *const Self) -> bool { Self::IsFunctionTemplateInfo(this) }

    pub unsafe fn Is_HeapNumber(this: *const Self) -> bool { Self::IsHeapNumber(this) }

    pub unsafe fn Is_HeapObject(this: *const Self) -> bool { Self::IsHeapObject(this) }

    pub unsafe fn Is_InternalizedString(this: *const Self) -> bool { Self::IsInternalizedString(this) }

    pub unsafe fn Is_JSArray(this: *const Self) -> bool { Self::IsJSArray(this) }

    pub unsafe fn Is_JSBoundFunction(this: *const Self) -> bool { Self::IsJSBoundFunction(this) }

    pub unsafe fn Is_JSDataView(this: *const Self) -> bool { Self::IsJSDataView(this) }

    pub unsafe fn Is_JSFunction(this: *const Self) -> bool { Self::IsJSFunction(this) }

    pub unsafe fn Is_JSFunctionWithPrototype(this: *const Self) -> bool { Self::IsJSFunctionWithPrototype(this) }

    pub unsafe fn Is_JSFunctionWithoutPrototype(this: *const Self) -> bool { Self::IsJSFunctionWithoutPrototype(this) }

    pub unsafe fn Is_JSGlobalObject(this: *const Self) -> bool { Self::IsJSGlobalObject(this) }

    pub unsafe fn Is_JSGlobalProxy(this: *const Self) -> bool { Self::IsJSGlobalProxy(this) }

    pub unsafe fn Is_JSObject(this: *const Self) -> bool { Self::IsJSObject(this) }

    pub unsafe fn Is_JSPrimitiveWrapper(this: *const Self) -> bool { Self::IsJSPrimitiveWrapper(this) }

    pub unsafe fn Is_JSProxy(this: *const Self) -> bool { Self::IsJSProxy(this) }

    pub unsafe fn Is_JSReceiver(this: *const Self) -> bool { Self::IsJSReceiver(this) }

    pub unsafe fn Is_JSTypedArray(this: *const Self) -> bool { Self::IsJSTypedArray(this) }

    pub unsafe fn Is_Map(this: *const Self) -> bool { Self::IsMap(this) }

    pub unsafe fn Is_Name(this: *const Self) -> bool { Self::IsName(this) }

    pub unsafe fn Is_NativeContext(this: *const Self) -> bool { Self::IsNativeContext(this) }

    pub unsafe fn Is_ObjectBoilerplateDescription(this: *const Self) -> bool {
        Self::IsObjectBoilerplateDescription(this)
    }

    pub unsafe fn Is_PropertyCell(this: *const Self) -> bool { Self::IsPropertyCell(this) }

    pub unsafe fn Is_RegExpBoilerplateDescription(this: *const Self) -> bool {
        Self::IsRegExpBoilerplateDescription(this)
    }

    pub unsafe fn Is_ScopeInfo(this: *const Self) -> bool { Self::IsScopeInfo(this) }

    pub unsafe fn Is_ScriptContextTable(this: *const Self) -> bool { Self::IsScriptContextTable(this) }

    pub unsafe fn Is_SharedFunctionInfo(this: *const Self) -> bool { Self::IsSharedFunctionInfo(this) }

    pub unsafe fn Is_SourceTextModule(this: *const Self) -> bool { Self::IsSourceTextModule(this) }

    pub unsafe fn Is_String_(this: *const Self) -> bool { Self::IsString(this) }

    pub unsafe fn Is_Symbol(this: *const Self) -> bool { Self::IsSymbol(this) }

    pub unsafe fn Is_TemplateObjectDescription(this: *const Self) -> bool { Self::IsTemplateObjectDescription(this) }

    pub unsafe fn Is_Tuple2(this: *const Self) -> bool { Self::IsTuple2(this) }

    pub unsafe fn Is_UninitializedHeapNumber(this: *const Self) -> bool { Self::IsUninitializedHeapNumber(this) }

    pub unsafe fn Is_WeakHomomorphicFixedArray(this: *const Self) -> bool { Self::IsWeakHomomorphicFixedArray(this) }

    pub unsafe fn IsAccessorInfo(this: *const Self) -> bool { ObjectData::IsAccessorInfo(Self::data(this)) }

    pub unsafe fn IsAllocationSite(this: *const Self) -> bool { ObjectData::IsAllocationSite(Self::data(this)) }

    pub unsafe fn IsArrayBoilerplateDescription(this: *const Self) -> bool {
        ObjectData::IsArrayBoilerplateDescription(Self::data(this))
    }

    pub unsafe fn IsBigInt(this: *const Self) -> bool { ObjectData::IsBigInt(Self::data(this)) }

    pub unsafe fn IsBytecodeArray(this: *const Self) -> bool { ObjectData::IsBytecodeArray(Self::data(this)) }

    pub unsafe fn IsCell(this: *const Self) -> bool { ObjectData::IsCell(Self::data(this)) }

    pub unsafe fn IsCode(this: *const Self) -> bool { ObjectData::IsCode(Self::data(this)) }

    pub unsafe fn IsContext(this: *const Self) -> bool { ObjectData::IsContext(Self::data(this)) }

    pub unsafe fn IsContextCell(this: *const Self) -> bool { ObjectData::IsContextCell(Self::data(this)) }

    pub unsafe fn IsDataHandler(this: *const Self) -> bool { ObjectData::IsDataHandler(Self::data(this)) }

    pub unsafe fn IsDescriptorArray(this: *const Self) -> bool { ObjectData::IsDescriptorArray(Self::data(this)) }

    pub unsafe fn IsFeedbackCell(this: *const Self) -> bool { ObjectData::IsFeedbackCell(Self::data(this)) }

    pub unsafe fn IsFeedbackVector(this: *const Self) -> bool { ObjectData::IsFeedbackVector(Self::data(this)) }

    pub unsafe fn IsFixedArray(this: *const Self) -> bool { ObjectData::IsFixedArray(Self::data(this)) }

    pub unsafe fn IsFixedArrayBase(this: *const Self) -> bool { ObjectData::IsFixedArrayBase(Self::data(this)) }

    pub unsafe fn IsFixedDoubleArray(this: *const Self) -> bool { ObjectData::IsFixedDoubleArray(Self::data(this)) }

    pub unsafe fn IsFunctionTemplateInfo(this: *const Self) -> bool {
        ObjectData::IsFunctionTemplateInfo(Self::data(this))
    }

    pub unsafe fn IsHeapNumber(this: *const Self) -> bool { ObjectData::IsHeapNumber(Self::data(this)) }

    pub unsafe fn IsHeapObject(this: *const Self) -> bool { ObjectData::IsHeapObject(Self::data(this)) }

    pub unsafe fn IsInternalizedString(this: *const Self) -> bool { ObjectData::IsInternalizedString(Self::data(this)) }

    pub unsafe fn IsJSArray(this: *const Self) -> bool { ObjectData::IsJSArray(Self::data(this)) }

    pub unsafe fn IsJSBoundFunction(this: *const Self) -> bool { ObjectData::IsJSBoundFunction(Self::data(this)) }

    pub unsafe fn IsJSDataView(this: *const Self) -> bool { ObjectData::IsJSDataView(Self::data(this)) }

    pub unsafe fn IsJSFunction(this: *const Self) -> bool { ObjectData::IsJSFunction(Self::data(this)) }

    pub unsafe fn IsJSFunctionWithPrototype(this: *const Self) -> bool {
        ObjectData::IsJSFunctionWithPrototype(Self::data(this))
    }

    pub unsafe fn IsJSFunctionWithoutPrototype(this: *const Self) -> bool {
        ObjectData::IsJSFunctionWithoutPrototype(Self::data(this))
    }

    pub unsafe fn IsJSGlobalObject(this: *const Self) -> bool { ObjectData::IsJSGlobalObject(Self::data(this)) }

    pub unsafe fn IsJSGlobalProxy(this: *const Self) -> bool { ObjectData::IsJSGlobalProxy(Self::data(this)) }

    pub unsafe fn IsJSObject(this: *const Self) -> bool { ObjectData::IsJSObject(Self::data(this)) }

    pub unsafe fn IsJSPrimitiveWrapper(this: *const Self) -> bool { ObjectData::IsJSPrimitiveWrapper(Self::data(this)) }

    pub unsafe fn IsJSProxy(this: *const Self) -> bool { ObjectData::IsJSProxy(Self::data(this)) }

    pub unsafe fn IsJSReceiver(this: *const Self) -> bool { ObjectData::IsJSReceiver(Self::data(this)) }

    pub unsafe fn IsJSTypedArray(this: *const Self) -> bool { ObjectData::IsJSTypedArray(Self::data(this)) }

    pub unsafe fn IsMap(this: *const Self) -> bool { ObjectData::IsMap(Self::data(this)) }

    pub unsafe fn IsName(this: *const Self) -> bool { ObjectData::IsName(Self::data(this)) }

    pub unsafe fn IsNativeContext(this: *const Self) -> bool { ObjectData::IsNativeContext(Self::data(this)) }

    pub unsafe fn IsObjectBoilerplateDescription(this: *const Self) -> bool {
        ObjectData::IsObjectBoilerplateDescription(Self::data(this))
    }

    pub unsafe fn IsPropertyCell(this: *const Self) -> bool { ObjectData::IsPropertyCell(Self::data(this)) }

    pub unsafe fn IsRegExpBoilerplateDescription(this: *const Self) -> bool {
        ObjectData::IsRegExpBoilerplateDescription(Self::data(this))
    }

    pub unsafe fn IsScopeInfo(this: *const Self) -> bool { ObjectData::IsScopeInfo(Self::data(this)) }

    pub unsafe fn IsScriptContextTable(this: *const Self) -> bool { ObjectData::IsScriptContextTable(Self::data(this)) }

    pub unsafe fn IsSharedFunctionInfo(this: *const Self) -> bool { ObjectData::IsSharedFunctionInfo(Self::data(this)) }

    pub unsafe fn IsSourceTextModule(this: *const Self) -> bool { ObjectData::IsSourceTextModule(Self::data(this)) }

    pub unsafe fn IsString(this: *const Self) -> bool { ObjectData::IsString(Self::data(this)) }

    pub unsafe fn IsSymbol(this: *const Self) -> bool { ObjectData::IsSymbol(Self::data(this)) }

    pub unsafe fn IsTemplateObjectDescription(this: *const Self) -> bool {
        ObjectData::IsTemplateObjectDescription(Self::data(this))
    }

    pub unsafe fn IsTuple2(this: *const Self) -> bool { ObjectData::IsTuple2(Self::data(this)) }

    pub unsafe fn IsUninitializedHeapNumber(this: *const Self) -> bool {
        ObjectData::IsUninitializedHeapNumber(Self::data(this))
    }

    pub unsafe fn IsWeakHomomorphicFixedArray(this: *const Self) -> bool {
        ObjectData::IsWeakHomomorphicFixedArray(Self::data(this))
    }

    pub unsafe fn IsSmi(this: *const Self) -> bool { (*Self::data(this)).is_smi() }

    pub unsafe fn AsSmi(this: *const Self) -> i32 {
        // Handle-dereference is always allowed for Handle<Smi>.
        Cast_Smi_Object_Tagged(Self::object(this).internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug())
            .value()
    }
}

impl MapRef {
    pub unsafe fn IsAbstractCodeMap(this: *const Self) -> bool {
        IsAbstractCode(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAccessCheckInfoMap(this: *const Self) -> bool {
        IsAccessCheckInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAccessorInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsAccessorInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAccessorPairMap(this: *const Self) -> bool {
        IsAccessorPair(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAliasedArgumentsEntryMap(this: *const Self) -> bool {
        IsAliasedArgumentsEntry(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAllocationSiteMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsAllocationSite(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsArrayBoilerplateDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsArrayBoilerplateDescription(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsArrayListMap(this: *const Self) -> bool {
        IsArrayList(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAsyncGeneratorRequestMap(this: *const Self) -> bool {
        IsAsyncGeneratorRequest(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAsyncResumeTaskMap(this: *const Self) -> bool {
        IsAsyncResumeTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAtomRegExpDataMap(this: *const Self) -> bool {
        IsAtomRegExpData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsAwaitContextMap(this: *const Self) -> bool {
        IsAwaitContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBigIntBaseMap(this: *const Self) -> bool {
        IsBigIntBase(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBigIntMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsBigInt(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBigint64TypedArrayConstructorMap(this: *const Self) -> bool {
        IsBigint64TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBiguint64TypedArrayConstructorMap(this: *const Self) -> bool {
        IsBiguint64TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBlockContextMap(this: *const Self) -> bool {
        IsBlockContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBreakPointInfoMap(this: *const Self) -> bool {
        IsBreakPointInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBreakPointMap(this: *const Self) -> bool {
        IsBreakPoint(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsByteArrayMap(this: *const Self) -> bool {
        IsByteArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBytecodeArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsBytecodeArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBytecodeWrapperMap(this: *const Self) -> bool {
        IsBytecodeWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCallSiteInfoMap(this: *const Self) -> bool {
        IsCallSiteInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCallableJSFunctionMap(this: *const Self) -> bool {
        IsCallableJSFunction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCallableTaskMap(this: *const Self) -> bool {
        IsCallableTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCallbackTaskMap(this: *const Self) -> bool {
        IsCallbackTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCatchContextMap(this: *const Self) -> bool {
        IsCatchContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsCell(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsClassBoilerplateMap(this: *const Self) -> bool {
        IsClassBoilerplate(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsClassPositionsMap(this: *const Self) -> bool {
        IsClassPositions(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsClosureFeedbackCellArrayMap(this: *const Self) -> bool {
        IsClosureFeedbackCellArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCodeMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsCode(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCodeWrapperMap(this: *const Self) -> bool {
        IsCodeWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsConsStringMap(this: *const Self) -> bool {
        IsConsString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsContextCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsContextCell(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsContextMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCoverageInfoMap(this: *const Self) -> bool {
        IsCoverageInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCppGCManagedBaseMap(this: *const Self) -> bool {
        IsCppGCManagedBase(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCppHeapExternalObjectMap(this: *const Self) -> bool {
        IsCppHeapExternalObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsCppHeapPointerWrapperObjectMap(this: *const Self) -> bool {
        IsCppHeapPointerWrapperObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDataHandlerMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsDataHandler(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDebugEvaluateContextMap(this: *const Self) -> bool {
        IsDebugEvaluateContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDebugInfoMap(this: *const Self) -> bool {
        IsDebugInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDebugScriptScopeInfoMap(this: *const Self) -> bool {
        IsDebugScriptScopeInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDescriptorArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsDescriptorArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDictionaryTemplateInfoMap(this: *const Self) -> bool {
        IsDictionaryTemplateInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsDoubleStringCacheMap(this: *const Self) -> bool {
        IsDoubleStringCache(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsEmbedderDataArrayMap(this: *const Self) -> bool {
        IsEmbedderDataArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsEnumCacheMap(this: *const Self) -> bool {
        IsEnumCache(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsEphemeronHashTableMap(this: *const Self) -> bool {
        IsEphemeronHashTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsErrorStackDataMap(this: *const Self) -> bool {
        IsErrorStackData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsEvalContextMap(this: *const Self) -> bool {
        IsEvalContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsExposedTrustedObjectMap(this: *const Self) -> bool {
        IsExposedTrustedObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsExternalOneByteStringMap(this: *const Self) -> bool {
        IsExternalOneByteString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsExternalStringMap(this: *const Self) -> bool {
        IsExternalString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsExternalTwoByteStringMap(this: *const Self) -> bool {
        IsExternalTwoByteString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFeedbackCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFeedbackCell(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFeedbackMetadataMap(this: *const Self) -> bool {
        IsFeedbackMetadata(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFeedbackVectorMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFeedbackVector(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFillerMap(this: *const Self) -> bool {
        IsFiller(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFixedArrayBaseMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFixedArrayBase(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFixedArrayExactMap(this: *const Self) -> bool {
        IsFixedArrayExact(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFixedArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFixedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFixedDoubleArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFixedDoubleArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFloat16TypedArrayConstructorMap(this: *const Self) -> bool {
        IsFloat16TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFloat32TypedArrayConstructorMap(this: *const Self) -> bool {
        IsFloat32TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFloat64TypedArrayConstructorMap(this: *const Self) -> bool {
        IsFloat64TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsForInEnumeratorHolderMap(this: *const Self) -> bool {
        IsForInEnumeratorHolder(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsForeignMap(this: *const Self) -> bool {
        IsForeign(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFreeSpaceMap(this: *const Self) -> bool {
        IsFreeSpace(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFreeSpaceOrFillerMap(this: *const Self) -> bool {
        IsFreeSpaceOrFiller(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFunctionContextMap(this: *const Self) -> bool {
        IsFunctionContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFunctionTemplateInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFunctionTemplateInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsFunctionTemplateRareDataMap(this: *const Self) -> bool {
        IsFunctionTemplateRareData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsGcSafeCodeMap(this: *const Self) -> bool {
        IsGcSafeCode(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsGlobalDictionaryMap(this: *const Self) -> bool {
        IsGlobalDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsHashSeedWrapperMap(this: *const Self) -> bool {
        IsHashSeedWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsHashTableMap(this: *const Self) -> bool {
        IsHashTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsHeapNumberMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsHeapNumber(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsHoleMap(this: *const Self) -> bool { IsHole(Self::object(this).internal_op_deref_const_a21ff()) }

    pub unsafe fn IsInstructionStreamMap(this: *const Self) -> bool {
        IsInstructionStream(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsInt16TypedArrayConstructorMap(this: *const Self) -> bool {
        IsInt16TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsInt32TypedArrayConstructorMap(this: *const Self) -> bool {
        IsInt32TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsInt8TypedArrayConstructorMap(this: *const Self) -> bool {
        IsInt8TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsInterceptorInfoMap(this: *const Self) -> bool {
        IsInterceptorInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsInternalizedStringMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsInternalizedString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsInterpreterDataMap(this: *const Self) -> bool {
        IsInterpreterData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsIrRegExpDataMap(this: *const Self) -> bool {
        IsIrRegExpData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSAPIObjectWithEmbedderSlotsMap(this: *const Self) -> bool {
        IsJSAPIObjectWithEmbedderSlots(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSApiObjectMap(this: *const Self) -> bool {
        IsJSApiObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSApiWrapperObjectMap(this: *const Self) -> bool {
        IsJSApiWrapperObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArgumentsObjectMap(this: *const Self) -> bool {
        IsJSArgumentsObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArrayBufferMap(this: *const Self) -> bool {
        IsJSArrayBuffer(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArrayBufferViewMap(this: *const Self) -> bool {
        IsJSArrayBufferView(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArrayConstructorMap(this: *const Self) -> bool {
        IsJSArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArrayIteratorMap(this: *const Self) -> bool {
        IsJSArrayIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArrayIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSArrayIteratorPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSAsyncDisposableStackMap(this: *const Self) -> bool {
        IsJSAsyncDisposableStack(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSAsyncFromSyncIteratorMap(this: *const Self) -> bool {
        IsJSAsyncFromSyncIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSAsyncFunctionObjectMap(this: *const Self) -> bool {
        IsJSAsyncFunctionObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSAsyncGeneratorObjectMap(this: *const Self) -> bool {
        IsJSAsyncGeneratorObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSBoundFunctionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSBoundFunction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSClassConstructorMap(this: *const Self) -> bool {
        IsJSClassConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSCollatorMap(this: *const Self) -> bool {
        IsJSCollator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSCollectionIteratorMap(this: *const Self) -> bool {
        IsJSCollectionIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSCollectionMap(this: *const Self) -> bool {
        IsJSCollection(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSContextExtensionObjectMap(this: *const Self) -> bool {
        IsJSContextExtensionObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSCustomElementsObjectMap(this: *const Self) -> bool {
        IsJSCustomElementsObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDataViewMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSDataView(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDataViewOrRabGsabDataViewMap(this: *const Self) -> bool {
        IsJSDataViewOrRabGsabDataView(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDateMap(this: *const Self) -> bool {
        IsJSDate(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDateTimeFormatMap(this: *const Self) -> bool {
        IsJSDateTimeFormat(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDeferredModuleNamespaceMap(this: *const Self) -> bool {
        IsJSDeferredModuleNamespace(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDetachedTypedArrayMap(this: *const Self) -> bool {
        IsJSDetachedTypedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDisplayNamesMap(this: *const Self) -> bool {
        IsJSDisplayNames(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDisposableStackBaseMap(this: *const Self) -> bool {
        IsJSDisposableStackBase(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSDurationFormatMap(this: *const Self) -> bool {
        IsJSDurationFormat(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSErrorMap(this: *const Self) -> bool {
        IsJSError(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSExternalObjectMap(this: *const Self) -> bool {
        IsJSExternalObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSFinalizationRegistryMap(this: *const Self) -> bool {
        IsJSFinalizationRegistry(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSFunctionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSFunction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunctionMap(this: *const Self) -> bool {
        IsJSFunctionOrBoundFunctionOrWrappedFunction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSFunctionWithPrototypeMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSFunctionWithPrototype(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsJSFunctionWithoutPrototypeMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSFunctionWithoutPrototype(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsJSGeneratorObjectMap(this: *const Self) -> bool {
        IsJSGeneratorObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSGlobalObjectMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSGlobalObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSGlobalProxyMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSGlobalProxy(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSInternalPrototypeBaseMap(this: *const Self) -> bool {
        IsJSInternalPrototypeBase(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorConcatHelperMap(this: *const Self) -> bool {
        IsJSIteratorConcatHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorDropHelperMap(this: *const Self) -> bool {
        IsJSIteratorDropHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorFilterHelperMap(this: *const Self) -> bool {
        IsJSIteratorFilterHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorFlatMapHelperMap(this: *const Self) -> bool {
        IsJSIteratorFlatMapHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorHelperMap(this: *const Self) -> bool {
        IsJSIteratorHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorHelperSimpleMap(this: *const Self) -> bool {
        IsJSIteratorHelperSimple(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorMapHelperMap(this: *const Self) -> bool {
        IsJSIteratorMapHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSIteratorPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorTakeHelperMap(this: *const Self) -> bool {
        IsJSIteratorTakeHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorZipHelperMap(this: *const Self) -> bool {
        IsJSIteratorZipHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSIteratorZipKeyedHelperMap(this: *const Self) -> bool {
        IsJSIteratorZipKeyedHelper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSLastDummyApiObjectMap(this: *const Self) -> bool {
        IsJSLastDummyApiObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSListFormatMap(this: *const Self) -> bool {
        IsJSListFormat(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSLocaleMap(this: *const Self) -> bool {
        IsJSLocale(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSMapIteratorMap(this: *const Self) -> bool {
        IsJSMapIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSMapIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSMapIteratorPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSMapKeyIteratorMap(this: *const Self) -> bool {
        IsJSMapKeyIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSMapKeyValueIteratorMap(this: *const Self) -> bool {
        IsJSMapKeyValueIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSMapMap(this: *const Self) -> bool { IsJSMap(Self::object(this).internal_op_deref_const_a21ff()) }

    pub unsafe fn IsJSMapValueIteratorMap(this: *const Self) -> bool {
        IsJSMapValueIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSMessageObjectMap(this: *const Self) -> bool {
        IsJSMessageObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSModuleNamespaceMap(this: *const Self) -> bool {
        IsJSModuleNamespace(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSNumberFormatMap(this: *const Self) -> bool {
        IsJSNumberFormat(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSObjectExactMap(this: *const Self) -> bool {
        IsJSObjectExact(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSObjectMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSObjectPrototypeMap(this: *const Self) -> bool {
        IsJSObjectPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSObjectWithEmbedderSlotsMap(this: *const Self) -> bool {
        IsJSObjectWithEmbedderSlots(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSPluralRulesMap(this: *const Self) -> bool {
        IsJSPluralRules(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSPrimitiveWrapperMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSPrimitiveWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSPromiseConstructorMap(this: *const Self) -> bool {
        IsJSPromiseConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSPromiseMap(this: *const Self) -> bool {
        IsJSPromise(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSPromisePrototypeMap(this: *const Self) -> bool {
        IsJSPromisePrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSProxyMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSProxy(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRabGsabDataViewMap(this: *const Self) -> bool {
        IsJSRabGsabDataView(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRawJsonMap(this: *const Self) -> bool {
        IsJSRawJson(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSReceiverMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSReceiver(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRegExpConstructorMap(this: *const Self) -> bool {
        IsJSRegExpConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRegExpMap(this: *const Self) -> bool {
        IsJSRegExp(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRegExpPrototypeMap(this: *const Self) -> bool {
        IsJSRegExpPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRegExpStringIteratorMap(this: *const Self) -> bool {
        IsJSRegExpStringIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSRelativeTimeFormatMap(this: *const Self) -> bool {
        IsJSRelativeTimeFormat(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSegmentIteratorMap(this: *const Self) -> bool {
        IsJSSegmentIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSegmenterMap(this: *const Self) -> bool {
        IsJSSegmenter(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSegmentsMap(this: *const Self) -> bool {
        IsJSSegments(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSetIteratorMap(this: *const Self) -> bool {
        IsJSSetIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSetIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSSetIteratorPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSetKeyValueIteratorMap(this: *const Self) -> bool {
        IsJSSetKeyValueIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSetMap(this: *const Self) -> bool { IsJSSet(Self::object(this).internal_op_deref_const_a21ff()) }

    pub unsafe fn IsJSSetPrototypeMap(this: *const Self) -> bool {
        IsJSSetPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSetValueIteratorMap(this: *const Self) -> bool {
        IsJSSetValueIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSShadowRealmMap(this: *const Self) -> bool {
        IsJSShadowRealm(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSpecialApiObjectMap(this: *const Self) -> bool {
        IsJSSpecialApiObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSpecialObjectMap(this: *const Self) -> bool {
        IsJSSpecialObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSStringIteratorMap(this: *const Self) -> bool {
        IsJSStringIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSStringIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSStringIteratorPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSSyncDisposableStackMap(this: *const Self) -> bool {
        IsJSSyncDisposableStack(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalDurationMap(this: *const Self) -> bool {
        IsJSTemporalDuration(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalInstantMap(this: *const Self) -> bool {
        IsJSTemporalInstant(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalPlainDateMap(this: *const Self) -> bool {
        IsJSTemporalPlainDate(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalPlainDateTimeMap(this: *const Self) -> bool {
        IsJSTemporalPlainDateTime(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalPlainMonthDayMap(this: *const Self) -> bool {
        IsJSTemporalPlainMonthDay(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalPlainTimeMap(this: *const Self) -> bool {
        IsJSTemporalPlainTime(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalPlainYearMonthMap(this: *const Self) -> bool {
        IsJSTemporalPlainYearMonth(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTemporalZonedDateTimeMap(this: *const Self) -> bool {
        IsJSTemporalZonedDateTime(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTypedArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSTypedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSTypedArrayPrototypeMap(this: *const Self) -> bool {
        IsJSTypedArrayPrototype(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSV8BreakIteratorMap(this: *const Self) -> bool {
        IsJSV8BreakIterator(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSValidIteratorWrapperMap(this: *const Self) -> bool {
        IsJSValidIteratorWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSWeakCollectionMap(this: *const Self) -> bool {
        IsJSWeakCollection(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSWeakMapMap(this: *const Self) -> bool {
        IsJSWeakMap(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSWeakRefMap(this: *const Self) -> bool {
        IsJSWeakRef(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSWeakSetMap(this: *const Self) -> bool {
        IsJSWeakSet(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsJSWrappedFunctionMap(this: *const Self) -> bool {
        IsJSWrappedFunction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsLoadHandlerMap(this: *const Self) -> bool {
        IsLoadHandler(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsMapMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsMap(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsMaybeReadOnlyJSObjectMap(this: *const Self) -> bool {
        IsMaybeReadOnlyJSObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsMegaDomHandlerMap(this: *const Self) -> bool {
        IsMegaDomHandler(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsMicrotaskMap(this: *const Self) -> bool {
        IsMicrotask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsModuleContextMap(this: *const Self) -> bool {
        IsModuleContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsModuleMap(this: *const Self) -> bool {
        IsModule(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsModuleRequestMap(this: *const Self) -> bool {
        IsModuleRequest(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsNameDictionaryMap(this: *const Self) -> bool {
        IsNameDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsNameMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsName(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsNameToIndexHashTableMap(this: *const Self) -> bool {
        IsNameToIndexHashTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsNativeContextMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsNativeContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsNumberDictionaryMap(this: *const Self) -> bool {
        IsNumberDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsObjectBoilerplateDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsObjectBoilerplateDescription(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsObjectTemplateInfoMap(this: *const Self) -> bool {
        IsObjectTemplateInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsOddballMap(this: *const Self) -> bool {
        IsOddball(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsOnHeapBasicBlockProfilerDataMap(this: *const Self) -> bool {
        IsOnHeapBasicBlockProfilerData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsOrderedHashMapMap(this: *const Self) -> bool {
        IsOrderedHashMap(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsOrderedHashSetMap(this: *const Self) -> bool {
        IsOrderedHashSet(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsOrderedNameDictionaryMap(this: *const Self) -> bool {
        IsOrderedNameDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPreparseDataMap(this: *const Self) -> bool {
        IsPreparseData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPrimitiveHeapObjectMap(this: *const Self) -> bool {
        IsPrimitiveHeapObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPromiseCapabilityMap(this: *const Self) -> bool {
        IsPromiseCapability(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPromiseFulfillReactionJobTaskMap(this: *const Self) -> bool {
        IsPromiseFulfillReactionJobTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPromiseReactionJobTaskMap(this: *const Self) -> bool {
        IsPromiseReactionJobTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPromiseReactionMap(this: *const Self) -> bool {
        IsPromiseReaction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPromiseRejectReactionJobTaskMap(this: *const Self) -> bool {
        IsPromiseRejectReactionJobTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPromiseResolveThenableJobTaskMap(this: *const Self) -> bool {
        IsPromiseResolveThenableJobTask(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPropertyArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsPropertyArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPropertyCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsPropertyCell(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPropertyDescriptorObjectMap(this: *const Self) -> bool {
        IsPropertyDescriptorObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPropertyDictionaryMap(this: *const Self) -> bool {
        IsPropertyDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsProtectedFixedArrayMap(this: *const Self) -> bool {
        IsProtectedFixedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsProtectedWeakFixedArrayMap(this: *const Self) -> bool {
        IsProtectedWeakFixedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPrototypeInfoMap(this: *const Self) -> bool {
        IsPrototypeInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsPrototypeSharedClosureInfoMap(this: *const Self) -> bool {
        IsPrototypeSharedClosureInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsRegExpBoilerplateDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsRegExpBoilerplateDescription(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsRegExpDataMap(this: *const Self) -> bool {
        IsRegExpData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsRegExpDataWrapperMap(this: *const Self) -> bool {
        IsRegExpDataWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsRegExpMatchInfoMap(this: *const Self) -> bool {
        IsRegExpMatchInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsRegisteredSymbolTableMap(this: *const Self) -> bool {
        IsRegisteredSymbolTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsScopeInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsScopeInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsScriptContextMap(this: *const Self) -> bool {
        IsScriptContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsScriptContextTableMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsScriptContextTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsScriptMap(this: *const Self) -> bool {
        IsScript(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsScriptOrModuleMap(this: *const Self) -> bool {
        IsScriptOrModule(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSeqOneByteStringMap(this: *const Self) -> bool {
        IsSeqOneByteString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSeqStringMap(this: *const Self) -> bool {
        IsSeqString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSeqTwoByteStringMap(this: *const Self) -> bool {
        IsSeqTwoByteString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSharedFunctionInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsSharedFunctionInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSharedFunctionInfoWrapperMap(this: *const Self) -> bool {
        IsSharedFunctionInfoWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSimpleNameDictionaryMap(this: *const Self) -> bool {
        IsSimpleNameDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSimpleNumberDictionaryMap(this: *const Self) -> bool {
        IsSimpleNumberDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSlicedStringMap(this: *const Self) -> bool {
        IsSlicedString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSloppyArgumentsElementsMap(this: *const Self) -> bool {
        IsSloppyArgumentsElements(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSmallOrderedHashMapMap(this: *const Self) -> bool {
        IsSmallOrderedHashMap(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSmallOrderedHashSetMap(this: *const Self) -> bool {
        IsSmallOrderedHashSet(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSmallOrderedHashTableMap(this: *const Self) -> bool {
        IsSmallOrderedHashTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSmallOrderedNameDictionaryMap(this: *const Self) -> bool {
        IsSmallOrderedNameDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSortStateMap(this: *const Self) -> bool {
        IsSortState(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSourceTextModuleInfoEntryMap(this: *const Self) -> bool {
        IsSourceTextModuleInfoEntry(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSourceTextModuleMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsSourceTextModule(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsStackFrameInfoMap(this: *const Self) -> bool {
        IsStackFrameInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsStackTraceInfoMap(this: *const Self) -> bool {
        IsStackTraceInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsStoreHandlerMap(this: *const Self) -> bool {
        IsStoreHandler(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsStringMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsStructMap(this: *const Self) -> bool {
        IsStruct(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSwissNameDictionaryMap(this: *const Self) -> bool {
        IsSwissNameDictionary(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSymbolMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsSymbol(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsSyntheticModuleMap(this: *const Self) -> bool {
        IsSyntheticModule(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTemplateInfoMap(this: *const Self) -> bool {
        IsTemplateInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTemplateInfoWithPropertiesMap(this: *const Self) -> bool {
        IsTemplateInfoWithProperties(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTemplateObjectDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsTemplateObjectDescription(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsThinStringMap(this: *const Self) -> bool {
        IsThinString(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTransitionArrayMap(this: *const Self) -> bool {
        IsTransitionArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTrustedByteArrayMap(this: *const Self) -> bool {
        IsTrustedByteArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTrustedFixedArrayBaseMap(this: *const Self) -> bool {
        IsTrustedFixedArrayBase(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTrustedFixedArrayMap(this: *const Self) -> bool {
        IsTrustedFixedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTrustedForeignMap(this: *const Self) -> bool {
        IsTrustedForeign(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTrustedObjectMap(this: *const Self) -> bool {
        IsTrustedObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTrustedWeakFixedArrayMap(this: *const Self) -> bool {
        IsTrustedWeakFixedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTuple2Map(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsTuple2(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurbofanBitsetTypeMap(this: *const Self) -> bool {
        IsTurbofanBitsetType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurbofanHeapConstantTypeMap(this: *const Self) -> bool {
        IsTurbofanHeapConstantType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurbofanOtherNumberConstantTypeMap(this: *const Self) -> bool {
        IsTurbofanOtherNumberConstantType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurbofanRangeTypeMap(this: *const Self) -> bool {
        IsTurbofanRangeType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurbofanTypeMap(this: *const Self) -> bool {
        IsTurbofanType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurbofanUnionTypeMap(this: *const Self) -> bool {
        IsTurbofanUnionType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftFloat64RangeTypeMap(this: *const Self) -> bool {
        IsTurboshaftFloat64RangeType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftFloat64SetTypeMap(this: *const Self) -> bool {
        IsTurboshaftFloat64SetType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftFloat64TypeMap(this: *const Self) -> bool {
        IsTurboshaftFloat64Type(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftTypeMap(this: *const Self) -> bool {
        IsTurboshaftType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftWord32RangeTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord32RangeType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftWord32SetTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord32SetType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftWord32TypeMap(this: *const Self) -> bool {
        IsTurboshaftWord32Type(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftWord64RangeTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord64RangeType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftWord64SetTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord64SetType(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTurboshaftWord64TypeMap(this: *const Self) -> bool {
        IsTurboshaftWord64Type(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsTypedArrayConstructorMap(this: *const Self) -> bool {
        IsTypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUint16TypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint16TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUint32TypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint32TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUint8ClampedTypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint8ClampedTypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUint8TypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint8TypedArrayConstructor(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUncompiledDataMap(this: *const Self) -> bool {
        IsUncompiledData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUncompiledDataWithPreparseDataAndJobMap(this: *const Self) -> bool {
        IsUncompiledDataWithPreparseDataAndJob(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUncompiledDataWithPreparseDataMap(this: *const Self) -> bool {
        IsUncompiledDataWithPreparseData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUncompiledDataWithoutPreparseDataMap(this: *const Self) -> bool {
        IsUncompiledDataWithoutPreparseData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJobMap(this: *const Self) -> bool {
        IsUncompiledDataWithoutPreparseDataWithJob(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsUninitializedHeapNumberMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsUninitializedHeapNumber(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsWasmArrayMap(this: *const Self) -> bool {
        IsWasmArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmCapiFunctionDataMap(this: *const Self) -> bool {
        IsWasmCapiFunctionData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmContinuationObjectMap(this: *const Self) -> bool {
        IsWasmContinuationObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmCustomMapMap(this: *const Self) -> bool {
        IsWasmCustomMap(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmCustomMapWrapperMap(this: *const Self) -> bool {
        IsWasmCustomMapWrapper(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmDispatchTableForImportsMap(this: *const Self) -> bool {
        IsWasmDispatchTableForImports(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmDispatchTableMap(this: *const Self) -> bool {
        IsWasmDispatchTable(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmExceptionPackageMap(this: *const Self) -> bool {
        IsWasmExceptionPackage(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmExceptionTagMap(this: *const Self) -> bool {
        IsWasmExceptionTag(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmExportedFunctionDataMap(this: *const Self) -> bool {
        IsWasmExportedFunctionData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmFastApiCallDataMap(this: *const Self) -> bool {
        IsWasmFastApiCallData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmFuncRefMap(this: *const Self) -> bool {
        IsWasmFuncRef(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmFunctionDataMap(this: *const Self) -> bool {
        IsWasmFunctionData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmGlobalObjectMap(this: *const Self) -> bool {
        IsWasmGlobalObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmImportDataMap(this: *const Self) -> bool {
        IsWasmImportData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmInstanceObjectMap(this: *const Self) -> bool {
        IsWasmInstanceObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmInternalFunctionMap(this: *const Self) -> bool {
        IsWasmInternalFunction(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmMemoryObjectMap(this: *const Self) -> bool {
        IsWasmMemoryObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmModuleObjectMap(this: *const Self) -> bool {
        IsWasmModuleObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmObjectMap(this: *const Self) -> bool {
        IsWasmObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmResumeDataMap(this: *const Self) -> bool {
        IsWasmResumeData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmStackObjectMap(this: *const Self) -> bool {
        IsWasmStackObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmStringViewIterMap(this: *const Self) -> bool {
        IsWasmStringViewIter(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmStructMap(this: *const Self) -> bool {
        IsWasmStruct(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmSuspenderObjectMap(this: *const Self) -> bool {
        IsWasmSuspenderObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmSuspendingObjectMap(this: *const Self) -> bool {
        IsWasmSuspendingObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmTableObjectMap(this: *const Self) -> bool {
        IsWasmTableObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmTagObjectMap(this: *const Self) -> bool {
        IsWasmTagObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmTrustedInstanceDataMap(this: *const Self) -> bool {
        IsWasmTrustedInstanceData(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmTypeInfoMap(this: *const Self) -> bool {
        IsWasmTypeInfo(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWasmValueObjectMap(this: *const Self) -> bool {
        IsWasmValueObject(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWeakArrayListMap(this: *const Self) -> bool {
        IsWeakArrayList(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWeakCellMap(this: *const Self) -> bool {
        IsWeakCell(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWeakFixedArrayMap(this: *const Self) -> bool {
        IsWeakFixedArray(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsWeakHomomorphicFixedArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsWeakHomomorphicFixedArray(
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn IsWithContextMap(this: *const Self) -> bool {
        IsWithContext(Self::object(this).internal_op_deref_const_a21ff())
    }

    pub unsafe fn IsBooleanMap(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        op_eq((*this).base.base, JSHeapBroker::boolean_map(broker).base.base)
    }

    pub unsafe fn IsNullMap(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        op_eq((*this).base.base, JSHeapBroker::null_map(broker).base.base)
    }

    pub unsafe fn IsUndefinedMap(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        op_eq((*this).base.base, JSHeapBroker::undefined_map(broker).base.base)
    }

    pub unsafe fn IsAnyWasmObjectMap(this: *const Self) -> bool {
        Self::IsWasmObjectMap(this) || Self::IsWasmCustomMapMap(this)
    }

    pub unsafe fn IsStringWrapperMap(this: *const Self) -> bool {
        Self::IsJSPrimitiveWrapperMap(this) && IsStringWrapperElementsKind(Self::elements_kind(this))
    }

    pub unsafe fn IsOneByteStringMap(this: *const Self) -> bool {
        IsOneByteString_InstanceType(Self::instance_type(this))
    }

    pub unsafe fn IsTwoByteStringMap(this: *const Self) -> bool {
        IsTwoByteString_InstanceType(Self::instance_type(this))
    }

    pub unsafe fn CanInlineElementAccess(this: *const Self) -> bool {
        if !Self::IsJSObjectMap(this) {
            return false;
        }
        if Self::is_access_check_needed(this) {
            return false;
        }
        if Self::has_indexed_interceptor(this) {
            return false;
        }
        if Self::instance_type(this) == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE {
            return false;
        }
        let kind = Self::elements_kind(this);
        if IsFastElementsKind(kind) {
            return true;
        }
        if IsTypedArrayElementsKind(kind) && (Is64() || (kind != BIGINT64_ELEMENTS && kind != BIGUINT64_ELEMENTS)) {
            return true;
        }
        if IsRabGsabTypedArrayElementsKind(kind)
            && kind != RAB_GSAB_BIGUINT64_ELEMENTS
            && kind != RAB_GSAB_BIGINT64_ELEMENTS
        {
            return true;
        }
        false
    }

    /// Note: Only returns a value if the requested elements kind matches the
    /// current kind, or if the current map is an unmodified JSArray initial map.
    pub unsafe fn AsElementsKind(
        this: *const Self,
        broker: *mut JSHeapBroker,
        kind: ElementsKind,
    ) -> OptionalRef<Self> {
        let current_kind = Self::elements_kind(this);
        if kind == current_kind {
            return OptionalRef::<Self>::new_MapRef(*this);
        }
        let mut maybe_result = Map::TryAsElementsKind(
            JSHeapBroker::isolate(broker),
            DirectHandle::<Map>::internal_new_T_674_f08ef(Self::object(this)),
            kind,
            concurrency_mode::kConcurrent,
        );
        if !maybe_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_MapRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 24>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"MapRef::AsElementsKind \0"),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1405,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return OptionalRef::<Self>::new();
        }
        OptionalRef::<Self>::new_MapRef(MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            *__Cr_optional_15d95::<internal_Tagged_c3d49<Map>>::__Cr_value_f7c19(&raw mut maybe_result),
        ))
    }

    pub unsafe fn PrototypesElementsDoNotHaveAccessorsOrThrow(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        prototype_maps: *mut ZoneVector<Self>,
    ) -> bool {
        let mut prototype_map = HeapObjectRef::map(&Self::prototype(this, broker), broker);
        while Self::oddball_type(&raw const prototype_map, broker) != oddball_type::kNull {
            // For the purposes of depending on prototypes' elements behavior when
            // doing keyed property sets, non-extensible and sealed fast elements are
            // okay because they behave like fast elements for stores into holes on
            // the receiver. In such cases, the value is stored on the receiver's
            // elements and does not trigger any setters and does not throw.
            //
            // Note that frozen elements are _not_ okay because of the "override
            // mistake":
            //
            //   Object.prototype[1] = "x";
            //   Object.freeze(Object.prototype);
            //   ([])[1] = "y"; <-- throws in strict mode, nop in sloppy mode
            if !Self::IsJSObjectMap(&raw const prototype_map)
                || !Self::is_stable(&raw const prototype_map)
                || !IsFastOrNonextensibleOrSealedElementsKind(Self::elements_kind(&raw const prototype_map))
            {
                return false;
            }
            ZoneVector::<Self>::internal_push_back_T_8c5cf(prototype_maps, &raw const prototype_map);
            prototype_map = HeapObjectRef::map(&Self::prototype(&raw const prototype_map, broker), broker);
        }
        true
    }

    pub unsafe fn supports_fast_array_iteration(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        SupportsFastArrayIteration(broker, *this)
    }

    pub unsafe fn supports_fast_array_resize(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        SupportsFastArrayResize(broker, *this)
    }
}

pub unsafe fn RecordConsistentJSFunctionViewDependencyIfNeeded(
    broker: *const JSHeapBroker,
    ref_: JSFunctionRef,
    data: *mut JSFunctionData,
    used_field: JSFunctionData_UsedField,
) {
    if !JSFunctionData::has_any_used_field(data) {
        // Deduplicate dependencies.
        CompilationDependencies::DependOnConsistentJSFunctionView(JSHeapBroker::dependencies(broker), ref_);
    }
    JSFunctionData::set_used_field(data, used_field);
}

impl JSFunctionRef {
    pub unsafe fn feedback_vector(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<FeedbackVectorRef> {
        FeedbackCellRef::feedback_vector(&Self::raw_feedback_cell(this, broker), broker)
    }

    pub unsafe fn InitialMapInstanceSizeWithMinSlack(this: *const Self, broker: *mut JSHeapBroker) -> i32 {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return JSFunction::ComputeInstanceSizeWithMinSlack(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                JSHeapBroker::isolate(broker),
            );
        }
        RecordConsistentJSFunctionViewDependencyIfNeeded(
            broker,
            *this,
            ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::kInitialMapInstanceSizeWithMinSlack,
        );
        JSFunctionData::initial_map_instance_size_with_min_slack(ObjectData::AsJSFunction(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )))
    }
}

impl MapRef {
    pub unsafe fn oddball_type(this: *const Self, broker: *mut JSHeapBroker) -> OddballType {
        if Self::instance_type(this) != instance_types::ODDBALL_TYPE {
            return oddball_type::kNone;
        }
        if ObjectRef::equals(&raw const (*this).base.base, JSHeapBroker::undefined_map(broker).base.base) {
            return oddball_type::kUndefined;
        }
        if ObjectRef::equals(&raw const (*this).base.base, JSHeapBroker::null_map(broker).base.base) {
            return oddball_type::kNull;
        }
        if ObjectRef::equals(&raw const (*this).base.base, JSHeapBroker::boolean_map(broker).base.base) {
            return oddball_type::kBoolean;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl FeedbackVectorRef {
    pub unsafe fn GetClosureFeedbackCell(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> FeedbackCellRef {
        MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell(
            broker,
            FeedbackVector::closure_feedback_cell(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), index),
        )
    }

    pub unsafe fn GetClosureFeedbackCellArrayRef(this: *mut Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        MakeRefAssumeMemoryFence_ClosureFeedbackCellArray(
            broker,
            FeedbackVector::closure_feedback_cell_array(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }
}

impl JSObjectRef {
    pub unsafe fn raw_properties_or_hash(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_d1013::<Union_Smi_b316>(
            broker,
            JSReceiver::raw_properties_or_hash(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    /// Usable only for in-object properties. Only use this if the underlying
    /// value can be an uninitialized-sentinel. Otherwise, use the higher-level
    /// GetOwnFastConstantDataProperty/GetOwnFastConstantDoubleProperty.
    pub unsafe fn RawInobjectPropertyAt(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: FieldIndex,
    ) -> OptionalRef<ObjectRef> {
        rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
        let current_map = HeapObject::map_AcquireLoadTag(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            kAcquireLoad,
        );
        // If the map changed in some prior GC epoch, our {index} could be
        // outside the valid bounds of the cached map.
        if MapRef::object(&HeapObjectRef::map(&raw const (*this).base.base, broker))
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_ne::<1>(current_map.base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_JSObjectRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 24>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Map change detected in \0"),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1521,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return OptionalRef::<ObjectRef>::new();
        }
        let mut maybe_value = JSObject::RawInobjectPropertyAt(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            current_map,
            index,
        );
        if !maybe_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_3, StdoutStream);
                    rt::temp!(t_4, basic_string<i8>);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_JSObjectRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 35>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_3.live(), {
                                                            JSHeapBroker::Trace(t_4.p(), broker);
                                                            t_4.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"Unable to safely read property in \0"),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1529,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return OptionalRef::<ObjectRef>::new();
        }
        let value = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            broker,
            *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut maybe_value),
        );
        TryMakeRef_Object(broker, value, <Flags<u32>>::base_new_fa6b1())
    }
}

impl MapRef {
    pub unsafe fn GetFieldIndexFor(this: *const Self, descriptor_index: InternalIndex) -> FieldIndex {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        let result = FieldIndex::ForDescriptor(Self::object(this).internal_op_deref_const_a21ff(), descriptor_index);
        result
    }

    pub unsafe fn GetInObjectPropertyOffset(this: *const Self, i: i32) -> i32 {
        (Self::GetInObjectPropertiesStartInWords(this) as i32).wrapping_add(i).wrapping_mul(kTaggedSize)
    }

    pub unsafe fn GetPropertyDetails(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> PropertyDetails {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        DescriptorArrayRef::GetPropertyDetails(&Self::instance_descriptors(this, broker), descriptor_index)
    }

    pub unsafe fn GetPropertyKey(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> NameRef {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        DescriptorArrayRef::GetPropertyKey(&Self::instance_descriptors(this, broker), broker, descriptor_index)
    }

    pub unsafe fn IsFixedCowArrayMap(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let fixed_cow_array_map = FactoryBase::<Factory>::internal_fixed_cow_array_map_90923(Isolate::factory(
            JSHeapBroker::isolate(broker),
        )
            as *mut FactoryBase<Factory>);
        ObjectRef::equals(&raw const (*this).base.base, MakeRef_Map(broker, fixed_cow_array_map).base.base)
    }

    pub unsafe fn IsPrimitiveMap(this: *const Self) -> bool {
        Self::instance_type(this) <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
    }

    pub unsafe fn FindFieldOwner(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> Self {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        // TODO(solanes, v8:7790): Consider caching the result of the field owner on
        // the descriptor array. It would be useful for same map as well as any
        // other map sharing that descriptor array.
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Map::FindFieldOwner(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), descriptor_index),
        )
    }
}

impl StringRef {
    /// With concurrent inlining on, we return std::nullopt due to not being able
    /// to use LookupIterator in a thread-safe way.
    pub unsafe fn GetCharAsStringOrUndefined(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: u32,
    ) -> OptionalRef<ObjectRef> {
        let mut maybe_char = <internal_Tagged_c3d49<String_>>::new();
        let result = ConcurrentLookupIterator::TryGetOwnChar(
            &raw mut maybe_char,
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate(broker),
            Self::object(this).internal_op_deref_const_a21ff(),
            index as usize,
        );
        if result == ConcurrentLookupIterator::kGaveUp {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_u32_ref::<StdoutStream>(
                                                op_shl_i8_array_ref::<StdoutStream, 11>(
                                                    op_shl_StdoutStream_StringRef_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 42>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_1.live(), {
                                                                    JSHeapBroker::Trace(t_2.p(), broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"StringRef::GetCharAsStringOrUndefined on \0"),
                                                        ),
                                                        *this,
                                                    ),
                                                    rt::literal(b" at index \0"),
                                                ),
                                                index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1589,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return OptionalRef::<ObjectRef>::new();
        }
        OptionalRef::<ObjectRef>::new_T::<Self>(TryMakeRef_String__Tagged_String_(
            broker,
            maybe_char,
            <Flags<u32>>::base_new_fa6b1(),
        ))
    }

    /// With concurrent inlining on, we currently support reading directly
    /// internalized strings, and thin strings (which are pointers to internalized
    /// strings).
    pub unsafe fn SupportedStringKind(this: *const Self) -> bool {
        ObjectRef::IsInternalizedString(&raw const (*this).base.base.base)
            || IsThinString_Tagged_HeapObject(Self::object(this).internal_op_deref_const_a21ff().base)
    }

    pub unsafe fn IsContentAccessible(this: *const Self) -> bool {
        (*(*this).base.base.base.data_).kind() != kNeverSerializedHeapObject || Self::SupportedStringKind(this)
    }

    pub unsafe fn IsOneByteRepresentation(this: *const Self) -> bool {
        String_::IsOneByteRepresentation(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    /// When concurrently accessing non-read-only non-supported strings, we return
    /// std::nullopt for these methods.
    /// TODO(leszeks): The broker is only needed here for tracing, maybe we could get
    /// it from a thread local instead.
    pub unsafe fn ObjectIfContentAccessible(
        this: *mut Self,
        broker: *mut JSHeapBroker,
    ) -> __Cr_optional_15d95<Handle<String_>> {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_StringRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 54>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"content for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1616,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            __Cr_optional_15d95::<Handle<String_>>::__Cr_new_nullopt_t_7c9c5(nullopt)
        } else {
            __Cr_optional_15d95::<Handle<String_>>::__Cr_new_T_389_124fd(Self::object(this))
        }
    }

    pub unsafe fn length(this: *const Self) -> u32 {
        String_::length_AcquireLoadTag(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad)
    }

    pub unsafe fn GetFirstChar(this: *const Self, broker: *mut JSHeapBroker) -> __Cr_optional_15d95<u16> {
        Self::GetChar(this, broker, 0)
    }

    pub unsafe fn GetChar(this: *const Self, broker: *mut JSHeapBroker, index: u32) -> __Cr_optional_15d95<u16> {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_StringRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 55>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"get char for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1634,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<u16>::__Cr_new_nullopt_t_10467(nullopt);
        }
        if !JSHeapBroker::IsMainThread(broker) {
            __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(String_::Get_LocalIsolate_ptr(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                index,
                JSHeapBroker::local_isolate(broker),
            ))
        } else {
            // TODO(solanes, v8:7790): Remove this case once the inlining phase is
            // done concurrently all the time.
            __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(String_::Get(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                index,
            ))
        }
    }

    pub unsafe fn ToNumber(this: *mut Self, broker: *mut JSHeapBroker) -> __Cr_optional_15d95<f64> {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_StringRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 53>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"number for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1651,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        TryStringToDouble(
            JSHeapBroker::local_isolate(broker),
            DirectHandle::<String_>::internal_new_T_674_f08ef(Self::object(this)),
            23,
        )
    }

    pub unsafe fn ToInt(this: *mut Self, broker: *mut JSHeapBroker, radix: i32) -> __Cr_optional_15d95<f64> {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_StringRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 52>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), broker);
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(
                                                        b"toInt for kNeverSerialized unsupported string kind \0",
                                                    ),
                                                ),
                                                *this,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1661,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        TryStringToInt(
            JSHeapBroker::local_isolate(broker),
            DirectHandle::<String_>::internal_new_T_674_f08ef(Self::object(this)),
            radix,
        )
    }

    /// Returns ThinString::actual() if the current (uncached) map is a ThinString
    /// map, a self reference for all other strings.
    pub unsafe fn UnpackIfThin(this: *mut Self, broker: *mut JSHeapBroker) -> Self {
        let obj = Self::object(this);
        if IsThinString(HeapObject::map_AcquireLoadTag(
            obj.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            kAcquireLoad,
        )) {
            // String::MakeThin sets the map with ReleaseStore after storing actual().
            return MakeRefAssumeMemoryFence_InternalizedString_Tagged_InternalizedString(
                broker,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d4b93::<String_, ThinString>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ),
            )
            .base;
        }
        *this
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn constants_elements_length(this: *const Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            ArrayBoilerplateDescription::constant_elements(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
        ))
    }
}

impl FixedArrayRef {
    pub unsafe fn TryGet(this: *const Self, broker: *mut JSHeapBroker, i: u32) -> OptionalRef<ObjectRef> {
        let value = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            broker,
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_AcquireLoadTag_const_c5658(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
                kAcquireLoad,
            ),
        );
        if i >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length_AcquireLoadTag(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            kAcquireLoad,
        )) {
            // Right-trimming happened.
            let _cmp = CmpLTImpl_u32_u32(i, FixedArrayBaseRef::length(this as *const FixedArrayBaseRef));
            rt::check!(_cmp, V8_Fatal, c"i < length()");
            return OptionalRef::<ObjectRef>::new();
        }
        TryMakeRef_Object(broker, value, <Flags<u32>>::base_new_fa6b1())
    }
}

impl FixedDoubleArrayRef {
    /// Due to 64-bit unaligned reads, only usable for
    /// immutable-after-initialization FixedDoubleArrays protected by
    /// acquire-release semantics (such as boilerplate elements).
    pub unsafe fn GetFromImmutableFixedDoubleArray(this: *const Self, i: i32) -> Float64 {
        const { assert!(ref_traits_FixedDoubleArray::ref_serialization_kind == ref_serialization_kind::kNeverSerialized) };
        rt::check!((*(*this).base.base.base.data_).should_access_heap(), V8_Fatal, c"data_->should_access_heap()");
        Float64::FromBits(FixedDoubleArray::get_representation(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            i as u32,
        ))
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn length(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        FixedArrayBase::length(Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn SourcePositionTable(this: *const Self, broker: *mut JSHeapBroker) -> Handle<TrustedByteArray> {
        JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<TrustedByteArray>(
            broker,
            BytecodeArray::SourcePositionTable(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    /// Exception handler table.
    pub unsafe fn handler_table_address(this: *const Self) -> usize {
        PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            BytecodeArray::handler_table(Self::object(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        ) as usize
    }

    pub unsafe fn handler_table_size(this: *const Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            BytecodeArray::handler_table(Self::object(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const TrustedFixedArrayBase,
        ))
    }
}

impl AllocationSiteRef {
    pub unsafe fn nested_site(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_6f233::<internal_Union_e13b5<Smi, AllocationSite>>(
            broker,
            AllocationSite::nested_site(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    pub unsafe fn IsSpeculationDisabled(this: *const Self) -> bool {
        AllocationSite::IsSpeculationDisabled(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn PointsToLiteral(this: *const Self) -> bool {
        AllocationSite::PointsToLiteral(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn GetElementsKind(this: *const Self) -> ElementsKind {
        AllocationSite::GetElementsKind(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }
}

impl BigIntRef {
    pub unsafe fn AsUint64(this: *const Self) -> usize {
        if (*(*this).base.base.data_).should_access_heap() {
            return BigInt::AsUint64(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<bool>(),
            );
        }
        BigIntData::AsUint64(ObjectData::AsBigInt(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn AsInt64(this: *const Self, lossless: *mut bool) -> isize {
        if (*(*this).base.base.data_).should_access_heap() {
            return BigInt::AsInt64(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), lossless);
        }
        BigIntData::AsInt64(ObjectData::AsBigInt(ObjectRef::data(&raw const (*this).base.base)), lossless)
    }
}

impl BytecodeArrayRef {
    // NOTE: Concurrent reads of the actual bytecodes as well as the constant pool
    // (both immutable) do not go through BytecodeArrayRef but are performed
    // directly through the handle by BytecodeArrayIterator.

    pub unsafe fn length(this: *const Self) -> i32 {
        BytecodeArray::length(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn register_count(this: *const Self) -> i32 {
        BytecodeArray::register_count(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        BytecodeArray::parameter_count(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        BytecodeArray::parameter_count_without_receiver(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn max_arguments(this: *const Self) -> u16 {
        BytecodeArray::max_arguments(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn incoming_new_target_or_generator_register(this: *const Self) -> Register {
        BytecodeArray::incoming_new_target_or_generator_register(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        )
    }
}

impl HeapObjectRef {
    pub unsafe fn map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        if (*(*this).base.data_).should_access_heap() {
            return MakeRef_Map_Tagged_Map(
                broker,
                internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                    HeapObject::map(Self::object(this).internal_op_arrow_const_3ce6b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        {
            rt::local!(v_1, MapRef);
            MapRef::ctor(
                v_1,
                HeapObjectData::map(ObjectData::AsHeapObject(ObjectRef::data(this as *const ObjectRef))),
                true,
            );
            *v_1
        }
    }
}

impl HeapNumberRef {
    pub unsafe fn value(this: *const Self) -> f64 {
        HeapNumber::value(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        HeapNumber::value_as_bits(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }
}

impl ContextCellRef {
    pub unsafe fn state(this: *const Self) -> ContextCell_State {
        ContextCell::state(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn tagged_value(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_d1013::<JSAny>(
            broker,
            ContextCell::tagged_value(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn bound_target_function(this: *const Self, broker: *mut JSHeapBroker) -> JSReceiverRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_JSCallable(
            broker,
            JSBoundFunction::bound_target_function(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    pub unsafe fn bound_this(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        // Immutable after initialization.
        compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_6f233::<Union_Smi_HeapNumber_66d4>(
            broker,
            JSBoundFunction::bound_this(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    pub unsafe fn bound_arguments(this: *const Self, broker: *mut JSHeapBroker) -> FixedArrayRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_FixedArray_Tagged_FixedArray(
            broker,
            JSBoundFunction::bound_arguments(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }
}

impl JSDataViewRef {
    pub unsafe fn byte_length(this: *const Self) -> usize {
        // Immutable after initialization.
        JSArrayBufferView::byte_length(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        )
    }
}

impl MapRef {
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::elements_kind(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        BitField_ElementsKind_2_6_u8::base_decode_u8_b04bb::<
            { BitField_ElementsKind_2_6_u8::base_kMask_02778 },
            { base_kShift_e82a8 },
        >(MapData::bit_field2(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).base.to_u8())
    }

    pub unsafe fn is_dictionary_map(this: *const Self) -> bool {
        Map::is_dictionary_map(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_deprecated(this: *const Self) -> bool {
        Map::is_deprecated(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn NumberOfOwnDescriptors(this: *const Self) -> i32 {
        Map::NumberOfOwnDescriptors(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_migration_target(this: *const Self) -> bool {
        Map::is_migration_target(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_prototype_map(this: *const Self) -> bool {
        Map::is_prototype_map(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_extensible(this: *const Self) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::is_extensible(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        BitField_bool_27_1::base_decode_u32_37bc9::<{ BitField_bool_27_1::base_kMask_d522e }>(
            MapData::bit_field3(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).base.to_u32(),
        )
    }

    pub unsafe fn construction_counter(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::construction_counter(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        BitField_i32_29_3::base_decode_u32_94e85::<{ base_kMask_06b60 }, { base_kShift_445f6 }>(
            MapData::bit_field3(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).base.to_u32(),
        )
    }

    pub unsafe fn is_access_check_needed(this: *const Self) -> bool {
        Map::is_access_check_needed(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_callable(this: *const Self) -> bool {
        Map::is_callable(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn has_indexed_interceptor(this: *const Self) -> bool {
        Map::has_indexed_interceptor(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn has_named_interceptor(this: *const Self) -> bool {
        Map::has_named_interceptor(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_constructor(this: *const Self) -> bool {
        Map::is_constructor(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        Map::is_undetectable(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn instance_size(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::instance_size(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        MapData::instance_size(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn NextFreeFieldStorageLocation(this: *const Self) -> FieldStorageLocation {
        Map::NextFreeFieldStorageLocation(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn UnusedPropertyFields(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::UnusedPropertyFields(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        MapData::UnusedPropertyFields(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn instance_type(this: *const Self) -> InstanceType {
        Map::instance_type(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::is_abandoned_prototype_map(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        MapData::is_abandoned_prototype_map(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn boilerplate_properties_count(this: *const Self) -> i32 {
        ObjectBoilerplateDescription::boilerplate_properties_count(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        )
    }
}

impl PropertyCellRef {
    pub unsafe fn value(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        if (*(*this).base.base.data_).should_access_heap() {
            return MakeRef_Object_Tagged_Object(
                broker,
                Cast_Object_Object_Tagged(
                    PropertyCell::value(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        ObjectRef::new(
            PropertyCellData::value(ObjectData::AsPropertyCell(ObjectRef::data(&raw const (*this).base.base))),
            true,
        )
    }

    pub unsafe fn property_details(this: *const Self) -> PropertyDetails {
        if (*(*this).base.base.data_).should_access_heap() {
            return PropertyCell::property_details(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        PropertyCellData::property_details(ObjectData::AsPropertyCell(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn data(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject(
            broker,
            internal_Cast_T_SourceLocation_520_00f89::<RegExpData>(
                RegExpBoilerplateDescription::data(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(JSHeapBroker::isolate(broker)),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn flags(this: *const Self) -> i32 {
        RegExpBoilerplateDescription::flags(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }
}

impl FunctionTemplateInfoRef {
    /// Function pointer and a data value that should be passed to the callback.
    /// The |callback_data| must be read before the |callback|.
    pub unsafe fn callback(this: *const Self, broker: *mut JSHeapBroker) -> usize {
        FunctionTemplateInfo::callback(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(JSHeapBroker::isolate(broker)),
        )
    }

    pub unsafe fn callback_data(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        let data = MakeRefAssumeMemoryFence_Object_Tagged_Object(
            broker,
            FunctionTemplateInfo::callback_data(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        if ObjectRef::IsTheHole(&raw const data) {
            return OptionalRef::<ObjectRef>::new();
        }
        OptionalRef::<ObjectRef>::new_ObjectRef(data)
    }

    pub unsafe fn is_signature_undefined(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        IsUndefined_Tagged_HeapObject(
            FunctionTemplateInfo::signature(Self::object(this).internal_op_arrow_const_e867b().op_arrow()).base,
        )
    }

    pub unsafe fn accept_any_receiver(this: *const Self) -> bool {
        FunctionTemplateInfo::accept_any_receiver(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn allowed_receiver_instance_type_range_start(this: *const Self) -> i16 {
        FunctionTemplateInfo::allowed_receiver_instance_type_range_start(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        ) as i16
    }

    pub unsafe fn allowed_receiver_instance_type_range_end(this: *const Self) -> i16 {
        FunctionTemplateInfo::allowed_receiver_instance_type_range_end(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        ) as i16
    }

    pub unsafe fn LookupHolderOfExpectedType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        receiver_map: MapRef,
    ) -> HolderLookupResult {
        let not_found = HolderLookupResult::new(
            CallOptimization::kHolderNotFound,
            OptionalRef::<JSObjectRef>::new_nullopt_t(nullopt),
        );
        if !MapRef::IsJSObjectMap(&raw const receiver_map)
            || (MapRef::is_access_check_needed(&raw const receiver_map)
                && !FunctionTemplateInfo::accept_any_receiver(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                ))
        {
            return not_found;
        }
        let signature =
            FunctionTemplateInfo::signature(Self::object(this).internal_op_arrow_const_e867b().op_arrow()).base;
        if IsUndefined_Tagged_HeapObject(signature) {
            return HolderLookupResult::new(
                CallOptimization::kHolderIsReceiver,
                OptionalRef::<JSObjectRef>::new_nullopt_t(nullopt),
            );
        }
        let expected_receiver_type = DirectHandle::<FunctionTemplateInfo>::internal_new_T_674_f08ef(
            JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<FunctionTemplateInfo>(
                broker,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    signature,
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        if FunctionTemplateInfo::IsTemplateFor(
            expected_receiver_type.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            MapRef::object(&raw const receiver_map).internal_op_deref_const_a21ff(),
        ) {
            return HolderLookupResult::new(
                CallOptimization::kHolderIsReceiver,
                OptionalRef::<JSObjectRef>::new_nullopt_t(nullopt),
            );
        }
        if !MapRef::IsJSGlobalProxyMap(&raw const receiver_map) {
            return not_found;
        }
        let prototype = MapRef::prototype(&raw const receiver_map, broker);
        if ObjectRef::IsNull(&raw const prototype.base) {
            return not_found;
        }
        if !FunctionTemplateInfo::IsTemplateFor(
            expected_receiver_type.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            HeapObject::map(HeapObjectRef::object(&raw const prototype).internal_op_arrow_const_3ce6b().op_arrow()),
        ) {
            return not_found;
        }
        rt::check!(ObjectRef::IsJSObject(&raw const prototype.base), V8_Fatal, c"prototype.IsJSObject()");
        HolderLookupResult::new(
            CallOptimization::kHolderFound,
            OptionalRef::<JSObjectRef>::new_JSObjectRef(ObjectRef::AsJSObject(&raw const prototype.base)),
        )
    }
}

impl ScopeInfoRef {
    pub unsafe fn ContextLength(this: *const Self) -> i32 {
        ScopeInfo::ContextLength(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn ContextHeaderLength(this: *const Self) -> i32 {
        ScopeInfo::ContextHeaderLength(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn FunctionContextSlotIndex(this: *const Self) -> i32 {
        ScopeInfo::FunctionContextSlotIndex(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn ContextLocalMaybeAssignedFlag(this: *const Self, var: i32) -> MaybeAssignedFlag {
        ScopeInfo::ContextLocalMaybeAssignedFlag(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), var)
    }

    pub unsafe fn ContextLocalMode(this: *const Self, var: i32) -> VariableMode {
        ScopeInfo::ContextLocalMode(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), var)
    }

    pub unsafe fn HasContextExtensionSlot(this: *const Self) -> bool {
        ScopeInfo::HasContextExtensionSlot(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn SomeContextHasExtension(this: *const Self) -> bool {
        ScopeInfo::SomeContextHasExtension(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn HasOuterScopeInfo(this: *const Self) -> bool {
        ScopeInfo::HasOuterScopeInfo(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn HasContext(this: *const Self) -> bool {
        ScopeInfo::HasContext(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn HasContextCells(this: *const Self) -> bool {
        ScopeInfo::HasContextCells(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn ClassScopeHasPrivateBrand(this: *const Self) -> bool {
        ScopeInfo::ClassScopeHasPrivateBrand(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn SloppyEvalCanExtendVars(this: *const Self) -> bool {
        ScopeInfo::SloppyEvalCanExtendVars(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn HasAllocatedReceiver(this: *const Self) -> bool {
        ScopeInfo::HasAllocatedReceiver(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType {
        ScopeInfo::scope_type(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn function_kind(this: *const Self) -> FunctionKind {
        ScopeInfo::function_kind(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn ReceiverContextSlotIndex(this: *const Self) -> i32 {
        ScopeInfo::ReceiverContextSlotIndex(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn OuterScopeInfo(this: *const Self, broker: *mut JSHeapBroker) -> Self {
        MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
            broker,
            ScopeInfo::OuterScopeInfo(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        SharedFunctionInfo::builtin_id(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn GetBytecodeArray(this: *const Self, broker: *mut JSHeapBroker) -> BytecodeArrayRef {
        rt::check!(Self::HasBytecodeArray(this), V8_Fatal, c"HasBytecodeArray()");
        let bytecode_array: internal_Tagged_c3d49<BytecodeArray> = if !JSHeapBroker::IsMainThread(broker) {
            SharedFunctionInfo::GetBytecodeArray_LocalIsolate(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                JSHeapBroker::local_isolate(broker),
            )
        } else {
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                JSHeapBroker::isolate(broker),
            )
        };
        MakeRefAssumeMemoryFence_BytecodeArray(broker, bytecode_array)
    }

    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        SharedFunctionInfo::function_literal_id(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            kRelaxedLoad,
        ) == kFunctionLiteralIdTopLevel
    }

    pub unsafe fn HasBuiltinId(this: *const Self) -> bool {
        SharedFunctionInfo::HasBuiltinId(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn HasBytecodeArray(this: *const Self) -> bool {
        SharedFunctionInfo::HasBytecodeArray(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn IsUserJavaScript(this: *const Self) -> bool {
        SharedFunctionInfo::IsUserJavaScript(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn StartPosition(this: *const Self) -> i32 {
        SharedFunctionInfo::StartPosition(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn construct_as_builtin(this: *const Self) -> bool {
        SharedFunctionInfo::construct_as_builtin(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn function_map_index(this: *const Self) -> i32 {
        SharedFunctionInfo::function_map_index(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        SharedFunctionInfo::has_duplicate_parameters(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        SharedFunctionInfo::has_simple_parameters(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn is_compiled(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        SharedFunctionInfo::kind(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        SharedFunctionInfo::language_mode(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn native(this: *const Self) -> bool {
        SharedFunctionInfo::native(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        SharedFunctionInfo::requires_instance_members_initializer(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        )
    }

    pub unsafe fn is_eager_inlining_disabled(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if !(*v8_flags.p()).allow_natives_syntax.to_bool() {
            return false;
        }
        ManualOptimizationTable::IsMarkedForDisabledEagerInlining(
            JSHeapBroker::local_isolate_or_isolate(broker),
            Self::object(this).internal_op_deref_const_a21ff(),
        )
    }

    pub unsafe fn HasBreakInfo(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if JSHeapBroker::IsMainThread(broker) {
            SharedFunctionInfo::HasBreakInfo(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                JSHeapBroker::isolate(broker),
            )
        } else {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            rt::local!(mutex_guard, MutexGuardIfOffThread_LocalIsolate);
            MutexGuardIfOffThread_LocalIsolate::ctor(
                mutex_guard,
                LocalIsolate::shared_function_info_access(local_isolate),
                local_isolate,
            );
            let _mutex_guard = rt::guard(mutex_guard);
            SharedFunctionInfo::HasBreakInfo(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate),
            )
        }
    }

    pub unsafe fn GetInlineability(
        this: *const Self,
        code_kind: CodeKind,
        broker: *mut JSHeapBroker,
    ) -> SharedFunctionInfo_Inlineability {
        if JSHeapBroker::IsMainThread(broker) {
            SharedFunctionInfo::GetInlineability_Isolate(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                code_kind,
                JSHeapBroker::isolate(broker),
            )
        } else {
            SharedFunctionInfo::GetInlineability_LocalIsolate(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                code_kind,
                JSHeapBroker::local_isolate(broker),
            )
        }
    }
}

impl FeedbackCellRef {
    pub unsafe fn value(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        compiler_MakeRefAssumeMemoryFence_JSHeapBroker_ptr_T_672_0684f::<Union_Undefined_b0bf>(
            broker,
            FeedbackCell::value_AcquireLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        )
    }
}

impl MapRef {
    pub unsafe fn GetStrongValue(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> OptionalRef<ObjectRef> {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        DescriptorArrayRef::GetStrongValue(&Self::instance_descriptors(this, broker), broker, descriptor_index)
    }

    /// Concerning the underlying instance_descriptors:
    pub unsafe fn instance_descriptors(this: *const Self, broker: *mut JSHeapBroker) -> DescriptorArrayRef {
        MakeRefAssumeMemoryFence_DescriptorArray_Tagged_DescriptorArray(
            broker,
            Map::instance_descriptors_AcquireLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        )
    }

    pub unsafe fn prototype(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject(
            broker,
            internal_Cast_T_SourceLocation_520_97cd9::<internal_Union_e13b5<JSReceiver, Null>>(
                Map::prototype(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn FindRootMap(this: *const Self, broker: *mut JSHeapBroker) -> Self {
        // TODO(solanes, v8:7790): Consider caching the result of the root map.
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Map::FindRootMap(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    pub unsafe fn GetConstructor(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        // Keep in sync with Map::GetConstructor.
        let mut current = (*this).base;
        loop {
            // Follow any back pointers.
            let maybe_ctor = TryMakeRef_Object_Tagged_Object(
                broker,
                Map::constructor_or_back_pointer_RelaxedLoadTag(
                    Self::object(&ObjectRef::AsMap(&raw const current.base)).internal_op_arrow_const_e867b().op_arrow(),
                    kRelaxedLoad,
                ),
                <Flags<u32>>::base_new_fa6b1(),
            );
            if !maybe_ctor.has_value() {
                return OptionalRef::<ObjectRef>::new();
            }
            current = ObjectRef::AsHeapObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut maybe_ctor.compiler_op_arrow_const_e4f7d(),
            ));
            if !ObjectRef::IsMap(&raw const current.base) {
                break;
            }
        }
        if ObjectRef::IsTuple2(&raw const current.base) {
            // Get constructor from the {constructor, non-instance_prototype} tuple.
            return Tuple2Ref::value1(&ObjectRef::AsTuple2(&raw const current.base), broker);
        }
        OptionalRef::<ObjectRef>::new_HeapObjectRef(current)
    }

    pub unsafe fn native_context(this: *const Self, broker: *mut JSHeapBroker) -> NativeContextRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_NativeContext(
            broker,
            Map::native_context(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }

    pub unsafe fn BelongsToSameNativeContextAs(
        this: *const Self,
        broker: *mut JSHeapBroker,
        context: ContextRef,
    ) -> bool {
        let this_meta_map = HeapObjectRef::map(this as *const HeapObjectRef, broker);
        let context_meta_map = HeapObjectRef::map(&HeapObjectRef::map(&raw const context.base, broker).base, broker);
        ObjectRef::equals(&raw const this_meta_map.base.base, context_meta_map.base.base)
    }

    pub unsafe fn GetBackPointer(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<HeapObjectRef> {
        // Keep in sync with Map::GetBackpointer.
        let maybe_bptr = TryMakeRef_Object_Tagged_Object(
            broker,
            Map::constructor_or_back_pointer_RelaxedLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kRelaxedLoad,
            ),
            <Flags<u32>>::base_new_fa6b1(),
        );
        if !maybe_bptr.has_value() {
            return OptionalRef::<HeapObjectRef>::new();
        }
        if ObjectRef::IsMap(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut maybe_bptr.compiler_op_arrow_const_e4f7d(),
        )) {
            return OptionalRef::<HeapObjectRef>::new_MapRef(ObjectRef::AsMap(OptionalRef_ArrowOperatorHelper::<
                ObjectRef,
            >::op_arrow(
                &mut maybe_bptr.compiler_op_arrow_const_e4f7d(),
            )));
        }
        OptionalRef::<HeapObjectRef>::new_HeapObjectRef(JSHeapBroker::undefined_value(broker))
    }
}

impl JSTypedArrayRef {
    pub unsafe fn is_on_heap(this: *const Self) -> bool {
        // Underlying field written 1. during initialization or 2. with release-store.
        JSTypedArray::is_on_heap_AcquireLoadTag(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        )
    }

    pub unsafe fn length(this: *const Self, broker: *mut JSHeapBroker) -> usize {
        if MapRef::instance_type(&HeapObjectRef::map(&raw const (*this).base.base.base, broker))
            == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE
        {
            return 0;
        }
        rt::div(Self::byte_length(this), ElementsKindToByteSize(Self::elements_kind(this, broker)) as usize)
    }

    pub unsafe fn byte_length(this: *const Self) -> usize {
        if JSArrayBuffer::was_detached_AcquireLoadTag(
            JSArrayBufferView::buffer(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
            )
            .op_arrow(),
            kAcquireLoad,
        ) {
            return 0;
        }
        JSTypedArrayData::byte_length(ObjectData::AsJSTypedArray(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )))
    }

    pub unsafe fn elements_kind(this: *const Self, broker: *mut JSHeapBroker) -> ElementsKind {
        // Immutable after initialization.
        MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker))
    }

    pub unsafe fn buffer(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        rt::check!(!Self::is_on_heap(this), V8_Fatal, c"!is_on_heap()");
        // Immutable after initialization.
        MakeRef_HeapObject_Tagged_HeapObject(
            broker,
            JSArrayBufferView::buffer(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
            )
            .base,
        )
    }

    pub unsafe fn data_ptr(this: *const Self) -> *mut rt::c_void {
        rt::check!(!Self::is_on_heap(this), V8_Fatal, c"!is_on_heap()");
        // Underlying field written 1. during initialization or 2. protected by the
        // is_on_heap release/acquire semantics (external_pointer store happens-before
        // base_pointer store, and this external_pointer load happens-after
        // base_pointer load).
        JSTypedArray::DataPtr(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn IsStringWrapper(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let elements_kind = MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker));
        elements_kind == FAST_STRING_WRAPPER_ELEMENTS || elements_kind == SLOW_STRING_WRAPPER_ELEMENTS
    }
}

impl MapRef {
    pub unsafe fn IsInobjectSlackTrackingInProgress(this: *const Self) -> bool {
        Self::construction_counter(this) != Map::kNoSlackTracking
    }

    pub unsafe fn constructor_function_index(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::GetConstructorFunctionIndex(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        MapData::GetConstructorFunctionIndex(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn is_stable(this: *const Self) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::is_stable(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        !MapData::bit_field3(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).is_unstable()
    }

    pub unsafe fn CanBeDeprecated(this: *const Self) -> bool {
        Map::CanBeDeprecated(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn CanTransition(this: *const Self) -> bool {
        let type_ = Self::instance_type(this);
        IsJSObject_InstanceType(type_) && !IsMaybeReadOnlyJSObject_InstanceType(type_)
    }

    pub unsafe fn GetInObjectPropertiesStartInWords(this: *const Self) -> u8 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::GetInObjectPropertiesStartInWords(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            );
        }
        MapData::GetInObjectPropertiesStartInWords(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn GetInObjectProperties(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::GetInObjectProperties(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        MapData::in_object_properties(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl StringRef {
    pub unsafe fn IsExternalString(this: *const Self) -> bool {
        IsExternalString_Tagged_HeapObject(Self::object(this).internal_op_deref_const_a21ff().base)
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn c_functions_with_signatures(
        ret: *mut ZoneVector<CFunctionInfoWithDetails>,
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) {
        GetCFunctionsWithSignatures(
            ret,
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArray, FixedArray>(
                FunctionTemplateInfo::GetCFunctionOverloads(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            JSHeapBroker::isolate(broker),
            JSHeapBroker::zone(broker),
        );
    }
}

impl StringRef {
    pub unsafe fn IsSeqString(this: *const Self) -> bool {
        IsSeqString_Tagged_HeapObject(Self::object(this).internal_op_deref_const_a21ff().base)
    }
}

impl ContextRef {
    pub unsafe fn scope_info(this: *const Self, broker: *mut JSHeapBroker) -> ScopeInfoRef {
        // The scope_info is immutable after initialization.
        MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
            broker,
            Context::scope_info(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }
}

impl NativeContextRef {
    pub unsafe fn GetFunctionMapFromIndex(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> MapRef {
        let _cmp = CmpLTImpl_i32_i32(
            index,
            Context::length(Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context),
        );
        rt::check!(_cmp, V8_Fatal, c"index < object()->length()");
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                Context::GetNoCell_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                    index,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn GetInitialJSArrayMap(this: *const Self, broker: *mut JSHeapBroker, kind: ElementsKind) -> MapRef {
        match kind {
            PACKED_SMI_ELEMENTS => Self::js_array_packed_smi_elements_map(this, broker),
            HOLEY_SMI_ELEMENTS => Self::js_array_holey_smi_elements_map(this, broker),
            PACKED_DOUBLE_ELEMENTS => Self::js_array_packed_double_elements_map(this, broker),
            HOLEY_DOUBLE_ELEMENTS => Self::js_array_holey_double_elements_map(this, broker),
            PACKED_ELEMENTS => Self::js_array_packed_elements_map(this, broker),
            HOLEY_ELEMENTS => Self::js_array_holey_elements_map(this, broker),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn array_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::array_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn async_function_object_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::async_function_object_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn bigint_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::bigint_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn block_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::block_context_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn boolean_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::boolean_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn bound_function_with_constructor_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::bound_function_with_constructor_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn bound_function_without_constructor_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::bound_function_without_constructor_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn catch_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::catch_context_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn eval_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::eval_context_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn fast_aliased_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::fast_aliased_arguments_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn function_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::function_context_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn function_prototype_apply(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::function_prototype_apply_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn global_object(this: *const Self, broker: *mut JSHeapBroker) -> JSGlobalObjectRef {
        MakeRefAssumeMemoryFence_JSGlobalObject(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSGlobalObject, JSGlobalObject>(
                NativeContext::global_object_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn global_proxy_object(this: *const Self, broker: *mut JSHeapBroker) -> JSGlobalProxyRef {
        MakeRefAssumeMemoryFence_JSGlobalProxy(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSGlobalProxy, JSGlobalProxy>(
                Context::global_proxy_object_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_array_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::initial_array_iterator_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_array_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        MakeRefAssumeMemoryFence_JSObject(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(
                Context::initial_array_prototype_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_object_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        MakeRefAssumeMemoryFence_JSObject(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(
                Context::initial_object_prototype_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_string_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::initial_string_iterator_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn iterator_result_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::iterator_result_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_holey_double_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::js_array_holey_double_elements_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_holey_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::js_array_holey_elements_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_holey_smi_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::js_array_holey_smi_elements_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_packed_double_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::js_array_packed_double_elements_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_packed_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::js_array_packed_elements_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_packed_smi_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::js_array_packed_smi_elements_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn map_key_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::map_key_iterator_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn map_key_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::map_key_value_iterator_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn map_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::map_value_iterator_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn meta_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::meta_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn number_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::number_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn object_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::object_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn promise_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::promise_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn promise_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        MakeRefAssumeMemoryFence_JSObject(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(
                Context::promise_prototype(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn promise_then(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::promise_then_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn regexp_exec_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::regexp_exec_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn regexp_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::regexp_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn script_context_table(this: *const Self, broker: *mut JSHeapBroker) -> ScriptContextTableRef {
        MakeRefAssumeMemoryFence_ScriptContextTable(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<ScriptContextTable, ScriptContextTable>(
                Context::script_context_table_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn set_key_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::set_key_value_iterator_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn set_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::set_value_iterator_map(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn sloppy_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::sloppy_arguments_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn slow_object_with_null_prototype_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::slow_object_with_null_prototype_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn strict_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::strict_arguments_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn string_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::string_function_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn symbol_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::symbol_function(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn with_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                Context::with_context_map_AcquireLoadTag(
                    Self::object(this).internal_op_arrow_const_e867b().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn GetConstructorFunction(
        this: *const Self,
        broker: *mut JSHeapBroker,
        map: MapRef,
    ) -> OptionalRef<JSFunctionRef> {
        rt::check!(MapRef::IsPrimitiveMap(&raw const map), V8_Fatal, c"map.IsPrimitiveMap()");
        match MapRef::constructor_function_index(&raw const map) {
            Map::kNoConstructorFunctionIndex => OptionalRef::<JSFunctionRef>::new_nullopt_t(nullopt),
            52 /* BIGINT_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::new_JSFunctionRef(Self::bigint_function(this, broker)),
            53 /* BOOLEAN_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::new_JSFunctionRef(Self::boolean_function(this, broker)),
            165 /* NUMBER_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::new_JSFunctionRef(Self::number_function(this, broker)),
            224 /* STRING_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::new_JSFunctionRef(Self::string_function(this, broker)),
            226 /* SYMBOL_FUNCTION_INDEX */ => OptionalRef::<JSFunctionRef>::new_JSFunctionRef(Self::symbol_function(this, broker)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl ObjectRef {
    pub unsafe fn IsNull(this: *const Self) -> bool { IsNull(Self::object(this).internal_op_deref_const_2e33d()) }

    pub unsafe fn IsUndefined(this: *const Self) -> bool {
        IsUndefined(Self::object(this).internal_op_deref_const_2e33d())
    }

    pub unsafe fn IsAnyHole(this: *const Self) -> bool { IsAnyHole(Self::object(this).internal_op_deref_const_2e33d()) }

    pub unsafe fn IsTheHole(this: *const Self) -> bool { IsTheHole(Self::object(this).internal_op_deref_const_2e33d()) }

    pub unsafe fn IsTdzHole(this: *const Self) -> bool { IsTdzHole(Self::object(this).internal_op_deref_const_2e33d()) }

    pub unsafe fn IsPropertyCellHole(this: *const Self) -> bool {
        IsPropertyCellHole(Self::object(this).internal_op_deref_const_2e33d())
    }

    pub unsafe fn IsHashTableHole(this: *const Self) -> bool {
        IsHashTableHole(Self::object(this).internal_op_deref_const_2e33d())
    }

    pub unsafe fn HoleType(this: *const Self) -> HoleType {
        if !IsAnyHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kNone;
        }
        if IsTheHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kTheHole;
        }
        if IsPropertyCellHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kPropertyCellHole;
        }
        if IsHashTableHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kHashTableHole;
        }
        if IsPromiseHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kPromiseHole;
        }
        if IsTdzHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kTdzHole;
        }
        if IsExceptionHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kExceptionHole;
        }
        if IsTerminationException(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kTerminationException;
        }
        if IsUninitializedHole(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kUninitializedHole;
        }
        if IsArgumentsMarker(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kArgumentsMarker;
        }
        if IsOptimizedOut(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kOptimizedOut;
        }
        if IsStaleRegister(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kStaleRegister;
        }
        if IsSelfReferenceMarker(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kSelfReferenceMarker;
        }
        if IsBasicBlockCountersMarker(Self::object(this).internal_op_deref_const_2e33d()) {
            return hole_type::kBasicBlockCountersMarker;
        }
        hole_type::kNone
    }

    pub unsafe fn IsNullOrUndefined(this: *const Self) -> bool { Self::IsNull(this) || Self::IsUndefined(this) }

    pub unsafe fn IsUndefinedContextCell(this: *const Self) -> bool {
        IsUndefinedContextCell(Self::object(this).internal_op_deref_const_2e33d())
    }

    pub unsafe fn TryGetBooleanValue(this: *const Self, broker: *mut JSHeapBroker) -> __Cr_optional_15d95<bool> {
        if (*(*this).data_).should_access_heap() {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(Object::BooleanValue::<Isolate>(
                Self::object(this).internal_op_deref_const_2e33d(),
                JSHeapBroker::isolate(broker),
            ));
        }
        if Self::IsSmi(this) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(Self::AsSmi(this) != 0);
        }
        HeapObjectData::TryGetBooleanValue(ObjectData::AsHeapObject(Self::data(this)), broker)
    }

    pub unsafe fn OddballToNumber(this: *const Self, broker: *mut JSHeapBroker) -> Maybe<f64> {
        let type_ = MapRef::oddball_type(&HeapObjectRef::map(&Self::AsHeapObject(this), broker), broker);
        match type_ {
            oddball_type::kBoolean => {
                let true_ref = JSHeapBroker::true_value(broker).base;
                if Self::equals(this, true_ref) {
                    v8_Just_T_148_b0ff5::<f64>(1.0)
                } else {
                    v8_Just_T_148_b0ff5::<f64>(0.0)
                }
            }
            oddball_type::kUndefined => v8_Just_T_148_b0ff5::<f64>(f64::NAN),
            oddball_type::kNull => v8_Just_T_148_b0ff5::<f64>(0.0),
            _ => Nothing_f64(),
        }
    }

    pub unsafe fn should_access_heap(this: *const Self) -> bool { (*Self::data(this)).should_access_heap() }

    pub unsafe fn is_read_only(this: *const Self) -> bool {
        (*Self::data(this)).kind() == kUnserializedReadOnlyHeapObject
    }
}

impl JSProxyRef {
    /// TODO(leszeks): Could/should these use the BIMODAL_ACCESSORS macro?
    pub unsafe fn GetTarget(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_1b8eb::<internal_Union_e13b5<JSReceiver, Null>>(
            broker,
            JSProxy::target(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    pub unsafe fn GetHandler(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_1b8eb::<internal_Union_e13b5<JSReceiver, Null>>(
            broker,
            JSProxy::handler(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    pub unsafe fn is_revocable(this: *const Self) -> bool {
        JSProxy::is_revocable(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }
}

impl JSObjectRef {
    /// Return the element at key {index} if {index} is known to be an own data
    /// property of the object that is non-writable and non-configurable. If
    /// {dependencies} is non-null, a dependency will be taken to protect
    /// against inconsistency due to weak memory concurrency.
    pub unsafe fn GetOwnConstantElement(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements_ref: FixedArrayBaseRef,
        index: u32,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalRef<ObjectRef> {
        let mut maybe_element = Self::GetOwnConstantElementFromHeap(
            this,
            broker,
            FixedArrayBaseRef::object(&raw const elements_ref).internal_op_deref_const_a21ff(),
            MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base, broker)),
            index,
        );
        if !maybe_element.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return OptionalRef::<ObjectRef>::new();
        }
        let result = TryMakeRef_Object_Tagged_Object(
            broker,
            *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut maybe_element),
            <Flags<u32>>::base_new_fa6b1(),
        );
        if result.has_value() {
            CompilationDependencies::DependOnOwnConstantElement(
                dependencies,
                *this,
                index,
                result.compiler_op_deref_const_636c6(),
            );
        }
        result
    }

    /// The direct-read implementation of the above, extracted into a helper since
    /// it's also called from compilation-dependency validation. This helper is
    /// guaranteed to not create new Ref instances.
    pub unsafe fn GetOwnConstantElementFromHeap(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements: internal_Tagged_c3d49<FixedArrayBase>,
        elements_kind: ElementsKind,
        index: u32,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::object(this));
        // This block is carefully constructed to avoid Ref creation and access since
        // this method may be called after the broker has retired.
        // The relaxed `length` read is safe to use in this case since:
        // - TryGetOwnConstantElement (below) only detects a constant for JSArray
        //   holders if the array is frozen.
        // - Frozen arrays can't change length.
        // - We've already seen the corresponding map (when this JSObjectRef was
        //   created);
        // - The release-load of that map ensures we read the newest value
        //   of `length` below.
        if IsJSArray_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
            let array_length_obj = JSArray::length_RelaxedLoadTag(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(
                    holder.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                kRelaxedLoad,
            )
            .base;
            if !IsSmi_Tagged_Object(array_length_obj) {
                // Can't safely read into HeapNumber objects without atomic semantics
                // (relaxed would be sufficient due to the guarantees above).
                return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
            }
            let mut array_length: u32 = 0;
            if !Object::ToArrayLength(array_length_obj, &raw mut array_length) {
                return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
            }
            // See also ElementsAccessorBase::GetMaxIndex.
            if index >= array_length {
                return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
            }
        }
        let mut maybe_element = Tagged_Object::new();
        let result = ConcurrentLookupIterator::TryGetOwnConstantElement(
            &raw mut maybe_element,
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate(broker),
            holder.internal_op_deref_const_6bcd5(),
            elements,
            elements_kind,
            index as usize,
        );
        if result == ConcurrentLookupIterator::kGaveUp {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 32>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_u32_ref::<StdoutStream>(
                                                op_shl_i8_array_ref::<StdoutStream, 11>(
                                                    op_shl_StdoutStream_JSObjectRef_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 36>(
                                                            op_shl_i8_array_ref::<StdoutStream, 9>(
                                                                op_shl_StdoutStream_string_0(t_1.live(), {
                                                                    JSHeapBroker::Trace(t_2.p(), broker);
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"JSObject::GetOwnConstantElement on \0"),
                                                        ),
                                                        *this,
                                                    ),
                                                    rt::literal(b" at index \0"),
                                                ),
                                                index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/heap-refs.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                2363,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        } else if result == ConcurrentLookupIterator::kNotPresent {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(maybe_element)
    }

    /// Return the value of the property identified by the field {index}
    /// if {index} is known to be an own data property of the object and the field
    /// is constant.
    /// If a property was successfully read, then the function will take a
    /// dependency to check the value of the property at code finalization time.
    ///
    /// This is *not* allowed to be a double representation field. Those should use
    /// GetOwnFastDoubleProperty, to avoid unnecessary HeapNumber allocation.
    pub unsafe fn GetOwnFastConstantDataProperty(
        this: *const Self,
        broker: *mut JSHeapBroker,
        field_representation: Representation,
        index: FieldIndex,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalRef<ObjectRef> {
        // Use GetOwnFastConstantDoubleProperty for doubles.
        let mut constant = GetOwnFastConstantDataPropertyFromHeap(broker, *this, field_representation, index);
        if !constant.__Cr_to_bool_const_b2e93() {
            return OptionalRef::<ObjectRef>::new();
        }
        let result = TryMakeRef_Object(
            broker,
            JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
                broker,
                *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut constant),
            ),
            <Flags<u32>>::base_new_fa6b1(),
        );
        if !result.has_value() {
            return OptionalRef::<ObjectRef>::new();
        }
        CompilationDependencies::DependOnOwnConstantDataProperty(
            dependencies,
            *this,
            HeapObjectRef::map(&raw const (*this).base.base, broker),
            index,
            result.compiler_op_deref_const_636c6(),
        );
        result
    }

    /// Return the value of the double property identified by the field {index}
    /// if {index} is known to be an own data property of the object and the field
    /// is constant.
    /// If a property was successfully read, then the function will take a
    /// dependency to check the value of the property at code finalization time.
    pub unsafe fn GetOwnFastConstantDoubleProperty(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: FieldIndex,
        dependencies: *mut CompilationDependencies,
    ) -> __Cr_optional_15d95<Float64> {
        let mut constant = GetOwnFastConstantDataPropertyFromHeap(broker, *this, Representation::Double(), index);
        if !constant.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<Float64>::__Cr_new_0c043();
        }
        let unboxed_value = Float64::FromBits(RacyReadHeapNumberBits(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut constant),
                SourceLocation::CurrentIfDebug(),
            ),
        ));
        CompilationDependencies::DependOnOwnConstantDoubleProperty(
            dependencies,
            *this,
            HeapObjectRef::map(&raw const (*this).base.base, broker),
            index,
            unboxed_value,
        );
        __Cr_optional_15d95::<Float64>::__Cr_new_T_389_124fd(unboxed_value)
    }

    /// Return the value of the dictionary property at {index} in the dictionary
    /// if {index} is known to be an own data property of the object.
    pub unsafe fn GetOwnDictionaryProperty(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: InternalIndex,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalRef<ObjectRef> {
        rt::check!(index.is_found(), V8_Fatal, c"index.is_found()");
        let result = GetOwnDictionaryPropertyFromHeap(
            broker,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::object(this)),
            index,
        );
        if result.has_value() {
            CompilationDependencies::DependOnOwnConstantDictionaryProperty(
                dependencies,
                *this,
                index,
                result.compiler_op_deref_const_636c6(),
            );
        }
        result
    }
}

impl JSArrayRef {
    /// The `length` property of boilerplate JSArray objects. Boilerplates are
    /// immutable after initialization. Must not be used for non-boilerplate
    /// JSArrays.
    pub unsafe fn GetBoilerplateLength(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        // Safe to read concurrently because:
        // - boilerplates are immutable after initialization.
        // - boilerplates are published into the feedback vector.
        // These facts also mean we can expect a valid value.
        Self::length_unsafe(this, broker).compiler_value_const_89a8a()
    }

    /// The `JSArray::length` property; not safe to use in general, but can be
    /// used in some special cases that guarantee a valid `length` value despite
    /// concurrent reads. The result needs to be optional in case the
    /// return value was created too recently to pass the gc predicate.
    pub unsafe fn length_unsafe(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_d1013::<internal_Union_e13b5<Smi, HeapNumber>>(
            broker,
            JSArray::length_RelaxedLoadTag(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    /// Return the element at key {index} if the array has a copy-on-write elements
    /// storage and {index} is known to be an own data property.
    /// Note the value returned by this function is only valid if we ensure at
    /// runtime that the backing store has not changed.
    pub unsafe fn GetOwnCowElement(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements_ref: FixedArrayBaseRef,
        index: u32,
    ) -> OptionalRef<ObjectRef> {
        // Note: we'd like to check `elements_ref == elements()` here, but due to
        // concurrency this may not hold. The code below must be able to deal with
        // concurrent `elements` modifications.

        // Due to concurrency, the kind read here may not be consistent with
        // `elements_ref`. The caller has to guarantee consistency at runtime by
        // other means (e.g. through a runtime equality check or a compilation
        // dependency).
        let elements_kind = MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker));
        // We only inspect fixed COW arrays, which may only occur for fast
        // smi/objects elements kinds.
        if !IsSmiOrObjectElementsKind(elements_kind) {
            return OptionalRef::<ObjectRef>::new();
        }
        if !MapRef::IsFixedCowArrayMap(&HeapObjectRef::map(&raw const elements_ref.base, broker), broker) {
            return OptionalRef::<ObjectRef>::new();
        }
        // As the name says, the `length` read here is unsafe and may not match
        // `elements`. We rely on the invariant that any `length` change will
        // also result in an `elements` change to make this safe. The `elements`
        // consistency check in the caller thus also guards the value of `length`.
        let length_ref = Self::length_unsafe(this, broker);
        if !length_ref.has_value() {
            return OptionalRef::<ObjectRef>::new();
        }
        // Likewise we only deal with smi lengths.
        if !ObjectRef::IsSmi(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut length_ref.compiler_op_arrow_const_e4f7d(),
        )) {
            return OptionalRef::<ObjectRef>::new();
        }
        let mut result = ConcurrentLookupIterator::TryGetOwnCowElement(
            JSHeapBroker::isolate(broker),
            FixedArrayRef::object(&ObjectRef::AsFixedArray(&raw const elements_ref.base.base))
                .internal_op_deref_const_a21ff(),
            elements_kind,
            ObjectRef::AsSmi(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                &mut length_ref.compiler_op_arrow_const_e4f7d(),
            )),
            index as usize,
        );
        if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return OptionalRef::<ObjectRef>::new();
        }
        TryMakeRef_Object_Tagged_Object(
            broker,
            *__Cr_optional_15d95::<Tagged_Object>::__Cr_value_f7c19(&raw mut result),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl SourceTextModuleRef {
    pub unsafe fn GetCell(this: *const Self, broker: *mut JSHeapBroker, cell_index: i32) -> OptionalRef<CellRef> {
        TryMakeRef_Cell_Tagged_Cell(
            broker,
            SourceTextModule::GetCell(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), cell_index),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    pub unsafe fn import_meta(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        compiler_TryMakeRef_JSHeapBroker_ptr_T_GetOrCreateDataFlags_633_1b8eb::<internal_Union_e13b5<TheHole, JSObject>>(
            broker,
            SourceTextModule::import_meta(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl Tuple2Ref {
    pub unsafe fn value1(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        TryMakeRef_Object_Tagged_Object(
            broker,
            Tuple2::value1_RelaxedLoadTag(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    pub unsafe fn value2(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<ObjectRef> {
        TryMakeRef_Object_Tagged_Object(
            broker,
            Tuple2::value2_RelaxedLoadTag(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl HeapObjectRef {
    /// Only for use in special situations where we need to read the object's
    /// current map (instead of returning the cached map). Use with care.
    pub unsafe fn map_direct_read(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<MapRef> {
        TryMakeRef_Map_Tagged_Map(
            broker,
            HeapObject::map_AcquireLoadTag(Self::object(this).internal_op_arrow_const_3ce6b().op_arrow(), kAcquireLoad),
            <Flags<u32>>::base_new_T_a7beb(kAssumeMemoryFence),
        )
    }
}

pub unsafe fn GetOddballType(isolate: *mut Isolate, map: internal_Tagged_c3d49<Map>) -> OddballType {
    if Map::instance_type(map.op_arrow()) != instance_types::ODDBALL_TYPE {
        return oddball_type::kNone;
    }
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    if map.base.base.op_eq::<1>(roots.undefined_map().base.base.base) {
        return oddball_type::kUndefined;
    }
    if map.base.base.op_eq::<1>(roots.null_map().base.base.base) {
        return oddball_type::kNull;
    }
    if map.base.base.op_eq::<1>(roots.boolean_map().base.base.base) {
        return oddball_type::kBoolean;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl HeapObjectRef {
    /// See the comment on the HeapObjectType class.
    pub unsafe fn GetHeapObjectType(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectType {
        if (*(*this).base.data_).should_access_heap() {
            let map = HeapObject::map(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, HeapObject>(
                    Self::object(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_3ce6b()
                .op_arrow(),
            );
            let mut flags = <Flags<u8>>::base_new_T_8f479(0);
            if Map::is_undetectable(map.op_arrow()) {
                <Flags<u8>>::base_op_or_assign_T_c7051(&raw mut flags, HeapObjectType::kUndetectable);
            }
            if Map::is_callable(map.op_arrow()) {
                <Flags<u8>>::base_op_or_assign_T_c7051(&raw mut flags, HeapObjectType::kCallable);
            }
            return HeapObjectType::new(
                Map::instance_type(map.op_arrow()),
                Map::elements_kind(map.op_arrow()),
                flags,
                GetOddballType(JSHeapBroker::isolate(broker), map),
                ObjectRef::HoleType(this as *const ObjectRef),
            );
        }
        let mut flags = <Flags<u8>>::base_new_T_8f479(0);
        if MapRef::is_undetectable(&Self::map(this, broker)) {
            <Flags<u8>>::base_op_or_assign_T_c7051(&raw mut flags, HeapObjectType::kUndetectable);
        }
        if MapRef::is_callable(&Self::map(this, broker)) {
            <Flags<u8>>::base_op_or_assign_T_c7051(&raw mut flags, HeapObjectType::kCallable);
        }
        HeapObjectType::new(
            MapRef::instance_type(&Self::map(this, broker)),
            MapRef::elements_kind(&Self::map(this, broker)),
            flags,
            MapRef::oddball_type(&Self::map(this, broker), broker),
            ObjectRef::HoleType(this as *const ObjectRef),
        )
    }
}

impl AllocationSiteRef {
    pub unsafe fn boilerplate(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<JSObjectRef> {
        if !Self::PointsToLiteral(this) {
            return OptionalRef::<JSObjectRef>::new();
        }
        TryMakeRef_JSObject_Tagged_JSObject(
            broker,
            AllocationSite::boilerplate_AcquireLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl JSObjectRef {
    /// When concurrent inlining is enabled, reads the elements through a direct
    /// relaxed read. This is to ease the transition to unserialized (or
    /// background-serialized) elements.
    pub unsafe fn elements(
        this: *const Self,
        broker: *mut JSHeapBroker,
        tag: RelaxedLoadTag,
    ) -> OptionalRef<FixedArrayBaseRef> {
        TryMakeRef_FixedArrayBase(
            broker,
            JSObject::elements_RelaxedLoadTag(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), tag),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn length(this: *const Self) -> u32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            ));
        }
        FixedArrayBaseData::length(ObjectData::AsFixedArrayBase(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl DescriptorArrayRef {
    pub unsafe fn GetPropertyDetails(this: *const Self, descriptor_index: InternalIndex) -> PropertyDetails {
        DescriptorArray::GetDetails(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), descriptor_index)
    }

    pub unsafe fn GetPropertyKey(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> NameRef {
        // A property key that has been written to a descriptor array must be being
        // read because it was observed in a map, which means this write must have
        // been published.
        let result = MakeRefAssumeMemoryFence_Name_Tagged_Name(
            broker,
            DescriptorArray::GetKey(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), descriptor_index),
        );
        rt::check!(NameRef::IsUniqueName(&raw const result), V8_Fatal, c"result.IsUniqueName()");
        result
    }

    pub unsafe fn GetStrongValue(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> OptionalRef<ObjectRef> {
        let mut heap_object = Tagged_HeapObject::new();
        if !DescriptorArray::GetValue(Self::object(this).internal_op_arrow_const_e867b().op_arrow(), descriptor_index)
            .base
            .GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
        {
            return OptionalRef::<ObjectRef>::new();
        }
        // Since the descriptors in the descriptor array can be changed in-place
        // via DescriptorArray::Replace, we might get a value that we haven't seen
        // before.
        OptionalRef::<ObjectRef>::new_T::<HeapObjectRef>(TryMakeRef_HeapObject_Tagged_HeapObject(
            broker,
            heap_object,
            <Flags<u32>>::base_new_fa6b1(),
        ))
    }
}

impl FeedbackCellRef {
    /// Convenience wrappers around {value()}:
    pub unsafe fn feedback_vector(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<FeedbackVectorRef> {
        let contents = Self::value(this, broker);
        if !ObjectRef::IsFeedbackVector(&raw const contents) {
            return OptionalRef::<FeedbackVectorRef>::new();
        }
        OptionalRef::<FeedbackVectorRef>::new_FeedbackVectorRef(ObjectRef::AsFeedbackVector(&raw const contents))
    }

    pub unsafe fn shared_function_info(
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) -> OptionalRef<SharedFunctionInfoRef> {
        let vector = Self::feedback_vector(this, broker);
        if !vector.has_value() {
            return OptionalRef::<SharedFunctionInfoRef>::new();
        }
        OptionalRef::<SharedFunctionInfoRef>::new_SharedFunctionInfoRef(FeedbackVectorRef::shared_function_info(
            OptionalRef_ArrowOperatorHelper::<FeedbackVectorRef>::op_arrow(&mut vector.compiler_op_arrow_const_7e66d()),
            broker,
        ))
    }

    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        FeedbackCell::dispatch_handle(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }
}

impl FeedbackVectorRef {
    pub unsafe fn shared_function_info(this: *const Self, broker: *mut JSHeapBroker) -> SharedFunctionInfoRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo(
            broker,
            FeedbackVector::shared_function_info(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
        )
    }
}

impl NameRef {
    /// Returns ThinString::actual() if the current (uncached) map is a ThinString
    /// map, a self reference for all other cases.
    pub unsafe fn UnpackIfThin(this: *mut Self, broker: *mut JSHeapBroker) -> Self {
        if ObjectRef::IsString(&raw const (*this).base.base) {
            return StringRef::UnpackIfThin(&mut ObjectRef::AsString(&raw const (*this).base.base), broker).base;
        }
        *this
    }

    pub unsafe fn IsUniqueName(this: *const Self) -> bool {
        // Must match Name::IsUniqueName.
        ObjectRef::IsInternalizedString(&raw const (*this).base.base)
            || ObjectRef::IsSymbol(&raw const (*this).base.base)
    }
}

impl ObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<Object> { (*(*this).data_).object() }
}

impl AccessorInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<AccessorInfo> {
        Handle::<AccessorInfo>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl AllocationSiteRef {
    pub unsafe fn object(this: *const Self) -> Handle<AllocationSite> {
        Handle::<AllocationSite>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<ArrayBoilerplateDescription> {
        Handle::<ArrayBoilerplateDescription>::new_usize_ptr(
            (*(*this).base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl BigIntRef {
    pub unsafe fn object(this: *const Self) -> Handle<BigInt> {
        Handle::<BigInt>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<BytecodeArray> {
        Handle::<BytecodeArray>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl CellRef {
    pub unsafe fn object(this: *const Self) -> Handle<Cell> {
        Handle::<Cell>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl CodeRef {
    pub unsafe fn object(this: *const Self) -> Handle<Code> {
        Handle::<Code>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ContextCellRef {
    pub unsafe fn object(this: *const Self) -> Handle<ContextCell> {
        Handle::<ContextCell>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ContextRef {
    pub unsafe fn object(this: *const Self) -> Handle<Context> {
        Handle::<Context>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl DataHandlerRef {
    pub unsafe fn object(this: *const Self) -> Handle<DataHandler> {
        Handle::<DataHandler>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl DescriptorArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<DescriptorArray> {
        Handle::<DescriptorArray>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FeedbackCellRef {
    pub unsafe fn object(this: *const Self) -> Handle<FeedbackCell> {
        Handle::<FeedbackCell>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FeedbackVectorRef {
    pub unsafe fn object(this: *const Self) -> Handle<FeedbackVector> {
        Handle::<FeedbackVector>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn object(this: *const Self) -> Handle<FixedArrayBase> {
        Handle::<FixedArrayBase>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FixedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl FixedDoubleArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<FixedDoubleArray> {
        Handle::<FixedDoubleArray>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<FunctionTemplateInfo> {
        Handle::<FunctionTemplateInfo>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl HeapNumberRef {
    pub unsafe fn object(this: *const Self) -> Handle<HeapNumber> {
        Handle::<HeapNumber>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl HeapObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_usize_ptr((*(*this).base.data_).object().base.address() as *mut usize)
    }
}

impl InternalizedStringRef {
    pub unsafe fn object(this: *const Self) -> Handle<InternalizedString> {
        Handle::<InternalizedString>::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSArray> {
        Handle::<JSArray>::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSBoundFunction> {
        Handle::<JSBoundFunction>::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSDataViewRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSDataView> {
        Handle::<JSDataView>::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSFunctionRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSFunctionWithPrototypeRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSFunctionWithPrototype> {
        Handle::<JSFunctionWithPrototype>::new_usize_ptr(
            (*(*this).base.base.base.base.base.data_).object().base.address() as *mut usize,
        )
    }
}

impl JSFunctionWithoutPrototypeRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSFunctionWithoutPrototype> {
        Handle::<JSFunctionWithoutPrototype>::new_usize_ptr(
            (*(*this).base.base.base.base.base.data_).object().base.address() as *mut usize,
        )
    }
}

impl JSGlobalObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSGlobalObject> {
        Handle::<JSGlobalObject>::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSGlobalProxyRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSGlobalProxy> {
        Handle::<JSGlobalProxy>::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSObject> {
        Handle::<JSObject>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSPrimitiveWrapper> {
        Handle::<JSPrimitiveWrapper>::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSProxyRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSProxy> {
        Handle::<JSProxy>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSReceiverRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSReceiver> {
        Handle::<JSReceiver>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSTypedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<JSTypedArray> {
        Handle::<JSTypedArray>::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl MapRef {
    pub unsafe fn object(this: *const Self) -> Handle<Map> {
        Handle::<Map>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl NameRef {
    pub unsafe fn object(this: *const Self) -> Handle<Name> {
        Handle::<Name>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl NativeContextRef {
    pub unsafe fn object(this: *const Self) -> Handle<NativeContext> {
        Handle::<NativeContext>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<ObjectBoilerplateDescription> {
        Handle::<ObjectBoilerplateDescription>::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize,
        )
    }
}

impl PropertyCellRef {
    pub unsafe fn object(this: *const Self) -> Handle<PropertyCell> {
        Handle::<PropertyCell>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<RegExpBoilerplateDescription> {
        Handle::<RegExpBoilerplateDescription>::new_usize_ptr(
            (*(*this).base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl ScopeInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<ScopeInfo> {
        Handle::<ScopeInfo>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ScriptContextTableRef {
    pub unsafe fn object(this: *const Self) -> Handle<ScriptContextTable> {
        Handle::<ScriptContextTable>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle<SharedFunctionInfo> {
        Handle::<SharedFunctionInfo>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl SourceTextModuleRef {
    pub unsafe fn object(this: *const Self) -> Handle<SourceTextModule> {
        Handle::<SourceTextModule>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl StringRef {
    pub unsafe fn object(this: *const Self) -> Handle<String_> {
        Handle::<String_>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl SymbolRef {
    pub unsafe fn object(this: *const Self) -> Handle<Symbol> {
        Handle::<Symbol>::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl TemplateObjectDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle<TemplateObjectDescription> {
        Handle::<TemplateObjectDescription>::new_usize_ptr(
            (*(*this).base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl Tuple2Ref {
    pub unsafe fn object(this: *const Self) -> Handle<Tuple2> {
        Handle::<Tuple2>::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl UninitializedHeapNumberRef {
    pub unsafe fn object(this: *const Self) -> Handle<UninitializedHeapNumber> {
        Handle::<UninitializedHeapNumber>::new_usize_ptr(
            (*(*this).base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle<WeakHomomorphicFixedArray> {
        Handle::<WeakHomomorphicFixedArray>::new_usize_ptr(
            (*(*this).base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl ObjectRef {
    pub unsafe fn data(this: *const Self) -> *mut ObjectData { (*this).data_ }
}

impl JSFunctionRef {
    pub unsafe fn has_initial_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return JSFunction::has_initial_map(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        let result = JSFunctionData::has_initial_map(ObjectData::AsJSFunction(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )));
        if result == true {
            RecordConsistentJSFunctionViewDependencyIfNeeded(
                broker,
                *this,
                ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
                JSFunctionData::kHasInitialMap,
            );
        }
        result
    }

    pub unsafe fn has_instance_prototype(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return JSFunction::has_instance_prototype(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        }
        let result = JSFunctionData::has_instance_prototype(ObjectData::AsJSFunction(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )));
        if result == true {
            RecordConsistentJSFunctionViewDependencyIfNeeded(
                broker,
                *this,
                ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
                JSFunctionData::kHasInstancePrototype,
            );
        }
        result
    }

    pub unsafe fn PrototypeRequiresRuntimeLookup(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return JSFunction::PrototypeRequiresRuntimeLookup(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
            );
        }
        let result = JSFunctionData::PrototypeRequiresRuntimeLookup(ObjectData::AsJSFunction(ObjectRef::data(
            &raw const (*this).base.base.base.base,
        )));
        if result == false {
            RecordConsistentJSFunctionViewDependencyIfNeeded(
                broker,
                *this,
                ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
                JSFunctionData::kPrototypeRequiresRuntimeLookup,
            );
        }
        result
    }

    pub unsafe fn initial_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_Map_Tagged_Map(
                broker,
                internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
                    JSFunction::initial_map(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        RecordConsistentJSFunctionViewDependencyIfNeeded(
            broker,
            *this,
            ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::kInitialMap,
        );
        {
            rt::local!(v_1, MapRef);
            MapRef::ctor(
                v_1,
                JSFunctionData::initial_map(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))) as *mut ObjectData,
                true,
            );
            *v_1
        }
    }

    pub unsafe fn instance_prototype(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_HeapObject_Tagged_HeapObject(
                broker,
                internal_Cast_T_SourceLocation_520_00f89::<JSReceiver>(
                    JSFunction::instance_prototype(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        RecordConsistentJSFunctionViewDependencyIfNeeded(
            broker,
            *this,
            ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::kInstancePrototype,
        );
        {
            rt::local!(v_1, HeapObjectRef);
            HeapObjectRef::ctor(
                v_1,
                JSFunctionData::instance_prototype(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            *v_1
        }
    }

    pub unsafe fn raw_feedback_cell(this: *const Self, broker: *mut JSHeapBroker) -> FeedbackCellRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_FeedbackCell_Tagged_FeedbackCell(
                broker,
                internal_Cast_T_SourceLocation_520_d1ea1::<FeedbackCell, FeedbackCell>(
                    JSFunction::raw_feedback_cell(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        RecordConsistentJSFunctionViewDependencyIfNeeded(
            broker,
            *this,
            ObjectData::AsJSFunction(ObjectRef::data(&raw const (*this).base.base.base.base)),
            JSFunctionData::kFeedbackCell,
        );
        {
            rt::local!(v_1, FeedbackCellRef);
            FeedbackCellRef::ctor(
                v_1,
                JSFunctionData::raw_feedback_cell(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            *v_1
        }
    }

    pub unsafe fn context(this: *const Self, broker: *mut JSHeapBroker) -> ContextRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_Context_Tagged_Context(
                broker,
                internal_Cast_T_SourceLocation_520_d1ea1::<Context, Context>(
                    JSFunction::context(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        {
            rt::local!(v_1, ContextRef);
            ContextRef::ctor(
                v_1,
                JSFunctionData::context(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            *v_1
        }
    }

    pub unsafe fn shared(this: *const Self, broker: *mut JSHeapBroker) -> SharedFunctionInfoRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
                broker,
                internal_Cast_T_SourceLocation_520_d1ea1::<SharedFunctionInfo, SharedFunctionInfo>(
                    JSFunction::shared(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        {
            rt::local!(v_1, SharedFunctionInfoRef);
            SharedFunctionInfoRef::ctor(
                v_1,
                JSFunctionData::shared(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            *v_1
        }
    }

    pub unsafe fn dispatch_handle(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        JSFunction::dispatch_handle(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn code(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<CodeRef> {
        TryMakeRef_Code(
            broker,
            JSFunction::code(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(JSHeapBroker::isolate(broker)),
            ),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    pub unsafe fn native_context(this: *const Self, broker: *mut JSHeapBroker) -> NativeContextRef {
        MakeRefAssumeMemoryFence_NativeContext(
            broker,
            Context::native_context(
                ContextRef::object(&Self::context(this, broker)).internal_op_arrow_const_e867b().op_arrow(),
            ),
        )
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn function_template_info(
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) -> OptionalRef<FunctionTemplateInfoRef> {
        if !SharedFunctionInfo::IsApiFunction(Self::object(this).internal_op_arrow_const_e867b().op_arrow()) {
            return OptionalRef::<FunctionTemplateInfoRef>::new();
        }
        TryMakeRef_FunctionTemplateInfo(
            broker,
            SharedFunctionInfo::api_func_data(Self::object(this).internal_op_arrow_const_e867b().op_arrow()),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }

    pub unsafe fn context_header_size(this: *const Self) -> i32 {
        ScopeInfo::ContextHeaderLength(
            SharedFunctionInfo::scope_info(Self::object(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )
    }

    pub unsafe fn context_parameters_start(this: *const Self) -> i32 {
        ScopeInfo::ParametersStartIndex(
            SharedFunctionInfo::scope_info(Self::object(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )
    }

    pub unsafe fn scope_info(this: *const Self, broker: *mut JSHeapBroker) -> ScopeInfoRef {
        MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
            broker,
            SharedFunctionInfo::scope_info_AcquireLoadTag(
                Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        )
    }

    /// TODO(370343328): The compiler should not rely on the parameter count
    /// stored on the SFI but instead use the parameter count from the
    /// BytecodeArray or JSDispatchTable. Once remaining uses of the field are
    /// gone, these accessors should probably be removed.
    pub unsafe fn internal_formal_parameter_count_with_receiver_deprecated(this: *const Self) -> i32 {
        SharedFunctionInfo::internal_formal_parameter_count_with_receiver(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        ) as i32
    }

    pub unsafe fn internal_formal_parameter_count_without_receiver_deprecated(this: *const Self) -> i32 {
        SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
            Self::object(this).internal_op_arrow_const_e867b().op_arrow(),
        ) as i32
    }
}

impl JSObjectRef {
    pub unsafe fn GetObjectCreateMap(this: *const Self, broker: *mut JSHeapBroker) -> OptionalRef<MapRef> {
        let map_ref = HeapObjectRef::map(&raw const (*this).base.base, broker);
        // Note: implemented as an acquire-load.
        if !MapRef::is_prototype_map(&raw const map_ref) {
            return OptionalRef::<MapRef>::new();
        }
        let native_context = JSHeapBroker::target_native_context(broker);
        if !MapRef::BelongsToSameNativeContextAs(&raw const map_ref, broker, native_context.base) {
            return OptionalRef::<MapRef>::new();
        }
        let maybe_proto_info = DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_4234>(
            JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_76f19::<Union_Smi_4234>(
                broker,
                Map::prototype_info_AcquireLoadTag(
                    MapRef::object(&raw const map_ref).internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
            ),
        );
        if !crate::src::objects::heap_object::IsPrototypeInfo(maybe_proto_info.internal_op_deref_const_1a7e3()) {
            return OptionalRef::<MapRef>::new();
        }
        let maybe_object_create_map = PrototypeInfo::ObjectCreateMap(
            internal_Cast_T_SourceLocation_520_cef79::<Object, PrototypeInfo>(
                maybe_proto_info,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            kAcquireLoad,
        );
        if !maybe_object_create_map.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return OptionalRef::<MapRef>::new();
        }
        rt::local!(object_create_map, MapRef);
        MapRef::ctor(
            object_create_map,
            JSHeapBroker::GetOrCreateData_HeapObject(
                broker,
                maybe_object_create_map
                    .base
                    .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                <Flags<u32>>::base_new_T_a7beb(kAssumeMemoryFence),
            ),
            true,
        );
        // A JSGlobalProxy might have navigated concurrently on the main thread and
        // populated PrototypeInfo with a map from a different native context.
        if !MapRef::BelongsToSameNativeContextAs(object_create_map, broker, native_context.base) {
            return OptionalRef::<MapRef>::new();
        }
        if MapRef::IsJSGlobalProxyMap(&raw const map_ref) {
            // Subscribe to map changes on the global proxy so that if it detaches or
            // navigates to another context, the optimized code is deoptimized and stops
            // using the pre-navigation ObjectCreateMap.
            if !MapRef::is_stable(&raw const map_ref) {
                return OptionalRef::<MapRef>::new();
            }
            CompilationDependencies::DependOnStableMap(JSHeapBroker::dependencies(broker), map_ref);
        }
        OptionalRef::<MapRef>::new_MapRef(*object_create_map)
    }

    /// Check if this object is its creation context's %ArrayPrototype% or
    /// %ObjectPrototype%.
    pub unsafe fn IsArrayOrObjectPrototype(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let map = HeapObjectRef::map(&raw const (*this).base.base, broker);
        if MapRef::instance_type(&raw const map) == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        // Keep in sync with Isolate::IsInCreationContext:
        let metamap = HeapObjectRef::map(&raw const map.base, broker);
        // Filter out native-context independent objects.
        if MapRef::object(&raw const metamap)
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_eq::<1>(GetReadOnlyRoots().meta_map().base.base.base)
        {
            return false;
        }
        let native_context =
            OptionalRef::<NativeContextRef>::new_NativeContextRef(MapRef::native_context(&raw const metamap, broker));
        if !native_context.has_value() {
            return false;
        }
        ObjectRef::equals(
            &NativeContextRef::initial_array_prototype(
                OptionalRef_ArrowOperatorHelper::<NativeContextRef>::op_arrow(
                    &mut native_context.compiler_op_arrow_const_0aea8(),
                ),
                broker,
            )
            .base
            .base
            .base,
            (*this).base.base.base,
        )
    }
}

impl PropertyCellRef {
    pub unsafe fn Cache(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return true;
        }
        rt::check!(
            JSHeapBroker::mode(broker) == JSHeapBroker::kSerializing
                || JSHeapBroker::mode(broker) == JSHeapBroker::kSerialized,
            V8_Fatal,
            c"broker->mode() == JSHeapBroker::kSerializing || broker->mode() == JSHeapBroker::kSerialized"
        );
        PropertyCellData::Cache(ObjectData::AsPropertyCell(ObjectRef::data(&raw const (*this).base.base)), broker)
    }
}

impl NativeContextRef {
    pub unsafe fn GlobalIsDetached(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let proxy_proto = MapRef::prototype(
            &HeapObjectRef::map(&Self::global_proxy_object(this, broker).base.base.base, broker),
            broker,
        )
        .base;
        !ObjectRef::equals(&raw const proxy_proto, Self::global_object(this, broker).base.base.base.base)
    }
}

impl JSGlobalObjectRef {
    /// Can be called even when there is no property cell for the given name.
    pub unsafe fn GetPropertyCell(
        this: *const Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        access_mode: AccessMode,
    ) -> OptionalRef<PropertyCellRef> {
        let mut maybe_cell = ConcurrentLookupIterator::TryGetPropertyCell(
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate_or_isolate(broker),
            DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Self::object(&NativeContextRef::global_object(
                &JSHeapBroker::target_native_context(broker),
                broker,
            ))),
            DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const name)),
            if access_mode == access_mode::kLoad {
                concurrent_lookup_iterator_search_cached_property::kYes
            } else {
                concurrent_lookup_iterator_search_cached_property::kNo
            },
        );
        if !maybe_cell.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return OptionalRef::<PropertyCellRef>::new();
        }
        TryMakeRef_PropertyCell_Tagged_PropertyCell(
            broker,
            *__Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_op_deref_67575(&raw mut maybe_cell),
            <Flags<u32>>::base_new_fa6b1(),
        )
    }
}

pub unsafe fn op_shl(os: *mut ostream, ref_: ObjectRef) -> *mut ostream {
    if !(*v8_flags.p()).concurrent_recompilation.to_bool() {
        // We cannot be in a background thread so it's safe to read the heap.
        op_shl_char_traits_i8_i8_ptr(
            op_shl_Object(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(os, ObjectRef::data(&raw const ref_) as *const rt::c_void),
                    c" {".as_ptr(),
                ),
                ObjectRef::object(&raw const ref_),
            ),
            c"}".as_ptr(),
        )
    } else if (*ref_.data_).should_access_heap() {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_Object(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(os, ObjectRef::data(&raw const ref_) as *const rt::c_void),
                    c" {".as_ptr(),
                ),
                ObjectRef::object(&raw const ref_),
            ),
            c"}".as_ptr(),
        )
    } else {
        ostream::op_shl_void_ptr(os, ObjectRef::data(&raw const ref_) as *const rt::c_void)
    }
}

impl CodeRef {
    pub unsafe fn GetInlinedBytecodeSize(this: *const Self) -> u32 {
        let code = Self::object(this).internal_op_deref_const_a21ff();
        let value = Code::inlined_bytecode_size(code.op_arrow());
        if value != 0 && Code::marked_for_deoptimization(code.op_arrow()) {
            // Don't report inlined bytecode size if the code object was already
            // deoptimized.
            return 0;
        }
        value
    }
}

impl DataHandlerRef {
    pub unsafe fn data_field_count(this: *const Self) -> i32 {
        DataHandler::data_field_count(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn data(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> OptionalRef<ObjectRef> {
        let array_index = index.wrapping_sub(1);
        let data_val = <TaggedMember<MaybeObject>>::internal_Relaxed_Load_const_40835(
            (DataHandler::data(Self::object(this).internal_op_arrow_const_e867b().op_arrow())
                as *mut TaggedMember<MaybeObject>)
                .offset(array_index as isize),
        );
        if data_val.base.internal_IsSmi_const_be119() {
            return OptionalRef::<ObjectRef>::new_ObjectRef(MakeRefAssumeMemoryFence_Smi(
                broker,
                internal_Cast_T_SourceLocation_520_c6a5f::<MaybeObject>(data_val, SourceLocation::CurrentIfDebug()),
            ));
        }
        let mut heap_object = Tagged_HeapObject::new();
        if data_val
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            return TryMakeRef_Object_Tagged_Object(
                broker,
                Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                <Flags<u32>>::base_new_T_a7beb(kAssumeMemoryFence),
            );
        }
        OptionalRef::<ObjectRef>::new_nullopt_t(nullopt)
    }

    pub unsafe fn IsFastProxyHandler(this: *const Self) -> bool {
        let smi_handler = DataHandler::smi_handler(Self::object(this).internal_op_arrow_const_e867b().op_arrow());
        if !smi_handler.base.base.internal_IsSmi_const_be119() {
            return false;
        }
        if BitField_Kind_0_4::base_decode_u32_94e85::<{ BitField_Kind_0_4::base_kMask_cbb72 }, { base_kShift_185f4 }>(
            internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, Code>>(
                smi_handler,
                SourceLocation::CurrentIfDebug(),
            )
            .value() as u32,
        ) != load_handler_kind::kProxy
        {
            return false;
        }
        Self::data_field_count(this) == LoadHandler::kProxyDataFieldCount
    }
}

/// Whether we are loading a property or storing to a property.
/// For a store during literal creation, do not walk up the prototype chain.
/// For a define operation, we behave similarly to kStoreInLiteral, but with
/// distinct semantics for private class fields (in which private field
/// accesses must throw when storing a field which does not exist, or
/// adding/defining a field which already exists).
pub type AccessMode = u8;
pub mod access_mode {
    pub const kLoad: u8 = 0;
    pub const kStore: u8 = 1;
    pub const kStoreInLiteral: u8 = 2;
    pub const kHas: u8 = 3;
    pub const kDefine: u8 = 4;
}

#[inline]
pub unsafe fn IsAnyStore(mode: AccessMode) -> bool {
    mode == access_mode::kStore || mode == access_mode::kStoreInLiteral || mode == access_mode::kDefine
}

#[inline]
pub unsafe fn IsDefiningStore(mode: AccessMode) -> bool {
    mode == access_mode::kStoreInLiteral || mode == access_mode::kDefine
}

pub type OddballType = u8;
pub mod oddball_type {
    /// Not an Oddball.
    pub const kNone: u8 = 0;
    /// True or False.
    pub const kBoolean: u8 = 1;
    pub const kUndefined: u8 = 2;
    pub const kNull: u8 = 3;
}

pub type HoleType = u8;
pub mod hole_type {
    /// Not a Hole.
    pub const kNone: u8 = 0;
    pub const kTheHole: u8 = 1;
    pub const kPropertyCellHole: u8 = 2;
    pub const kHashTableHole: u8 = 3;
    pub const kPromiseHole: u8 = 4;
    pub const kTdzHole: u8 = 5;
    pub const kExceptionHole: u8 = 6;
    pub const kTerminationException: u8 = 7;
    pub const kUninitializedHole: u8 = 8;
    pub const kArgumentsMarker: u8 = 9;
    pub const kOptimizedOut: u8 = 10;
    pub const kStaleRegister: u8 = 11;
    pub const kSelfReferenceMarker: u8 = 12;
    pub const kBasicBlockCountersMarker: u8 = 13;
    pub const kGeneric: u8 = kTheHole;
}

pub type RefSerializationKind = i32;
pub mod ref_serialization_kind {
    /// Skips serialization.
    pub const kNeverSerialized: i32 = 0;
    /// Can be serialized on demand from the background thread.
    pub const kBackgroundSerialized: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_AccessorInfo {
    pub _empty: u8,
}

impl ref_traits_AccessorInfo {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_AllocationSite {
    pub _empty: u8,
}

impl ref_traits_AllocationSite {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_ArrayBoilerplateDescription {
    pub _empty: u8,
}

impl ref_traits_ArrayBoilerplateDescription {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_BigInt {
    pub _empty: u8,
}

impl ref_traits_BigInt {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_BytecodeArray {
    pub _empty: u8,
}

impl ref_traits_BytecodeArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Cell {
    pub _empty: u8,
}

impl ref_traits_Cell {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Code {
    pub _empty: u8,
}

impl ref_traits_Code {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Context {
    pub _empty: u8,
}

impl ref_traits_Context {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_ContextCell {
    pub _empty: u8,
}

impl ref_traits_ContextCell {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_DataHandler {
    pub _empty: u8,
}

impl ref_traits_DataHandler {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_DescriptorArray {
    pub _empty: u8,
}

impl ref_traits_DescriptorArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_FeedbackCell {
    pub _empty: u8,
}

impl ref_traits_FeedbackCell {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_FeedbackVector {
    pub _empty: u8,
}

impl ref_traits_FeedbackVector {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_FixedArray {
    pub _empty: u8,
}

impl ref_traits_FixedArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_FixedArrayBase {
    pub _empty: u8,
}

impl ref_traits_FixedArrayBase {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_FixedDoubleArray {
    pub _empty: u8,
}

impl ref_traits_FixedDoubleArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_FunctionTemplateInfo {
    pub _empty: u8,
}

impl ref_traits_FunctionTemplateInfo {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_HeapNumber {
    pub _empty: u8,
}

impl ref_traits_HeapNumber {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_HeapObject {
    pub _empty: u8,
}

impl ref_traits_HeapObject {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_InternalizedString {
    pub _empty: u8,
}

impl ref_traits_InternalizedString {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSArray {
    pub _empty: u8,
}

impl ref_traits_JSArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSBoundFunction {
    pub _empty: u8,
}

impl ref_traits_JSBoundFunction {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSDataView {
    pub _empty: u8,
}

impl ref_traits_JSDataView {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSFunction {
    pub _empty: u8,
}

impl ref_traits_JSFunction {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSFunctionWithPrototype {
    pub _empty: u8,
}

impl ref_traits_JSFunctionWithPrototype {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSFunctionWithoutPrototype {
    pub _empty: u8,
}

impl ref_traits_JSFunctionWithoutPrototype {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSGlobalObject {
    pub _empty: u8,
}

impl ref_traits_JSGlobalObject {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSGlobalProxy {
    pub _empty: u8,
}

impl ref_traits_JSGlobalProxy {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSObject {
    pub _empty: u8,
}

impl ref_traits_JSObject {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSPrimitiveWrapper {
    pub _empty: u8,
}

impl ref_traits_JSPrimitiveWrapper {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSProxy {
    pub _empty: u8,
}

impl ref_traits_JSProxy {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSReceiver {
    pub _empty: u8,
}

impl ref_traits_JSReceiver {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_JSTypedArray {
    pub _empty: u8,
}

impl ref_traits_JSTypedArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Map {
    pub _empty: u8,
}

impl ref_traits_Map {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Name {
    pub _empty: u8,
}

impl ref_traits_Name {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_NativeContext {
    pub _empty: u8,
}

impl ref_traits_NativeContext {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_ObjectBoilerplateDescription {
    pub _empty: u8,
}

impl ref_traits_ObjectBoilerplateDescription {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_PropertyCell {
    pub _empty: u8,
}

impl ref_traits_PropertyCell {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_RegExpBoilerplateDescription {
    pub _empty: u8,
}

impl ref_traits_RegExpBoilerplateDescription {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_ScopeInfo {
    pub _empty: u8,
}

impl ref_traits_ScopeInfo {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_ScriptContextTable {
    pub _empty: u8,
}

impl ref_traits_ScriptContextTable {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kBackgroundSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_SharedFunctionInfo {
    pub _empty: u8,
}

impl ref_traits_SharedFunctionInfo {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_SourceTextModule {
    pub _empty: u8,
}

impl ref_traits_SourceTextModule {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_String_ {
    pub _empty: u8,
}

impl ref_traits_String_ {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Symbol {
    pub _empty: u8,
}

impl ref_traits_Symbol {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_TemplateObjectDescription {
    pub _empty: u8,
}

impl ref_traits_TemplateObjectDescription {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_Tuple2 {
    pub _empty: u8,
}

impl ref_traits_Tuple2 {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_UninitializedHeapNumber {
    pub _empty: u8,
}

impl ref_traits_UninitializedHeapNumber {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ref_traits_WeakHomomorphicFixedArray {
    pub _empty: u8,
}

impl ref_traits_WeakHomomorphicFixedArray {
    pub const ref_serialization_kind: RefSerializationKind = ref_serialization_kind::kNeverSerialized;
}

/// Wrapper around heap refs which works roughly like a std::optional, but
/// doesn't use extra storage for a boolean, but instead uses a null data pointer
/// as a sentinel no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalRef<TRef> {
    pub data_: *mut ObjectData,
    pub _of: std::marker::PhantomData<TRef>,
}

/// {ArrowOperatorHelper} is returned by {OptionalRef::operator->}. It should
/// never be stored anywhere or used in any other code; no one should ever have
/// to spell out {ArrowOperatorHelper} in code. Its only purpose is to be
/// dereferenced immediately by "operator-> chaining". Returning the address of
/// the field is valid because this objects lifetime only ends at the end of
/// the full statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalRef_ArrowOperatorHelper<TRef> {
    pub object_: TRef,
}

impl<TRef: Copy> OptionalRef_ArrowOperatorHelper<TRef> {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut TRef { &raw mut (*this).object_ }

    #[inline]
    pub unsafe fn new(object: TRef) -> Self { Self { object_: object } }
}

impl<TRef: Copy> OptionalRef<TRef> {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>(), _of: std::marker::PhantomData } }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }

    /// Allow implicit upcasting from compatible refs.
    #[inline(always)]
    pub unsafe fn new_CellRef(ref_: CellRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_ContextRef(ref_: ContextRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObjectRef(ref_: HeapObjectRef) -> Self {
        Self { data_: ref_.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_JSFunctionRef(ref_: JSFunctionRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_MapRef(ref_: MapRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_InternalizedStringRef(ref_: InternalizedStringRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_SymbolRef(ref_: SymbolRef) -> Self {
        Self { data_: ref_.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn new_PropertyCellRef(ref_: PropertyCellRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl OptionalRef<ObjectRef> {
    /// Allow implicit upcasting from OptionalRefs with compatible refs.
    #[inline(always)]
    pub unsafe fn new_T<SRef: Copy>(ref_: OptionalRef<SRef>) -> Self {
        Self { data_: ref_.data_, _of: std::marker::PhantomData }
    }
}

impl OptionalRef<AllocationSiteRef> {
    #[inline(always)]
    pub unsafe fn new_AllocationSiteRef(ref_: AllocationSiteRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_e3572(self) -> AllocationSiteRef {
        rt::local!(v_1, AllocationSiteRef);
        AllocationSiteRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_b68fa(self) -> AllocationSiteRef { self.compiler_value_const_e3572() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_dfcf7(self) -> OptionalRef_ArrowOperatorHelper<AllocationSiteRef> {
        OptionalRef_ArrowOperatorHelper::<AllocationSiteRef>::new(self.compiler_value_const_e3572())
    }
}

impl OptionalRef<ArrayBoilerplateDescriptionRef> {
    #[inline(always)]
    pub unsafe fn new_ArrayBoilerplateDescriptionRef(ref_: ArrayBoilerplateDescriptionRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_7eaad(self) -> ArrayBoilerplateDescriptionRef {
        rt::local!(v_1, ArrayBoilerplateDescriptionRef);
        ArrayBoilerplateDescriptionRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<BytecodeArrayRef> {
    #[inline(always)]
    pub unsafe fn new_BytecodeArrayRef(ref_: BytecodeArrayRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_fe64a(self) -> BytecodeArrayRef {
        rt::local!(v_1, BytecodeArrayRef);
        BytecodeArrayRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_2886b(self) -> OptionalRef_ArrowOperatorHelper<BytecodeArrayRef> {
        OptionalRef_ArrowOperatorHelper::<BytecodeArrayRef>::new(self.compiler_value_const_fe64a())
    }
}

impl OptionalRef<CodeRef> {
    #[inline(always)]
    pub unsafe fn new_CodeRef(ref_: CodeRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_6ce29(self) -> CodeRef {
        rt::local!(v_1, CodeRef);
        CodeRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_9d4ac(self) -> OptionalRef_ArrowOperatorHelper<CodeRef> {
        OptionalRef_ArrowOperatorHelper::<CodeRef>::new(self.compiler_value_const_6ce29())
    }
}

impl OptionalRef<ContextCellRef> {
    #[inline(always)]
    pub unsafe fn new_ContextCellRef(ref_: ContextCellRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_790a0(self) -> ContextCellRef {
        rt::local!(v_1, ContextCellRef);
        ContextCellRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<DescriptorArrayRef> {
    #[inline(always)]
    pub unsafe fn new_DescriptorArrayRef(ref_: DescriptorArrayRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_ac7a4(self) -> DescriptorArrayRef {
        rt::local!(v_1, DescriptorArrayRef);
        DescriptorArrayRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<FeedbackCellRef> {
    #[inline(always)]
    pub unsafe fn new_FeedbackCellRef(ref_: FeedbackCellRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_fb2b3(self) -> FeedbackCellRef {
        rt::local!(v_1, FeedbackCellRef);
        FeedbackCellRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<FeedbackVectorRef> {
    #[inline(always)]
    pub unsafe fn new_FeedbackVectorRef(ref_: FeedbackVectorRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_6f6c0(self) -> FeedbackVectorRef {
        rt::local!(v_1, FeedbackVectorRef);
        FeedbackVectorRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_b5237(self) -> FeedbackVectorRef { self.compiler_value_const_6f6c0() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_7e66d(self) -> OptionalRef_ArrowOperatorHelper<FeedbackVectorRef> {
        OptionalRef_ArrowOperatorHelper::<FeedbackVectorRef>::new(self.compiler_value_const_6f6c0())
    }
}

impl OptionalRef<FixedArrayBaseRef> {
    #[inline(always)]
    pub unsafe fn new_FixedArrayBaseRef(ref_: FixedArrayBaseRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_e780c(self) -> FixedArrayBaseRef {
        rt::local!(v_1, FixedArrayBaseRef);
        FixedArrayBaseRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_ae206(self) -> FixedArrayBaseRef { self.compiler_value_const_e780c() }
}

impl OptionalRef<FixedArrayRef> {
    #[inline(always)]
    pub unsafe fn new_FixedArrayRef(ref_: FixedArrayRef) -> Self {
        Self { data_: ref_.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_286ff(self) -> FixedArrayRef {
        rt::local!(v_1, FixedArrayRef);
        FixedArrayRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_b3c60(self) -> OptionalRef_ArrowOperatorHelper<FixedArrayRef> {
        OptionalRef_ArrowOperatorHelper::<FixedArrayRef>::new(self.compiler_value_const_286ff())
    }
}

impl OptionalRef<FunctionTemplateInfoRef> {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplateInfoRef(ref_: FunctionTemplateInfoRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_3c399(self) -> FunctionTemplateInfoRef {
        rt::local!(v_1, FunctionTemplateInfoRef);
        FunctionTemplateInfoRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<HeapNumberRef> {
    #[inline(always)]
    pub unsafe fn new_HeapNumberRef(ref_: HeapNumberRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_ae610(self) -> HeapNumberRef {
        rt::local!(v_1, HeapNumberRef);
        HeapNumberRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<JSArrayRef> {
    #[inline(always)]
    pub unsafe fn new_JSArrayRef(ref_: JSArrayRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_9ce7a(self) -> JSArrayRef {
        rt::local!(v_1, JSArrayRef);
        JSArrayRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_c27e1(self) -> JSArrayRef { self.compiler_value_const_9ce7a() }
}

impl OptionalRef<JSGlobalObjectRef> {
    #[inline(always)]
    pub unsafe fn new_JSGlobalObjectRef(ref_: JSGlobalObjectRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_387f5(self) -> JSGlobalObjectRef {
        rt::local!(v_1, JSGlobalObjectRef);
        JSGlobalObjectRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<JSGlobalProxyRef> {
    #[inline(always)]
    pub unsafe fn new_JSGlobalProxyRef(ref_: JSGlobalProxyRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_30054(self) -> JSGlobalProxyRef {
        rt::local!(v_1, JSGlobalProxyRef);
        JSGlobalProxyRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<JSObjectRef> {
    #[inline(always)]
    pub unsafe fn new_JSObjectRef(ref_: JSObjectRef) -> Self {
        Self { data_: ref_.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_7dc3a(self) -> JSObjectRef {
        rt::local!(v_1, JSObjectRef);
        JSObjectRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_42eec(self) -> JSObjectRef { self.compiler_value_const_7dc3a() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_649d4(self) -> OptionalRef_ArrowOperatorHelper<JSObjectRef> {
        OptionalRef_ArrowOperatorHelper::<JSObjectRef>::new(self.compiler_value_const_7dc3a())
    }
}

impl OptionalRef<JSReceiverRef> {
    #[inline(always)]
    pub unsafe fn new_JSReceiverRef(ref_: JSReceiverRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_77a4d(self) -> JSReceiverRef {
        rt::local!(v_1, JSReceiverRef);
        JSReceiverRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_5a73f(self) -> JSReceiverRef { self.compiler_value_const_77a4d() }
}

impl OptionalRef<JSTypedArrayRef> {
    #[inline(always)]
    pub unsafe fn new_JSTypedArrayRef(ref_: JSTypedArrayRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_48168(self) -> JSTypedArrayRef {
        rt::local!(v_1, JSTypedArrayRef);
        JSTypedArrayRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_bd011(self) -> OptionalRef_ArrowOperatorHelper<JSTypedArrayRef> {
        OptionalRef_ArrowOperatorHelper::<JSTypedArrayRef>::new(self.compiler_value_const_48168())
    }
}

impl OptionalRef<NameRef> {
    #[inline(always)]
    pub unsafe fn new_NameRef(ref_: NameRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_191ad(self) -> NameRef {
        rt::local!(v_1, NameRef);
        NameRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_4b7e1(self) -> NameRef { self.compiler_value_const_191ad() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_68060(self) -> OptionalRef_ArrowOperatorHelper<NameRef> {
        OptionalRef_ArrowOperatorHelper::<NameRef>::new(self.compiler_value_const_191ad())
    }
}

impl OptionalRef<NativeContextRef> {
    #[inline(always)]
    pub unsafe fn new_NativeContextRef(ref_: NativeContextRef) -> Self {
        Self { data_: ref_.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_e8b33(self) -> NativeContextRef {
        rt::local!(v_1, NativeContextRef);
        NativeContextRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_0aea8(self) -> OptionalRef_ArrowOperatorHelper<NativeContextRef> {
        OptionalRef_ArrowOperatorHelper::<NativeContextRef>::new(self.compiler_value_const_e8b33())
    }
}

impl OptionalRef<ObjectBoilerplateDescriptionRef> {
    #[inline(always)]
    pub unsafe fn new_ObjectBoilerplateDescriptionRef(ref_: ObjectBoilerplateDescriptionRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_aacab(self) -> ObjectBoilerplateDescriptionRef {
        rt::local!(v_1, ObjectBoilerplateDescriptionRef);
        ObjectBoilerplateDescriptionRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<ObjectRef> {
    #[inline(always)]
    pub unsafe fn new_ObjectRef(ref_: ObjectRef) -> Self { Self { data_: ref_.data_, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn compiler_value_const_89a8a(self) -> ObjectRef { ObjectRef::new(self.data_, false) }

    #[inline]
    pub unsafe fn compiler_op_deref_const_636c6(self) -> ObjectRef { self.compiler_value_const_89a8a() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_e4f7d(self) -> OptionalRef_ArrowOperatorHelper<ObjectRef> {
        OptionalRef_ArrowOperatorHelper::<ObjectRef>::new(self.compiler_value_const_89a8a())
    }
}

impl OptionalRef<RegExpBoilerplateDescriptionRef> {
    #[inline(always)]
    pub unsafe fn new_RegExpBoilerplateDescriptionRef(ref_: RegExpBoilerplateDescriptionRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_ee333(self) -> RegExpBoilerplateDescriptionRef {
        rt::local!(v_1, RegExpBoilerplateDescriptionRef);
        RegExpBoilerplateDescriptionRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<ScopeInfoRef> {
    #[inline(always)]
    pub unsafe fn new_ScopeInfoRef(ref_: ScopeInfoRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_3367b(self) -> ScopeInfoRef {
        rt::local!(v_1, ScopeInfoRef);
        ScopeInfoRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_89e75(self) -> OptionalRef_ArrowOperatorHelper<ScopeInfoRef> {
        OptionalRef_ArrowOperatorHelper::<ScopeInfoRef>::new(self.compiler_value_const_3367b())
    }
}

impl OptionalRef<ScriptContextTableRef> {
    #[inline(always)]
    pub unsafe fn new_ScriptContextTableRef(ref_: ScriptContextTableRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_38377(self) -> ScriptContextTableRef {
        rt::local!(v_1, ScriptContextTableRef);
        ScriptContextTableRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<SharedFunctionInfoRef> {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfoRef(ref_: SharedFunctionInfoRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_23901(self) -> SharedFunctionInfoRef {
        rt::local!(v_1, SharedFunctionInfoRef);
        SharedFunctionInfoRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_3823a(self) -> SharedFunctionInfoRef { self.compiler_value_const_23901() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_f554e(self) -> OptionalRef_ArrowOperatorHelper<SharedFunctionInfoRef> {
        OptionalRef_ArrowOperatorHelper::<SharedFunctionInfoRef>::new(self.compiler_value_const_23901())
    }
}

impl OptionalRef<StringRef> {
    #[inline(always)]
    pub unsafe fn new_StringRef(ref_: StringRef) -> Self {
        Self { data_: ref_.base.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_8ee3a(self) -> StringRef {
        rt::local!(v_1, StringRef);
        StringRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_1e23c(self) -> StringRef { self.compiler_value_const_8ee3a() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_9a060(self) -> OptionalRef_ArrowOperatorHelper<StringRef> {
        OptionalRef_ArrowOperatorHelper::<StringRef>::new(self.compiler_value_const_8ee3a())
    }
}

impl OptionalRef<TemplateObjectDescriptionRef> {
    #[inline(always)]
    pub unsafe fn new_TemplateObjectDescriptionRef(ref_: TemplateObjectDescriptionRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_6b778(self) -> TemplateObjectDescriptionRef {
        rt::local!(v_1, TemplateObjectDescriptionRef);
        TemplateObjectDescriptionRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<WeakHomomorphicFixedArrayRef> {
    #[inline(always)]
    pub unsafe fn new_WeakHomomorphicFixedArrayRef(ref_: WeakHomomorphicFixedArrayRef) -> Self {
        Self { data_: ref_.base.base.data_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compiler_value_const_13d38(self) -> WeakHomomorphicFixedArrayRef {
        rt::local!(v_1, WeakHomomorphicFixedArrayRef);
        WeakHomomorphicFixedArrayRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<CellRef> {
    #[inline]
    pub unsafe fn compiler_value_const_2d9ee(self) -> CellRef {
        rt::local!(v_1, CellRef);
        CellRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_6ec55(self) -> CellRef { self.compiler_value_const_2d9ee() }
}

impl OptionalRef<ContextRef> {
    #[inline]
    pub unsafe fn compiler_value_const_d41bc(self) -> ContextRef {
        rt::local!(v_1, ContextRef);
        ContextRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_9e57e(self) -> ContextRef { self.compiler_value_const_d41bc() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_60919(self) -> OptionalRef_ArrowOperatorHelper<ContextRef> {
        OptionalRef_ArrowOperatorHelper::<ContextRef>::new(self.compiler_value_const_d41bc())
    }
}

impl OptionalRef<HeapObjectRef> {
    #[inline]
    pub unsafe fn compiler_value_const_186cd(self) -> HeapObjectRef {
        rt::local!(v_1, HeapObjectRef);
        HeapObjectRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_5b020(self) -> HeapObjectRef { self.compiler_value_const_186cd() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_7a341(self) -> OptionalRef_ArrowOperatorHelper<HeapObjectRef> {
        OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::new(self.compiler_value_const_186cd())
    }
}

impl OptionalRef<InternalizedStringRef> {
    #[inline]
    pub unsafe fn compiler_value_const_73e30(self) -> InternalizedStringRef {
        rt::local!(v_1, InternalizedStringRef);
        InternalizedStringRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

impl OptionalRef<JSFunctionRef> {
    #[inline]
    pub unsafe fn compiler_value_const_ac41e(self) -> JSFunctionRef {
        rt::local!(v_1, JSFunctionRef);
        JSFunctionRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_7a953(self) -> JSFunctionRef { self.compiler_value_const_ac41e() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_4d239(self) -> OptionalRef_ArrowOperatorHelper<JSFunctionRef> {
        OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::new(self.compiler_value_const_ac41e())
    }
}

impl OptionalRef<MapRef> {
    #[inline]
    pub unsafe fn compiler_value_const_c8d05(self) -> MapRef {
        rt::local!(v_1, MapRef);
        MapRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_071cb(self) -> MapRef { self.compiler_value_const_c8d05() }

    #[inline]
    pub unsafe fn compiler_op_arrow_const_e229c(self) -> OptionalRef_ArrowOperatorHelper<MapRef> {
        OptionalRef_ArrowOperatorHelper::<MapRef>::new(self.compiler_value_const_c8d05())
    }

    #[inline]
    pub unsafe fn hash_value(self) -> usize {
        if self.has_value() {
            ObjectRef::hash_value(&mut self.compiler_value_const_c8d05() as *mut MapRef as *const ObjectRef)
        } else {
            hash_value_i32(0)
        }
    }
}

impl OptionalRef<PropertyCellRef> {
    #[inline]
    pub unsafe fn compiler_value_const_20ea4(self) -> PropertyCellRef {
        rt::local!(v_1, PropertyCellRef);
        PropertyCellRef::ctor(v_1, self.data_, false);
        *v_1
    }

    #[inline]
    pub unsafe fn compiler_op_deref_const_f6064(self) -> PropertyCellRef { self.compiler_value_const_20ea4() }
}

impl OptionalRef<SymbolRef> {
    #[inline]
    pub unsafe fn compiler_value_const_d3e93(self) -> SymbolRef {
        rt::local!(v_1, SymbolRef);
        SymbolRef::ctor(v_1, self.data_, false);
        *v_1
    }
}

#[inline]
pub unsafe fn op_eq_T<T: Copy>(lhs: OptionalRef<T>, rhs: OptionalRef<T>) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn hash_value_MapRef(ref_: OptionalRef<MapRef>) -> usize { ref_.hash_value() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRef {
    /// Should be used only by object() getters.
    pub data_: *mut ObjectData,
}

impl ObjectRef {
    #[inline]
    pub unsafe fn new(data: *mut ObjectData, check_type: bool) -> Self {
        let this = Self { data_: data };
        rt::check!(!this.data_.is_null(), V8_Fatal, c"(data_) != nullptr");
        this
    }

    #[inline]
    pub unsafe fn hash_value(this: *const Self) -> usize { hash_combine_usize(Self::object(this).base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRef_Hash {
    pub _empty: u8,
}

impl ObjectRef_Hash {
    #[inline]
    pub unsafe fn call(self, ref_: ObjectRef) -> usize { ObjectRef::hash_value(&raw const ref_) }
}

#[inline]
pub unsafe fn op_eq(lhs: ObjectRef, rhs: ObjectRef) -> bool { ObjectRef::equals(&raw const lhs, rhs) }

#[inline]
pub unsafe fn op_ne(lhs: ObjectRef, rhs: ObjectRef) -> bool { !ObjectRef::equals(&raw const lhs, rhs) }

#[inline]
pub unsafe fn op_lt(lhs: ObjectRef, rhs: ObjectRef) -> bool { lhs.data_ < rhs.data_ }

/// Temporary class that carries information from a Map. We'd like to remove
/// this class and use MapRef instead, but we can't as long as we support the
/// kDisabled broker mode. That's because obtaining the MapRef via
/// HeapObjectRef::map() requires a HandleScope when the broker is disabled.
/// During OptimizeGraph we generally don't have a HandleScope, however. There
/// are two places where we therefore use GetHeapObjectType() instead. Both that
/// function and this class should eventually be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectType {
    pub instance_type_: InstanceType,
    pub elements_kind_: ElementsKind,
    pub oddball_type_: OddballType,
    pub hole_type_: HoleType,
    pub flags_: Flags<u8>,
}

pub type HeapObjectType_Flag = u8;
impl HeapObjectType {
    pub const kUndetectable: HeapObjectType_Flag = 1 << 0;
    pub const kCallable: HeapObjectType_Flag = 1 << 1;

    #[inline]
    pub unsafe fn new(
        instance_type: InstanceType,
        elements_kind: ElementsKind,
        flags: Flags<u8>,
        oddball_type: OddballType,
        hole_type: HoleType,
    ) -> Self {
        Self {
            instance_type_: instance_type,
            elements_kind_: elements_kind,
            oddball_type_: oddball_type,
            hole_type_: hole_type,
            flags_: flags,
        }
    }

    #[inline]
    pub unsafe fn oddball_type(self) -> OddballType { self.oddball_type_ }

    /// For compatibility with MapRef.
    #[inline]
    pub unsafe fn oddball_type_JSHeapBroker_ptr(self, broker: *mut JSHeapBroker) -> OddballType { self.oddball_type_ }

    #[inline]
    pub unsafe fn instance_type(self) -> InstanceType { self.instance_type_ }

    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.elements_kind_ }

    #[inline]
    pub unsafe fn is_callable(this: *const Self) -> bool {
        base_op_and_T_T_da37f((*this).flags_, Self::kCallable).base_to_u8_const_a53a3() != 0
    }

    #[inline]
    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        base_op_and_T_T_da37f((*this).flags_, Self::kUndetectable).base_to_u8_const_a53a3() != 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRef {
    pub base: ObjectRef,
}

impl HeapObjectRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        *(this as *mut ObjectRef) = ObjectRef::new(data, false);
        if check_type {
            rt::check!(ObjectRef::IsHeapObject(this as *const ObjectRef), V8_Fatal, c"IsHeapObject()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellRef {
    pub base: HeapObjectRef,
}

impl PropertyCellRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsPropertyCell(&raw const (*this).base.base), V8_Fatal, c"IsPropertyCell()");
        }
    }

    #[inline]
    pub unsafe fn CacheAsProtector(this: *const Self, broker: *mut JSHeapBroker) {
        let cached = Self::Cache(this, broker);
        // A protector always holds a Smi value and its cell type never changes, so
        // Cache can't fail.
        rt::check!(cached, V8_Fatal, c"cached");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSReceiverRef {
    pub base: HeapObjectRef,
}

impl JSReceiverRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsJSReceiver(&raw const (*this).base.base), V8_Fatal, c"IsJSReceiver()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyRef {
    pub base: JSReceiverRef,
}

impl JSProxyRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSReceiverRef::ctor(this as *mut JSReceiverRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsJSProxy(&raw const (*this).base.base.base), V8_Fatal, c"IsJSProxy()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectRef {
    pub base: JSReceiverRef,
}

impl JSObjectRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSReceiverRef::ctor(this as *mut JSReceiverRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsJSObject(&raw const (*this).base.base.base), V8_Fatal, c"IsJSObject()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewRef {
    pub base: JSObjectRef,
}

impl JSDataViewRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsJSDataView(&raw const (*this).base.base.base.base), V8_Fatal, c"IsJSDataView()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBoundFunctionRef {
    pub base: JSObjectRef,
}

impl JSBoundFunctionRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSBoundFunction(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsJSBoundFunction()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionRef {
    pub base: JSObjectRef,
}

impl JSFunctionRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsJSFunction(&raw const (*this).base.base.base.base), V8_Fatal, c"IsJSFunction()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithoutPrototypeRef {
    pub base: JSFunctionRef,
}

impl JSFunctionWithoutPrototypeRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSFunctionRef::ctor(this as *mut JSFunctionRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSFunctionWithoutPrototype(&raw const (*this).base.base.base.base.base),
                V8_Fatal,
                c"IsJSFunctionWithoutPrototype()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionWithPrototypeRef {
    pub base: JSFunctionRef,
}

impl JSFunctionWithPrototypeRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSFunctionRef::ctor(this as *mut JSFunctionRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSFunctionWithPrototype(&raw const (*this).base.base.base.base.base),
                V8_Fatal,
                c"IsJSFunctionWithPrototype()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBoilerplateDescriptionRef {
    pub base: HeapObjectRef,
}

impl RegExpBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsRegExpBoilerplateDescription(&raw const (*this).base.base),
                V8_Fatal,
                c"IsRegExpBoilerplateDescription()"
            );
        }
    }
}

/// HeapNumberRef is only created for immutable HeapNumbers and for initialized
/// Double fields of boilerplate objects read via RawInobjectPropertyAt.
/// Mutable HeapNumbers (those owned by in-object or backing store fields with
/// representation type Double) are not exposed to the compiler through
/// HeapNumberRef. Instead, we read their value, and protect that read
/// with a field-constness Dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumberRef {
    pub base: HeapObjectRef,
}

impl HeapNumberRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsHeapNumber(&raw const (*this).base.base), V8_Fatal, c"IsHeapNumber()");
        }
    }
}

/// UninitializedHeapNumberRef is only created for uninitialized Double fields
/// of boilerplate objects read via RawInobjectPropertyAt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHeapNumberRef {
    pub base: HeapObjectRef,
}

impl UninitializedHeapNumberRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsUninitializedHeapNumber(&raw const (*this).base.base),
                V8_Fatal,
                c"IsUninitializedHeapNumber()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandlerRef {
    pub base: HeapObjectRef,
}

impl DataHandlerRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsDataHandler(&raw const (*this).base.base), V8_Fatal, c"IsDataHandler()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCellRef {
    pub base: HeapObjectRef,
}

impl ContextCellRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsContextCell(&raw const (*this).base.base), V8_Fatal, c"IsContextCell()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextRef {
    pub base: HeapObjectRef,
}

impl ContextRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsContext(&raw const (*this).base.base), V8_Fatal, c"IsContext()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextRef {
    pub base: ContextRef,
}

impl NativeContextRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        ContextRef::ctor(this as *mut ContextRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsNativeContext(&raw const (*this).base.base.base), V8_Fatal, c"IsNativeContext()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameRef {
    pub base: HeapObjectRef,
}

impl NameRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsName(&raw const (*this).base.base), V8_Fatal, c"IsName()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayRef {
    pub base: HeapObjectRef,
}

impl DescriptorArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsDescriptorArray(&raw const (*this).base.base), V8_Fatal, c"IsDescriptorArray()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCellRef {
    pub base: HeapObjectRef,
}

impl FeedbackCellRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsFeedbackCell(&raw const (*this).base.base), V8_Fatal, c"IsFeedbackCell()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorRef {
    pub base: HeapObjectRef,
}

impl FeedbackVectorRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsFeedbackVector(&raw const (*this).base.base), V8_Fatal, c"IsFeedbackVector()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfoRef {
    pub base: HeapObjectRef,
}

impl AccessorInfoRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsAccessorInfo(&raw const (*this).base.base), V8_Fatal, c"IsAccessorInfo()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteRef {
    pub base: HeapObjectRef,
}

impl AllocationSiteRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsAllocationSite(&raw const (*this).base.base), V8_Fatal, c"IsAllocationSite()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntRef {
    pub base: HeapObjectRef,
}

impl BigIntRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsBigInt(&raw const (*this).base.base), V8_Fatal, c"IsBigInt()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapRef {
    pub base: HeapObjectRef,
}

impl MapRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsMap(&raw const (*this).base.base), V8_Fatal, c"IsMap()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HolderLookupResult {
    pub lookup: CallOptimization_HolderLookup,
    pub holder: OptionalRef<JSObjectRef>,
}

impl HolderLookupResult {
    #[inline]
    pub unsafe fn new(lookup_: CallOptimization_HolderLookup, holder_: OptionalRef<JSObjectRef>) -> Self {
        Self { lookup: lookup_, holder: holder_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoWithDetails {
    pub address: usize,
    pub signature: *const CFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfoRef {
    pub base: HeapObjectRef,
}

impl FunctionTemplateInfoRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsFunctionTemplateInfo(&raw const (*this).base.base),
                V8_Fatal,
                c"IsFunctionTemplateInfo()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBaseRef {
    pub base: HeapObjectRef,
}

impl FixedArrayBaseRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsFixedArrayBase(&raw const (*this).base.base), V8_Fatal, c"IsFixedArrayBase()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBoilerplateDescriptionRef {
    pub base: HeapObjectRef,
}

impl ArrayBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut ObjectData, p2: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayRef {
    pub base: FixedArrayBaseRef,
}

impl FixedArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayBaseRef::ctor(this as *mut FixedArrayBaseRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsFixedArray(&raw const (*this).base.base.base), V8_Fatal, c"IsFixedArray()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArrayRef {
    pub base: FixedArrayBaseRef,
}

impl FixedDoubleArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayBaseRef::ctor(this as *mut FixedArrayBaseRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsFixedDoubleArray(&raw const (*this).base.base.base),
                V8_Fatal,
                c"IsFixedDoubleArray()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArrayRef {
    pub base: HeapObjectRef,
}

impl WeakHomomorphicFixedArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsWeakHomomorphicFixedArray(&raw const (*this).base.base),
                V8_Fatal,
                c"IsWeakHomomorphicFixedArray()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRef {
    pub base: HeapObjectRef,
}

impl BytecodeArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsBytecodeArray(&raw const (*this).base.base), V8_Fatal, c"IsBytecodeArray()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableRef {
    pub base: HeapObjectRef,
}

impl ScriptContextTableRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsScriptContextTable(&raw const (*this).base.base),
                V8_Fatal,
                c"IsScriptContextTable()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionRef {
    pub base: FixedArrayRef,
}

impl ObjectBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        FixedArrayRef::ctor(this as *mut FixedArrayRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsObjectBoilerplateDescription(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsObjectBoilerplateDescription()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayRef {
    pub base: JSObjectRef,
}

impl JSArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsJSArray(&raw const (*this).base.base.base.base), V8_Fatal, c"IsJSArray()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoRef {
    pub base: HeapObjectRef,
}

impl ScopeInfoRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsScopeInfo(&raw const (*this).base.base), V8_Fatal, c"IsScopeInfo()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoRef {
    pub base: HeapObjectRef,
}

impl SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsSharedFunctionInfo(&raw const (*this).base.base),
                V8_Fatal,
                c"IsSharedFunctionInfo()"
            );
        }
    }

    #[inline]
    pub unsafe fn IsInlineable(this: *const Self, code_kind: CodeKind, broker: *mut JSHeapBroker) -> bool {
        Self::GetInlineability(this, code_kind, broker) == SharedFunctionInfo::kIsInlineable
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringRef {
    pub base: NameRef,
}

impl StringRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        NameRef::ctor(this as *mut NameRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsString(&raw const (*this).base.base.base), V8_Fatal, c"IsString()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolRef {
    pub base: NameRef,
}

impl SymbolRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        NameRef::ctor(this as *mut NameRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsSymbol(&raw const (*this).base.base.base), V8_Fatal, c"IsSymbol()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayRef {
    pub base: JSObjectRef,
}

impl JSTypedArrayRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSTypedArray(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsJSTypedArray()"
            );
        }
    }

    #[inline]
    pub unsafe fn is_off_heap_non_rab_gsab(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        !Self::is_on_heap(this) && !IsRabGsabTypedArrayElementsKind(Self::elements_kind(this, broker))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPrimitiveWrapperRef {
    pub base: JSObjectRef,
}

impl JSPrimitiveWrapperRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSPrimitiveWrapper(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsJSPrimitiveWrapper()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleRef {
    pub base: HeapObjectRef,
}

impl SourceTextModuleRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsSourceTextModule(&raw const (*this).base.base), V8_Fatal, c"IsSourceTextModule()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateObjectDescriptionRef {
    pub base: HeapObjectRef,
}

impl TemplateObjectDescriptionRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsTemplateObjectDescription(&raw const (*this).base.base),
                V8_Fatal,
                c"IsTemplateObjectDescription()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple2Ref {
    pub base: HeapObjectRef,
}

impl Tuple2Ref {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsTuple2(&raw const (*this).base.base), V8_Fatal, c"IsTuple2()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CellRef {
    pub base: HeapObjectRef,
}

impl CellRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsCell(&raw const (*this).base.base), V8_Fatal, c"IsCell()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalObjectRef {
    pub base: JSObjectRef,
}

impl JSGlobalObjectRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSGlobalObject(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsJSGlobalObject()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyRef {
    pub base: JSObjectRef,
}

impl JSGlobalProxyRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        JSObjectRef::ctor(this as *mut JSObjectRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsJSGlobalProxy(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsJSGlobalProxy()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRef {
    pub base: HeapObjectRef,
}

impl CodeRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        HeapObjectRef::ctor(this as *mut HeapObjectRef, data, false);
        if check_type {
            rt::check!(ObjectRef::IsCode(&raw const (*this).base.base), V8_Fatal, c"IsCode()");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringRef {
    pub base: StringRef,
}

impl InternalizedStringRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut ObjectData, check_type: bool) {
        StringRef::ctor(this as *mut StringRef, data, false);
        if check_type {
            rt::check!(
                ObjectRef::IsInternalizedString(&raw const (*this).base.base.base.base),
                V8_Fatal,
                c"IsInternalizedString()"
            );
        }
    }
}

const _: () = assert!(size_of::<AllocationSiteRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSBoundFunctionRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<Tuple2Ref>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<HeapObjectRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<FeedbackVectorRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<AccessorInfoRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<StringRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSPrimitiveWrapperRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ObjectBoilerplateDescriptionRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<InternalizedStringRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSObjectRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<FixedArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSProxyRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<DataHandlerRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSFunctionWithoutPrototypeRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<FixedDoubleArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSDataViewRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<SourceTextModuleRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<RegExpBoilerplateDescriptionRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSGlobalObjectRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSFunctionRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<UninitializedHeapNumberRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSReceiverRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<NameRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<BigIntRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<HeapNumberRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSFunctionWithPrototypeRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSTypedArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ArrayBoilerplateDescriptionRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<CellRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<SharedFunctionInfoRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<PropertyCellRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<JSGlobalProxyRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<MapRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<DescriptorArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ScopeInfoRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<NativeContextRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<BytecodeArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<TemplateObjectDescriptionRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<FixedArrayBaseRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ContextRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ObjectRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<SymbolRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<FunctionTemplateInfoRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<WeakHomomorphicFixedArrayRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ScriptContextTableRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<ContextCellRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<FeedbackCellRef>() == kSystemPointerSize as usize);

const _: () = assert!(size_of::<CodeRef>() == kSystemPointerSize as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneCompactSetTraits_MapRef {
    pub _empty: u8,
}

impl ZoneCompactSetTraits_MapRef {
    #[inline]
    pub unsafe fn HandleToPointer(handle: MapRef) -> *mut ObjectData { ObjectRef::data(&raw const handle.base.base) }

    #[inline]
    pub unsafe fn PointerToHandle(ptr: *mut ObjectData) -> MapRef {
        rt::local!(v_1, MapRef);
        MapRef::ctor(v_1, ptr, true);
        *v_1
    }
}

#[inline]
pub unsafe fn AnyMapIsHeapNumber(maps: *const ZoneCompactSet<MapRef>) -> bool {
    __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_094e0(
        ZoneCompactSet::<MapRef>::begin(maps),
        ZoneCompactSet::<MapRef>::end(maps),
        AnyMapIsHeapNumber_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyMapIsHeapNumber_Lambda {
    pub _empty: u8,
}

impl AnyMapIsHeapNumber_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool { MapRef::IsHeapNumberMap(&raw const map) }
}
