// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/heap-refs.cc, src/compiler/heap-refs.h

use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::kBoundedSizeShift;
use crate::include::v8_maybe::{Just_f64_148, Maybe_f64, Nothing_f64};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string::string;
use crate::src::base::bit_field::{
    BitField_ElementsKind_2_6_u8, BitField_bool_27_1, BitField_i32_29_3, base_BitField_Kind_0_4_7db43,
};
use crate::src::base::hashing::hash_value_i32;
use crate::src::base::hashmap::TemplateHashMapImpl_usize_3d41;
use crate::src::base::logging::{CmpGTImpl_i32_i32, CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::memory::ReadUnalignedValue_usize;
use crate::src::base::strong_alias::{JSDispatchHandle, SafeHeapObjectSize};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::pending_optimization_table::ManualOptimizationTable;
use crate::src::common::globals::{
    LanguageMode, MaybeAssignedFlag, RelaxedLoadTag, ScopeType, VariableMode, concurrency_mode, kAcquireLoad,
    kFunctionLiteralIdTopLevel, kRelaxedLoad, kSystemPointerSize, kTaggedSize, kTaggedSizeLog2,
};
use crate::src::common::scoped_modification::ScopedModification_bool;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, JSHeapBroker_MapUpdaterGuardIfNeeded, JSHeapBroker_kInitialRefsBucketCount_,
    MakeRefAssumeMemoryFence_368b, MakeRefAssumeMemoryFence_4c7c, MakeRefAssumeMemoryFence_BytecodeArray,
    MakeRefAssumeMemoryFence_ClosureFeedbackCellArray_Tagged_ClosureFeedbackCellArray,
    MakeRefAssumeMemoryFence_Context, MakeRefAssumeMemoryFence_DescriptorArray_Tagged_DescriptorArray,
    MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell, MakeRefAssumeMemoryFence_FixedArray_Tagged_FixedArray,
    MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject,
    MakeRefAssumeMemoryFence_InternalizedString_Tagged_InternalizedString, MakeRefAssumeMemoryFence_JSCallable,
    MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction, MakeRefAssumeMemoryFence_JSGlobalObject,
    MakeRefAssumeMemoryFence_JSGlobalProxy, MakeRefAssumeMemoryFence_JSObject, MakeRefAssumeMemoryFence_JSPrototype,
    MakeRefAssumeMemoryFence_Map_Tagged_Map, MakeRefAssumeMemoryFence_Name_Tagged_Name,
    MakeRefAssumeMemoryFence_NativeContext, MakeRefAssumeMemoryFence_Object_Tagged_Object,
    MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo, MakeRefAssumeMemoryFence_ScriptContextTable,
    MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo, MakeRefAssumeMemoryFence_Smi,
    MakeRefAssumeMemoryFence_Union_Smi_AllocationSite, MakeRef_Context_Tagged_Context,
    MakeRef_FeedbackCell_Tagged_FeedbackCell, MakeRef_HeapObject_Tagged_HeapObject, MakeRef_Map,
    MakeRef_Map_Tagged_Map, MakeRef_Object_Tagged_Object, MakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo,
    TraceScope, TryMakeRefFromData_Map, TryMakeRef_7e22, TryMakeRef_Cell_Tagged_Cell, TryMakeRef_Code,
    TryMakeRef_FixedArrayBase, TryMakeRef_FunctionTemplateInfo, TryMakeRef_HeapObject_Tagged_HeapObject,
    TryMakeRef_JSAny, TryMakeRef_JSObject_Tagged_JSObject, TryMakeRef_JSPrototype, TryMakeRef_Map_Tagged_Map,
    TryMakeRef_Number, TryMakeRef_Object, TryMakeRef_Object_Tagged_Object, TryMakeRef_PropertyCell_Tagged_PropertyCell,
    TryMakeRef_String__Tagged_String_, TryMakeRef_Union_TheHole_JSObject, kAssumeMemoryFence, kCrashOnError,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::copies::base::flags::{
    Flags_UsedField_u32, GetOrCreateDataFlags, base_Flags_Flag_u8_4d7a8, base_op_and_Flags_Flag_u8_ref_Flag_d2636,
    op_and_Flags_UsedField_u32_ref_UsedField, op_and_GetOrCreateDataFlags_ref_GetOrCreateDataFlag,
};
use crate::src::copies::base::hashing::hash_combine_usize;
use crate::src::copies::base::logging::{
    CmpEQImpl_BrokerMode_BrokerMode, CmpEQImpl_ObjectDataKind_ObjectDataKind, CmpEQImpl_ee2b, CmpLTImpl_u32_u32,
};
use crate::src::copies::lib::__algorithm::any_of::__Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_094e0;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_4630d;
use crate::src::copies::lib::__optional::optional::{
    optional_DisallowSandboxAccess, optional_Float64, optional_Handle_String_, optional_Tagged_Map,
    optional_Tagged_Object, optional_Tagged_PropertyCell, optional_bool, optional_f64, optional_u16,
};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_065ab,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_187f2,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_52c77,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_564b0,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87038,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_98337,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a53a4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b573e,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_bec36,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c780d,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cab26,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cf692,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d349c,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4, endl_i8_char_traits_i8,
    op_shl_StdoutStream_Brief_0, op_shl_StdoutStream_JSObjectRef_0, op_shl_StdoutStream_MapRef_0,
    op_shl_StdoutStream_ObjectData_ptr_0, op_shl_StdoutStream_Representation_0, op_shl_StdoutStream_StringRef_0,
    op_shl_StdoutStream_Tagged_HeapObject_0, op_shl_StdoutStream_const_i8_ptr_0, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_i8_0, op_shl_StdoutStream_string_0, op_shl_StdoutStream_u32_0, op_shl_StdoutStream_usize_0,
};
use crate::src::copies::lib::unordered_map::unordered_map_FeedbackSource_0edb;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_FunctionTemplateInfo, DirectHandle_JSFunction, DirectHandle_JSGlobalObject, DirectHandle_JSObject,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_String_,
    Handle_AccessorInfo, Handle_AllocationSite, Handle_ArrayBoilerplateDescription, Handle_BigInt,
    Handle_BytecodeArray, Handle_Cell, Handle_Code, Handle_Context, Handle_ContextCell, Handle_DataHandler,
    Handle_DescriptorArray, Handle_FeedbackCell, Handle_FeedbackVector, Handle_FixedArray, Handle_FixedArrayBase,
    Handle_FixedDoubleArray, Handle_FunctionTemplateInfo, Handle_HeapNumber, Handle_HeapObject,
    Handle_InternalizedString, Handle_JSArray, Handle_JSBoundFunction, Handle_JSDataView, Handle_JSFunction,
    Handle_JSFunctionWithPrototype, Handle_JSFunctionWithoutPrototype, Handle_JSGlobalObject, Handle_JSGlobalProxy,
    Handle_JSObject, Handle_JSPrimitiveWrapper, Handle_JSProxy, Handle_JSReceiver, Handle_JSTypedArray, Handle_Map,
    Handle_Name, Handle_NativeContext, Handle_Object, Handle_ObjectBoilerplateDescription, Handle_PropertyCell,
    Handle_RegExpBoilerplateDescription, Handle_ScopeInfo, Handle_ScriptContextTable, Handle_SharedFunctionInfo,
    Handle_SourceTextModule, Handle_String_, Handle_Symbol, Handle_TemplateObjectDescription, Handle_TrustedByteArray,
    Handle_Tuple2, Handle_UninitializedHeapNumber, Handle_WeakHomomorphicFixedArray, UncheckedCast_6b63,
    UncheckedCast_80b9, UncheckedCast_93e0, UncheckedCast_AccessorInfo_Object, UncheckedCast_AllocationSite_Object,
    UncheckedCast_BigInt_Object, UncheckedCast_BytecodeArray_Object, UncheckedCast_Cell_Object,
    UncheckedCast_Code_Object, UncheckedCast_ContextCell_Object, UncheckedCast_Context_Object,
    UncheckedCast_DataHandler_Object, UncheckedCast_DescriptorArray_Object, UncheckedCast_FeedbackCell_Object,
    UncheckedCast_FeedbackVector_Object, UncheckedCast_FixedArrayBase_Object, UncheckedCast_FixedArray_Object,
    UncheckedCast_FixedDoubleArray_Object, UncheckedCast_FunctionTemplateInfo_Object, UncheckedCast_HeapNumber_Object,
    UncheckedCast_HeapObject_Object, UncheckedCast_InternalizedString_Object, UncheckedCast_JSArray_Object,
    UncheckedCast_JSBoundFunction_Object, UncheckedCast_JSDataView_Object,
    UncheckedCast_JSFunctionWithPrototype_Object, UncheckedCast_JSFunction_Object, UncheckedCast_JSGlobalObject_Object,
    UncheckedCast_JSGlobalProxy_Object, UncheckedCast_JSObject_Object, UncheckedCast_JSPrimitiveWrapper_Object,
    UncheckedCast_JSProxy_Object, UncheckedCast_JSReceiver_Object, UncheckedCast_JSTypedArray_Object,
    UncheckedCast_Map_Object, UncheckedCast_Name_Object, UncheckedCast_NativeContext_Object,
    UncheckedCast_PropertyCell_Object, UncheckedCast_ScopeInfo_Object, UncheckedCast_ScriptContextTable_Object,
    UncheckedCast_SharedFunctionInfo_Object, UncheckedCast_SourceTextModule_Object, UncheckedCast_String__Object,
    UncheckedCast_Symbol_Object, UncheckedCast_TemplateObjectDescription_Object, UncheckedCast_Tuple2_Object,
    UncheckedCast_UninitializedHeapNumber_Object, UncheckedCast_WeakHomomorphicFixedArray_Object, UncheckedCast_e032,
    op_shl_Object,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::ic::call_optimization::{CallOptimization, CallOptimization_HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, load_handler_kind};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::numbers::conversions::{TryStringToDouble, TryStringToInt};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_26ba, Cast_9f6d, Cast_Context_Context_Tagged, Cast_Context_Object_Tagged,
    Cast_FeedbackCell_FeedbackCell_Tagged, Cast_FixedArray_FixedArray_Tagged, Cast_Foreign_Object_Tagged,
    Cast_HeapNumber_Object_Tagged, Cast_HeapObject_HeapObject_Handle, Cast_HeapObject_JSPrototype_Tagged,
    Cast_HeapObject_JSReceiver_Tagged, Cast_HeapObject_Object_Handle, Cast_HeapObject_RegExpData_Tagged,
    Cast_JSArray_JSObject_Tagged, Cast_JSFunction_JSFunction_Tagged, Cast_JSFunction_Object_Handle,
    Cast_JSGlobalObject_54d4, Cast_JSGlobalProxy_c5fb, Cast_JSObject_JSObject_Tagged, Cast_Map_Map_Tagged,
    Cast_Map_Object_Handle, Cast_Map_Object_Tagged, Cast_Object_Object_Tagged, Cast_PropertyArray_9e4e,
    Cast_PropertyCell_Object_Handle, Cast_PrototypeInfo_1257, Cast_Smi_MaybeObject_Tagged, Cast_Smi_Object_Tagged,
    Cast_Smi_Union_Smi_Code_Tagged, Cast_ThinString_String__Handle, Cast_Tuple2_Object_Tagged, Cast_c214,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextCell, ContextCell_State, NativeContext};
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
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase_TrustedByteArray_4388};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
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
    IsWithContext, JS_ARRAY_TYPE, JS_DETACHED_TYPED_ARRAY_TYPE, JS_OBJECT_PROTOTYPE_TYPE,
    LAST_PRIMITIVE_HEAP_OBJECT_TYPE, ODDBALL_TYPE,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::lookup::{ConcurrentLookupIterator, concurrent_lookup_iterator_search_cached_property};
use crate::src::objects::map::{Map, Map_Bits2, Map_Bits3};
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Brief, Object};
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
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{String_, ThinString};
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{
    Tagged_BytecodeArray, Tagged_Code, Tagged_Context, Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_HeapNumber,
    Tagged_HeapObject, Tagged_JSTypedArray, Tagged_Map, Tagged_Object, Tagged_String_,
};
use crate::src::objects::tagged_field::TaggedMember_MaybeObject;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::{ZoneVector_CFunctionInfoWithDetails, ZoneVector_Handle_Map, ZoneVector_MapRef};
use std::mem::offset_of;

// There are several kinds of ObjectData values.
//
// kSmi: The underlying V8 object is a Smi and the data is an instance of the
//   base class (ObjectData), i.e. it's basically just the handle.  Because the
//   object is a Smi, it's safe to access the handle in order to extract the
//   number value, and AsSmi() does exactly that.
//
// kBackgroundSerializedHeapObject: The underlying V8 object is a HeapObject
//   and the data is an instance of the corresponding (most-specific) subclass,
//   e.g. JSFunctionData, which provides serialized information about the
//   object. Allows serialization from the background thread.
//
// kUnserializedHeapObject: The underlying V8 object is a HeapObject and the
//   data is an instance of the base class (ObjectData), i.e. it basically
//   carries no information other than the handle.
//
// kNeverSerializedHeapObject: The underlying V8 object is a (potentially
//   mutable) HeapObject and the data is an instance of ObjectData. Its handle
//   must be persistent so that the GC can update it at a safepoint. Via this
//   handle, the object can be accessed concurrently to the main thread.
//
// kUnserializedReadOnlyHeapObject: The underlying V8 object is a read-only
//   HeapObject and the data is an instance of ObjectData. For
//   ReadOnlyHeapObjects, it is OK to access heap even from off-thread, so
//   these objects need not be serialized.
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
    pub object_: Handle_Object,
    pub kind_: ObjectDataKind,
}

impl ObjectData {
    // This constructor is called from CREATE_DATA macro and exists just for
    // signature compatibility with HeapObjectData's constructor. We create
    // ObjectData for Smis and never serialized/unserialized HeapObjects.
    #[inline]
    pub unsafe fn ctor_InstanceType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut Self,
        p3: InstanceType,
        object: Handle_Object,
        kind: ObjectDataKind,
    ) {
        Self::ctor(this, broker, storage, object, kind);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut Self,
        object: Handle_Object,
        kind: ObjectDataKind,
    ) {
        (*this).object_ = object;
        (*this).kind_ = kind;
        // This assignment ensures we don't end up inserting the same object
        // in an endless recursion.
        *storage = this;
        if JSHeapBroker::tracing_enabled(broker) && (*v8_flags.p()).trace_heap_broker_verbose.to_bool() {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_i8_0(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                        op_shl_StdoutStream_Brief_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d349c(
                                        op_shl_StdoutStream_ObjectData_ptr_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_98337(
                                                op_shl_StdoutStream_string_0(t_1.live(), {
                                                    JSHeapBroker::Trace(t_2.p(), broker);
                                                    t_2.live()
                                                }),
                                                c"Creating data ".as_ptr() as *const [i8; 15],
                                            ),
                                            this,
                                        ),
                                        c" for handle ".as_ptr() as *const [i8; 13],
                                    ),
                                    object.base.address(),
                                ),
                                c" (".as_ptr() as *const [i8; 3],
                            ),
                            &Brief::new_1(object.op_deref().base),
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ),
                    b'\n' as i8,
                )
            };
        }
        // It is safe to access read only heap objects and builtins from a
        // background thread. When we read fields of these objects, we may create
        // ObjectData on the background thread.
        // This is safe too since we don't create handles but just get handles from
        // read only root table or builtins table.
        // All other objects need to be canonicalized in a persistent handle scope.
        // See CanonicalPersistentHandle().
        let isolate = JSHeapBroker::isolate(broker);
    }

    #[inline]
    pub unsafe fn object(self) -> Handle_Object { self.object_ }

    #[inline]
    pub unsafe fn kind(self) -> ObjectDataKind { self.kind_ }

    #[inline]
    pub unsafe fn is_smi(self) -> bool { self.kind_ == kSmi }

    #[inline]
    pub unsafe fn should_access_heap(self) -> bool {
        self.kind_ == kUnserializedHeapObject
            || self.kind_ == kNeverSerializedHeapObject
            || self.kind_ == kUnserializedReadOnlyHeapObject
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectData {
    pub object_: Handle_Object,
    pub kind_: ObjectDataKind,
    // This instance type defines HeapObjectData's subclass type and used by
    // ObjectData::IsBlah() predicates. This works since usually we don't expect
    // objects to drastically change their instance types - i.e. JSArray objects
    // should always match IsJSArray(object) predicate even if V8 decides to
    // change the object's instance type "a little bit". Example of an instance
    // type change is JS_TYPED_ARRAY_TYPE -> JS_DETACHED_TYPED_ARRAY_TYPE.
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
    ret: *mut ZoneVector_CFunctionInfoWithDetails,
    function_overloads: Tagged_FixedArray,
    isolate: *mut Isolate,
    zone: *mut Zone,
) {
    let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*function_overloads.op_arrow()).base.base,
    ));
    *ret = ZoneVector_CFunctionInfoWithDetails::new(len as usize, zone);
    for i in 0..len {
        let c_function = Foreign::foreign_address_81(
            Cast_Foreign_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    function_overloads.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ) as *const CFunction;
        *ZoneVector_CFunctionInfoWithDetails::op_index(ret, i as usize) = CFunctionInfoWithDetails {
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
        object: Handle_PropertyCell,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle_HeapObject::new_PropertyCell(object),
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
        let cell =
            Cast_PropertyCell_Object_Handle((*(this as *const ObjectData)).object(), SourceLocation::CurrentIfDebug());
        let property_details = PropertyCell::property_details_AcquireLoadTag(cell.op_arrow().op_arrow(), kAcquireLoad);
        let value = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            broker,
            PropertyCell::value_AcquireLoadTag(cell.op_arrow().op_arrow(), kAcquireLoad),
        );
        if JSHeapBroker::ObjectMayBeUninitialized_DirectHandle_Object(broker, DirectHandle_Object::new_Object(value)) {
            return false;
        }
        let property_details_again =
            PropertyCell::property_details_AcquireLoadTag(cell.op_arrow().op_arrow(), kAcquireLoad);
        if property_details.op_ne(property_details_again) {
            return false;
        }
        if property_details.cell_type() == property_cell_type::kInTransition {
            return false;
        }
        let value_data = JSHeapBroker::TryGetOrCreateData(broker, value, GetOrCreateDataFlags::new());
        if value_data.is_null() {
            return false;
        }
        PropertyCell::CheckDataIsCompatible(property_details, value.op_deref());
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
        object: Handle_JSReceiver,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle_HeapObject::new_JSReceiver(object),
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
        object: Handle_JSObject,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::ctor(
            this as *mut JSReceiverData,
            broker,
            storage,
            instance_type,
            Handle_JSReceiver::new_JSObject(object),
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
        object: Handle_JSProxy,
        kind: ObjectDataKind,
    ) {
        JSReceiverData::ctor(
            this as *mut JSReceiverData,
            broker,
            storage,
            instance_type,
            Handle_JSReceiver::new_JSProxy(object),
            kind,
        );
    }
}

// Separate function for racy HeapNumber value read, so that we can explicitly
// suppress it in TSAN.
pub unsafe fn RacyReadHeapNumberBits(value: Tagged_HeapNumber) -> usize {
    let result = HeapNumber::value_as_bits(value.op_arrow());
    result
}

pub unsafe fn GetOwnFastConstantDataPropertyFromHeap(
    broker: *mut JSHeapBroker,
    holder: JSObjectRef,
    representation: Representation,
    field_index: FieldIndex,
) -> optional_Tagged_Object {
    let mut constant = optional_Tagged_Object::new();
    // This check to ensure the live map is the same as the cached map to
    // to protect us against reads outside the bounds of the heap. This could
    // happen if the Ref was created in a prior GC epoch, and the object
    // shrunk in size. It might end up at the edge of a heap boundary. If
    // we see that the map is the same in this GC epoch, we are safe.
    let map = HeapObject::map_AcquireLoadTag(
        &raw const (*JSObjectRef::object(&raw const holder).op_arrow().op_arrow()).base.base,
        kAcquireLoad,
    );
    if MapRef::object(&HeapObjectRef::map(&raw const holder.base.base, broker))
        .op_deref()
        .base
        .base
        .op_ne_1_usize(map.base.base)
    {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_1, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                    JSHeapBroker::Trace(t_2.p(), broker);
                    t_2.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"Map changed for ".as_ptr() as *const [i8; 17]), holder), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 348), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
        return optional_Tagged_Object::new();
    }
    if field_index.is_inobject() {
        constant = JSObject::RawInobjectPropertyAt(
            JSObjectRef::object(&raw const holder).op_arrow().op_arrow(),
            map,
            field_index,
        );
        if !constant.base.base.base.base.base.has_value() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    rt::temp!(t_4, string);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_3.live(), {
                        JSHeapBroker::Trace(t_4.p(), broker);
                        t_4.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Constant field in ".as_ptr() as *const [i8; 19]), holder), c" is unsafe to read".as_ptr() as *const [i8; 19]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 362), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_Tagged_Object::new();
        }
    } else {
        let raw_properties_or_hash = JSReceiver::raw_properties_or_hash_RelaxedLoadTag(
            JSObjectRef::object(&raw const holder).op_arrow().op_arrow() as *const JSReceiver,
            kRelaxedLoad,
        );
        // Ensure that the object is safe to inspect.
        if JSHeapBroker::ObjectMayBeUninitialized(broker, raw_properties_or_hash.base) {
            return optional_Tagged_Object::new();
        }
        if !IsPropertyArray(raw_properties_or_hash.base) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_5, StdoutStream);
                    rt::temp!(t_6, string);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_065ab(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_5.live(), {
                        JSHeapBroker::Trace(t_6.p(), broker);
                        t_6.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Expected PropertyArray for backing store in ".as_ptr() as *const [i8; 45]), holder), c".".as_ptr() as *const [i8; 2]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 375), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_Tagged_Object::new();
        }
        let properties = Cast_PropertyArray_9e4e(raw_properties_or_hash, SourceLocation::CurrentIfDebug());
        let array_index: i32 = field_index.outobject_array_index();
        if (array_index as u32)
            < *SafeHeapObjectSize::base_value_a903e(&mut PropertyArray::length_AcquireLoadTag(
                properties.op_arrow(),
                kAcquireLoad,
            ))
        {
            optional_Tagged_Object::op_assign_Tagged_Object_0(
                &raw mut constant,
                PropertyArray::get(properties.op_arrow(), array_index),
            );
        } else {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_7, StdoutStream);
                    rt::temp!(t_8, string);
                    StdoutStream::ctor(t_7.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_7.live(), {
                        JSHeapBroker::Trace(t_8.p(), broker);
                        t_8.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Backing store for ".as_ptr() as *const [i8; 19]), holder), c" not long enough.".as_ptr() as *const [i8; 18]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 386), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_Tagged_Object::new();
        }
    }
    // We might read the uninitialized sentinel, if we race with the main
    // thread adding a new property to the object (having set the map, but not
    // yet initialised the property value). Since this is a tight race, it won't
    // happen very often, so we can just abort the load.
    // TODO(leszeks): We could instead sleep/yield and spin the load, since the
    // timing on this is tight enough that we wouldn't delay the compiler thread
    // by much.
    if IsUninitializedHole(*optional_Tagged_Object::value(&raw mut constant))
        || IsUninitializedHeapNumber(*optional_Tagged_Object::value(&raw mut constant))
    {
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_9, StdoutStream);
                rt::temp!(t_10, string);
                StdoutStream::ctor(t_9.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                        op_shl_StdoutStream_i32_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_52c77(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                                                op_shl_StdoutStream_string_0(t_9.live(), {
                                                    JSHeapBroker::Trace(t_10.p(), broker);
                                                    t_10.live()
                                                }),
                                                c"Missing ".as_ptr() as *const [i8; 9],
                                            ),
                                            c"Read uninitialized property.".as_ptr() as *const [i8; 29],
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32],
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            399,
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        return optional_Tagged_Object::new();
    }
    // {constant} needs to pass the gc predicate before we can introspect on it.
    if JSHeapBroker::ObjectMayBeUninitialized(broker, *optional_Tagged_Object::value(&raw mut constant)) {
        return optional_Tagged_Object::new();
    }
    // Ensure that {constant} matches the {representation} we expect for the
    // field.
    if !Object::FitsRepresentation(*optional_Tagged_Object::op_deref(&raw mut constant), representation, false) {
        let repString: *const i8 = if IsSmi_Tagged_Object(*optional_Tagged_Object::op_deref(&raw mut constant)) {
            c"Smi".as_ptr()
        } else {
            (if IsHeapNumber(*optional_Tagged_Object::op_deref(&raw mut constant)) {
                c"HeapNumber".as_ptr() as *const [i8; 11]
            } else {
                c"HeapObject".as_ptr() as *const [i8; 11]
            }) as *const i8
        };
        if JSHeapBroker::tracing_enabled(broker) {
            {
                rt::large_temp!(t_11, StdoutStream);
                rt::temp!(t_12, string);
                StdoutStream::ctor(t_11.p());
                ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_const_i8_ptr_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(op_shl_StdoutStream_Representation_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_11.live(), {
                    JSHeapBroker::Trace(t_12.p(), broker);
                    t_12.live()
                }), c"Missing ".as_ptr() as *const [i8; 9]), c"Mismatched representation for ".as_ptr() as *const [i8; 31]), holder), c". Expected ".as_ptr() as *const [i8; 12]), &raw const representation), c", but object is a ".as_ptr() as *const [i8; 19]), repString), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 415), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
            };
        }
        return optional_Tagged_Object::new();
    }
    constant
}

// Tries to get the property at {dict_index}. If we are within bounds of the
// object, we are guaranteed to see valid heap words even if the data is wrong.
pub unsafe fn GetOwnDictionaryPropertyFromHeap(
    broker: *mut JSHeapBroker,
    receiver: DirectHandle_JSObject,
    dict_index: InternalIndex,
) -> OptionalObjectRef {
    let mut constant = Handle_Object::new();
    // DictionaryPropertyAt will check that we are within the bounds of the
    // object.
    let mut maybe_constant =
        JSObject::DictionaryPropertyAt(receiver, dict_index, Isolate::heap(JSHeapBroker::isolate(broker)));
    if !maybe_constant.to_bool() {
        return OptionalObjectRef::new();
    }
    constant = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
        broker,
        *optional_Tagged_Object::value(&raw mut maybe_constant),
    );
    TryMakeRef_Object(broker, constant, GetOrCreateDataFlags::new())
}

// Separate function for racy JSTypedArray length read, so that we can
// explicitly suppress it in TSAN.
pub unsafe fn RacyReadJSTypedArrayLength(object: Tagged_JSTypedArray) -> usize {
    let field_address: usize = HeapObject::address(&raw const (*object.op_arrow()).base.base.base.base.base)
        .wrapping_add(offset_of!(JSArrayBufferView, raw_byte_length_));
    let raw_value = ReadUnalignedValue_usize(field_address);
    let result: usize = raw_value.wrapping_shr(kBoundedSizeShift as u32);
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
        object: Handle_JSTypedArray,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSTypedArray(object),
            kind,
        );
        let length = RacyReadJSTypedArrayLength(object.op_deref());
        if JSArrayBuffer::was_detached_AcquireLoadTag(
            JSArrayBufferView::buffer(object.op_arrow().op_arrow() as *const JSArrayBufferView).op_arrow(),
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
        object: Handle_JSDataView,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSDataView(object),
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
        object: Handle_JSPrimitiveWrapper,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSPrimitiveWrapper(object),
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
        object: Handle_JSBoundFunction,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSBoundFunction(object),
            kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionData {
    pub base: JSObjectData,
    // Only used while this data is queued for caching, see
    // JSHeapBroker::DrainJSFunctionCacheWorklist.
    pub next_in_cache_worklist_: *mut JSFunctionData,
    pub used_fields_: Flags_UsedField_u32,
    pub prototype_or_initial_map_: *mut ObjectData,
    pub has_initial_map_: bool,
    pub has_instance_prototype_: bool,
    pub PrototypeRequiresRuntimeLookup_: bool,
    pub context_: *mut ObjectData,
    pub initial_map_: *mut MapData,
    pub instance_prototype_: *mut ObjectData,
    pub shared_: *mut ObjectData,
    pub feedback_cell_: *mut ObjectData,
    pub initial_map_instance_size_with_min_slack_: i32,
}

impl JSFunctionData {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle_JSFunction,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSFunction(object),
            kind,
        );
        (*this).next_in_cache_worklist_ = std::ptr::null_mut::<Self>();
        (*this).used_fields_ = Flags_UsedField_u32::new();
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

// Track serialized fields that are actually used, in order to relax
// ConsistentJSFunctionView dependency validation as much as possible.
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
        op_and_Flags_UsedField_u32_ref_UsedField((*this).used_fields_, used_field).to_u32() != 0
    }

    #[inline]
    pub unsafe fn set_used_field(this: *mut Self, used_field: JSFunctionData_UsedField) {
        Flags_UsedField_u32::op_or_assign(&raw mut (*this).used_fields_, used_field);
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
        object: Handle_JSFunction,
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
        object: Handle_JSFunction,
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
        object: Handle_BigInt,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle_HeapObject::new_BigInt(object),
            kind,
        );
        (*this).as_uint64_ = BigInt::AsUint64(object.op_arrow().op_arrow(), std::ptr::null_mut::<bool>());
        (*this).as_int64_ = BigInt::AsInt64(object.op_arrow().op_arrow(), &raw mut (*this).lossless_);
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
    let mut maps = ZoneVector_Handle_Map::new(JSHeapBroker::zone(broker));
    ZoneVector_Handle_Map::push_back(&raw mut maps, &mut MapRef::object(&raw const map));
    {
        rt::large_temp!(t_1, __Cr_function_fn_4630d);
        TransitionsAccessor::TraverseTransitionTree(
            &mut TransitionsAccessor::new(
                JSHeapBroker::isolate(broker),
                MapRef::object(&raw const map).op_deref(),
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
    let mut mumd_scope = rt::room!(JSHeapBroker_MapUpdaterGuardIfNeeded);
    JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(&raw mut mumd_scope, broker);
    let _mumd_scope = rt::guard(&raw mut mumd_scope);
    let mut slack: i32 = i32::MAX;
    for at_1 in rt::each(ZoneVector_Handle_Map::begin(&raw mut maps), ZoneVector_Handle_Map::end(&raw mut maps)) {
        let m = DirectHandle_Map::new_Map(*at_1);
        slack = slack.min(Map::UnusedPropertyFields(m.op_arrow().op_arrow().op_arrow()));
    }
    Map::InstanceSizeFromSlack(MapRef::object(&raw const map).op_arrow().op_arrow(), slack)
}

pub const InstanceSizeWithMinSlack_kConcurrentAccess: bool = true;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceSizeWithMinSlack_Lambda {
    pub maps: *mut ZoneVector_Handle_Map,
    pub broker: *mut *mut JSHeapBroker,
}

impl InstanceSizeWithMinSlack_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, m: Tagged_Map) {
        ZoneVector_Handle_Map::push_back(
            (*this).maps,
            &mut JSHeapBroker::CanonicalPersistentHandle_Map(*(*this).broker, m),
        );
    }
}

impl JSFunctionData {
    // IMPORTANT: Keep this sync'd with JSFunctionData::IsConsistentWithHeapState.
    // IMPORTANT: This runs deferred (see
    // JSHeapBroker::DrainJSFunctionCacheWorklist) and must therefore not read
    // cached fields of another JSFunctionData, which may not be cached yet; the
    // DCHECKs in the accessors guard against that. Reading ObjectData kinds and
    // MapData is fine, both are complete once their constructor has run.
    pub unsafe fn Cache(this: *mut Self, broker: *mut JSHeapBroker) {
        let _tracer = rt::scoped(TraceScope::new_ObjectData_ptr(
            broker,
            this as *mut ObjectData,
            c"JSFunctionData::Cache".as_ptr(),
        ));
        let function = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
            (*(this as *const ObjectData)).object(),
            SourceLocation::CurrentIfDebug(),
        ));
        // `context` can be updated in-place with a newly allocated Context by
        // `Compiler::GetFunctionFromEval` using `kReleaseStore`, so it needs
        // `kAcquireLoad` to synchronize with the new Context's initialization.
        let context = MakeRefAssumeMemoryFence_Context(
            broker,
            JSFunction::context_AcquireLoadTag(function.op_arrow().op_arrow().op_arrow(), kAcquireLoad),
        );
        (*this).context_ = ObjectRef::data(&raw const context.base.base);
        let shared = MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo(
            broker,
            JSFunction::shared_RelaxedLoadTag(function.op_arrow().op_arrow().op_arrow(), kRelaxedLoad),
        );
        (*this).shared_ = ObjectRef::data(&raw const shared.base.base);
        if JSFunction::has_prototype_slot(function.op_arrow().op_arrow().op_arrow()) {
            (*this).prototype_or_initial_map_ = JSHeapBroker::GetOrCreateData_eb42(
                broker,
                JSFunction::prototype_or_initial_map(function.op_arrow().op_arrow().op_arrow(), kAcquireLoad),
                GetOrCreateDataFlags::new_GetOrCreateDataFlag(kAssumeMemoryFence),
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
                    let tuple = Cast_Tuple2_Object_Tagged(
                        (*proto_or_map).object().op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    proto_or_map = JSHeapBroker::GetOrCreateData_Object(
                        broker,
                        Tuple2::value1_AcquireLoadTag(tuple.op_arrow(), kAcquireLoad),
                        GetOrCreateDataFlags::new_GetOrCreateDataFlag(kAssumeMemoryFence),
                    );
                }
                (*this).has_initial_map_ = ObjectData::IsMap(proto_or_map);
                if (*this).has_initial_map_ {
                    (*this).initial_map_ = ObjectData::AsMap(proto_or_map);
                    let initial_map_ref: MapRef =
                        TryMakeRefFromData_Map(broker, (*this).initial_map_ as *mut ObjectData).value();
                    if MapRef::IsInobjectSlackTrackingInProgress(&raw const initial_map_ref) {
                        (*this).initial_map_instance_size_with_min_slack_ =
                            InstanceSizeWithMinSlack(broker, initial_map_ref);
                    } else {
                        (*this).initial_map_instance_size_with_min_slack_ =
                            MapRef::instance_size(&raw const initial_map_ref);
                    }
                    let _cmp = CmpGTImpl_i32_i32((*this).initial_map_instance_size_with_min_slack_, 0);
                    rt::check!(_cmp, V8_Fatal, c"initial_map_instance_size_with_min_slack_ > 0");
                    (*this).instance_prototype_ = ObjectRef::data(&MakeRefAssumeMemoryFence_JSPrototype(
                        broker,
                        Map::prototype(
                            Cast_Map_Object_Handle(
                                (*((*this).initial_map_ as *const ObjectData)).object(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .op_arrow(),
                        ),
                    ));
                } else {
                    (*this).instance_prototype_ = proto_or_map;
                }
            }
        }
        (*this).PrototypeRequiresRuntimeLookup_ =
            JSFunction::PrototypeRequiresRuntimeLookup(function.op_arrow().op_arrow().op_arrow());
        let feedback_cell = MakeRefAssumeMemoryFence_FeedbackCell_Tagged_FeedbackCell(
            broker,
            JSFunction::raw_feedback_cell_AcquireLoadTag(function.op_arrow().op_arrow().op_arrow(), kAcquireLoad),
        );
        (*this).feedback_cell_ = ObjectRef::data(&raw const feedback_cell.base.base);
    }

    // IMPORTANT: Keep this sync'd with JSFunctionData::Cache.
    pub unsafe fn IsConsistentWithHeapState(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let f = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
            (*(this as *const ObjectData)).object(),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*(*this).context_)
            .object()
            .op_deref()
            .base
            .op_ne_1_usize(JSFunction::context(f.op_arrow().op_arrow().op_arrow()).base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c780d(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::context".as_ptr() as *const [i8; 20]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 828), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        let _cmp = CmpEQImpl_ee2b(
            (*(*this).shared_).object().op_deref(),
            JSFunction::shared(f.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"*shared_->object() == f->shared()");
        if JSFunction::has_prototype_slot(f.op_arrow().op_arrow().op_arrow()) {
            if Self::has_used_field(this, Self::kPrototypeOrInitialMap)
                && (*(*this).prototype_or_initial_map_).object().op_deref().base.op_ne_1_usize(
                    JSFunction::prototype_or_initial_map(f.op_arrow().op_arrow().op_arrow(), kAcquireLoad).base.base,
                )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_3, StdoutStream);
                        rt::temp!(t_4, string);
                        StdoutStream::ctor(t_3.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_bec36(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_3.live(), {
                            JSHeapBroker::Trace(t_4.p(), broker);
                            t_4.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::prototype_or_initial_map".as_ptr() as *const [i8; 37]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 838), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
            if Self::has_used_field(this, Self::kHasInitialMap)
                && (*this).has_initial_map_ != JSFunction::has_initial_map(f.op_arrow().op_arrow().op_arrow())
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_5, StdoutStream);
                        rt::temp!(t_6, string);
                        StdoutStream::ctor(t_5.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cf692(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_5.live(), {
                            JSHeapBroker::Trace(t_6.p(), broker);
                            t_6.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::has_initial_map".as_ptr() as *const [i8; 28]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 843), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
            if Self::has_used_field(this, Self::kHasInstancePrototype)
                && (*this).has_instance_prototype_
                    != JSFunction::has_instance_prototype(f.op_arrow().op_arrow().op_arrow())
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_7, StdoutStream);
                        rt::temp!(t_8, string);
                        StdoutStream::ctor(t_7.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87038(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_7.live(), {
                            JSHeapBroker::Trace(t_8.p(), broker);
                            t_8.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::has_instance_prototype".as_ptr() as *const [i8; 35]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 848), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
        }
        if Self::has_initial_map(this) {
            if Self::has_used_field(this, Self::kInitialMap)
                && (*((*this).initial_map_ as *const ObjectData))
                    .object()
                    .op_deref()
                    .base
                    .op_ne_1_usize(JSFunction::initial_map(f.op_arrow().op_arrow().op_arrow()).base.base)
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_9, StdoutStream);
                        rt::temp!(t_10, string);
                        StdoutStream::ctor(t_9.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_9.live(), {
                            JSHeapBroker::Trace(t_10.p(), broker);
                            t_10.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::initial_map".as_ptr() as *const [i8; 24]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 859), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
            if Self::has_used_field(this, Self::kInitialMapInstanceSizeWithMinSlack)
                && (*this).initial_map_instance_size_with_min_slack_
                    != JSFunction::ComputeInstanceSizeWithMinSlack(
                        f.op_arrow().op_arrow().op_arrow(),
                        JSHeapBroker::isolate(broker),
                    )
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_11, StdoutStream);
                        rt::temp!(t_12, string);
                        StdoutStream::ctor(t_11.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_ef8c4(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_11.live(), {
                            JSHeapBroker::Trace(t_12.p(), broker);
                            t_12.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::ComputeInstanceSizeWithMinSlack".as_ptr() as *const [i8; 44]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 866), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
        }
        if (*this).has_instance_prototype_ {
            if Self::has_used_field(this, Self::kInstancePrototype)
                && (*(*this).instance_prototype_)
                    .object()
                    .op_deref()
                    .base
                    .op_ne_1_usize(JSFunction::instance_prototype(f.op_arrow().op_arrow().op_arrow()).base.base)
            {
                if JSHeapBroker::tracing_enabled(broker) {
                    {
                        rt::large_temp!(t_13, StdoutStream);
                        rt::temp!(t_14, string);
                        StdoutStream::ctor(t_13.p());
                        ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b286a(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_13.live(), {
                            JSHeapBroker::Trace(t_14.p(), broker);
                            t_14.live()
                        }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::instance_prototype".as_ptr() as *const [i8; 31]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 876), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                return false;
            }
        }
        if Self::has_used_field(this, Self::kPrototypeRequiresRuntimeLookup)
            && (*this).PrototypeRequiresRuntimeLookup_
                != JSFunction::PrototypeRequiresRuntimeLookup(f.op_arrow().op_arrow().op_arrow())
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_15, StdoutStream);
                    rt::temp!(t_16, string);
                    StdoutStream::ctor(t_15.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_15.live(), {
                        JSHeapBroker::Trace(t_16.p(), broker);
                        t_16.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::PrototypeRequiresRuntimeLookup".as_ptr() as *const [i8; 43]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 885), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        if Self::has_used_field(this, Self::kFeedbackCell)
            && (*(*this).feedback_cell_)
                .object()
                .op_deref()
                .base
                .op_ne_1_usize(JSFunction::raw_feedback_cell(f.op_arrow().op_arrow().op_arrow()).base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_17, StdoutStream);
                    rt::temp!(t_18, string);
                    StdoutStream::ctor(t_17.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_17.live(), {
                        JSHeapBroker::Trace(t_18.p(), broker);
                        t_18.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSFunction::raw_feedback_cell".as_ptr() as *const [i8; 30]), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 891), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return false;
        }
        true
    }
}

impl JSFunctionRef {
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
        object: Handle_HeapObject,
        kind: ObjectDataKind,
    ) {
        ObjectData::ctor(this as *mut ObjectData, broker, storage, Handle_Object::new_HeapObject(object), kind);
        (*this).data_instance_type_ = instance_type;
        (*this).map_ = std::ptr::null_mut::<ObjectData>();
        // At this point, this object may already be in the RefsMap. GetOrCreateData
        // will lookup objects in there. If (e.g. due to in-sandbox corruption) the
        // object graph is such that we end up retrieving ourselves from the RefsMap
        // in the recursive GetOrCreateData call, then we'll see uninitialized data
        // for the map_ field. To avoid this, initialize it to nullptr first.
        (*this).map_ = JSHeapBroker::GetOrCreateData_Map(
            broker,
            HeapObject::map_AcquireLoadTag(object.op_arrow().op_arrow(), kAcquireLoad),
            GetOrCreateDataFlags::new_GetOrCreateDataFlag(kAssumeMemoryFence),
        );
        rt::check!(
            JSHeapBroker::mode(broker) as i32 != JSHeapBroker::kSerialized as i32
                || kind == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn ctor_MapRef(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle_HeapObject,
        map: MapRef,
        kind: ObjectDataKind,
    ) {
        ObjectData::ctor(this as *mut ObjectData, broker, storage, Handle_Object::new_HeapObject(object), kind);
        (*this).data_instance_type_ = instance_type;
        (*this).map_ = ObjectRef::data(&raw const map.base.base);
        rt::check!(
            JSHeapBroker::mode(broker) as i32 != JSHeapBroker::kSerialized as i32
                || kind == kBackgroundSerializedHeapObject,
            V8_Fatal,
            c"broker->mode() == JSHeapBroker::kSerialized implies kind == kBackgroundSerializedHeapObject"
        );
    }

    pub unsafe fn TryGetBooleanValue(this: *const Self, broker: *mut JSHeapBroker) -> optional_bool {
        // Keep in sync with Object::BooleanValue.
        let result = Self::TryGetBooleanValueImpl(this, broker);
        result
    }

    pub unsafe fn TryGetBooleanValueImpl(this: *const Self, broker: *mut JSHeapBroker) -> optional_bool {
        let o: Tagged_Object = (*(this as *const ObjectData)).object().op_deref();
        let t = Self::GetMapInstanceType(this);
        if IsTrue(o) {
            return optional_bool::new_bool_0(true);
        } else if IsFalse(o) {
            return optional_bool::new_bool_0(false);
        } else if IsNullOrUndefined(o) {
            return optional_bool::new_bool_0(false);
        } else if {
            let mut t_1 = rt::room!(MapRef);
            MapRef::ctor(&raw mut t_1, Self::map(this), true);
            MapRef::is_undetectable(&raw mut t_1)
        } {
            return optional_bool::new_bool_0(false);
        } else if IsString_InstanceType(t) {
            // TODO(jgruber): Implement in possible cases.
            return optional_bool::new();
        } else if IsHeapNumber_InstanceType(t) {
            return optional_bool::new();
        } else if IsBigInt_InstanceType(t) {
            return optional_bool::new();
        }
        optional_bool::new_bool_0(true)
    }

    pub unsafe fn GetMapInstanceType(this: *const Self) -> InstanceType {
        let map_data = Self::map(this);
        if (*map_data).should_access_heap() {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_ObjectDataKind_ObjectDataKind((*map_data).kind(), kUnserializedReadOnlyHeapObject);
            rt::check!(_cmp, V8_Fatal, c"map_data->kind() == kUnserializedReadOnlyHeapObject");
            return Map::instance_type(
                Cast_Map_Object_Handle((*map_data).object(), SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            );
        }
        if this as *const ObjectData == map_data as *const ObjectData {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(
                IsMap_InstanceType((*this).data_instance_type_),
                V8_Fatal,
                c"InstanceTypeChecker::IsMap(data_instance_type_)"
            );
            let _cmp = CmpEQImpl_ObjectDataKind_ObjectDataKind(
                (*(this as *const ObjectData)).kind(),
                kBackgroundSerializedHeapObject,
            );
            rt::check!(_cmp, V8_Fatal, c"kind() == kBackgroundSerializedHeapObject");
            return MapData::instance_type(this as *const MapData);
        }
        MapData::instance_type(ObjectData::AsMap(map_data))
    }
}

pub unsafe fn IsReadOnlyLengthDescriptor(broker: *mut JSHeapBroker, jsarray_map: MapRef) -> bool {
    let descriptors = MapRef::instance_descriptors(&raw const jsarray_map, broker);
    let offset = InternalIndex::new(0);
    DescriptorArrayRef::GetPropertyDetails(&raw const descriptors, offset).IsReadOnly()
}

// Important: this predicate does not check Protectors::IsNoElementsIntact. The
// compiler checks protectors through the compilation dependency mechanism; it
// doesn't make sense to do that here as part of every MapData construction.
// Callers *must* take care to take the correct dependency themselves.
pub unsafe fn SupportsFastArrayIteration(broker: *mut JSHeapBroker, map: MapRef) -> bool {
    if MapRef::instance_type(&raw const map) != JS_ARRAY_TYPE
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
        object: Handle_Map,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle_HeapObject::new_Map(object),
            kind,
        );
        (*this).bit_field2_ = Map_Bits2::new();
        (*this).bit_field3_ = Map_Bits3::new();
        // This lock ensure that MapData can always be background-serialized, i.e.
        // while the lock is held the Map object may not be modified (except in
        // benign ways).
        // TODO(jgruber): Consider removing this lock by being smrt.
        let mut mumd_scope = rt::room!(JSHeapBroker_MapUpdaterGuardIfNeeded);
        JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(&raw mut mumd_scope, broker);
        let _mumd_scope = rt::guard(&raw mut mumd_scope);
        // When background serializing the map, we can perform a lite serialization
        // since the MapRef will read some of the Map's fields directly.
        (*this).instance_type_ = Map::instance_type(object.op_arrow().op_arrow());
        (*this).instance_size_ = Map::instance_size(object.op_arrow().op_arrow());
        (*this).inobject_properties_start_or_constructor_function_index_ =
            Map::inobject_properties_start_or_constructor_function_index(object.op_arrow().op_arrow());
        (*this).bit_field2_ = Map::bit_field2(object.op_arrow().op_arrow());
        // Both bit_field3 (and below bit_field) are special fields: Even though most
        // of the individual bits inside of the bitfield could be read / written
        // non-atomically, the bitfield itself has to use atomic relaxed accessors
        // since some fields since can be modified in live objects.
        // TODO(solanes, v8:7790): Assess if adding the exclusive lock in more places
        // (e.g for set_has_non_instance_prototype) makes sense. Pros: these fields
        // can use the non-atomic accessors. Cons: We would be acquiring an exclusive
        // lock in more places.
        (*this).bit_field3_ = Map::relaxed_bit_field3(object.op_arrow().op_arrow());
        (*this).is_abandoned_prototype_map_ = Map::is_abandoned_prototype_map(object.op_arrow().op_arrow());
        if IsJSObject_InstanceType((*this).instance_type_) {
            (*this).unused_property_fields_ = Map::UnusedPropertyFields(object.op_arrow().op_arrow());
            (*this).in_object_properties_ = (*this)
                .instance_size_
                .wrapping_shr(kTaggedSizeLog2 as u32)
                .wrapping_sub((*this).inobject_properties_start_or_constructor_function_index_ as i32);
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
        object: Handle_FixedArrayBase,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle_HeapObject::new_FixedArrayBase(object),
            kind,
        );
        (*this).length_ = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length_AcquireLoadTag(
            object.op_arrow().op_arrow(),
            kAcquireLoad,
        ));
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
        object: Handle_FixedArray,
        kind: ObjectDataKind,
    ) {
        FixedArrayBaseData::ctor(
            this as *mut FixedArrayBaseData,
            broker,
            storage,
            instance_type,
            Handle_FixedArrayBase::new_FixedArray(object),
            kind,
        );
    }
}

// Only used in JSNativeContextSpecialization.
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
        object: Handle_ScriptContextTable,
        kind: ObjectDataKind,
    ) {
        HeapObjectData::ctor(
            this as *mut HeapObjectData,
            broker,
            storage,
            instance_type,
            Handle_HeapObject::new_ScriptContextTable(object),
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
        object: Handle_JSArray,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSArray(object),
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
        object: Handle_JSGlobalObject,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSGlobalObject(object),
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
        object: Handle_JSGlobalProxy,
        kind: ObjectDataKind,
    ) {
        JSObjectData::ctor(
            this as *mut JSObjectData,
            broker,
            storage,
            instance_type,
            Handle_JSObject::new_JSGlobalProxy(object),
            kind,
        );
    }
}

impl ObjectData {
    pub unsafe fn IsAccessorInfo(this: *const Self) -> bool {
        if (*this).should_access_heap() {
            return IsAccessorInfo((*this).object().op_deref());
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
            return IsAllocationSite((*this).object().op_deref());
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
            return IsArrayBoilerplateDescription((*this).object().op_deref());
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
            return IsBigInt((*this).object().op_deref());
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
            return IsBytecodeArray((*this).object().op_deref());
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
            return IsCell((*this).object().op_deref());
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
            return IsCode((*this).object().op_deref());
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
            return IsContext((*this).object().op_deref());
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
            return IsContextCell((*this).object().op_deref());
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
            return IsDataHandler((*this).object().op_deref());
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
            return IsDescriptorArray((*this).object().op_deref());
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
            return IsFeedbackCell((*this).object().op_deref());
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
            return IsFeedbackVector((*this).object().op_deref());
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
            return IsFixedArray((*this).object().op_deref());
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
            return IsFixedArrayBase((*this).object().op_deref());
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
            return IsFixedDoubleArray((*this).object().op_deref());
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
            return IsFunctionTemplateInfo((*this).object().op_deref());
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
            return IsHeapNumber((*this).object().op_deref());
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
            return IsHeapObject((*this).object().op_deref());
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
            return IsInternalizedString((*this).object().op_deref());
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
            return IsJSArray((*this).object().op_deref());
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
            return IsJSBoundFunction((*this).object().op_deref());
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
            return IsJSDataView((*this).object().op_deref());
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
            return IsJSFunction((*this).object().op_deref());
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
            return IsJSFunctionWithPrototype((*this).object().op_deref());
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
            return IsJSFunctionWithoutPrototype((*this).object().op_deref());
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
            return IsJSGlobalObject((*this).object().op_deref());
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
            return IsJSGlobalProxy((*this).object().op_deref());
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
            return IsJSObject((*this).object().op_deref());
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
            return IsJSPrimitiveWrapper((*this).object().op_deref());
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
            return IsJSProxy((*this).object().op_deref());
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
            return IsJSReceiver((*this).object().op_deref());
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
            return IsJSTypedArray((*this).object().op_deref());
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
            return IsMap((*this).object().op_deref());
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
            return IsName((*this).object().op_deref());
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
            return IsNativeContext((*this).object().op_deref());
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
            return IsObjectBoilerplateDescription((*this).object().op_deref());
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
            return IsPropertyCell((*this).object().op_deref());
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
            return IsRegExpBoilerplateDescription((*this).object().op_deref());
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
            return IsScopeInfo((*this).object().op_deref());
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
            return IsScriptContextTable((*this).object().op_deref());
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
            return IsSharedFunctionInfo((*this).object().op_deref());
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
            return IsSourceTextModule((*this).object().op_deref());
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
            return IsString((*this).object().op_deref());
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
            return IsSymbol((*this).object().op_deref());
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
            return IsTemplateObjectDescription((*this).object().op_deref());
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
            return IsTuple2((*this).object().op_deref());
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
            return IsUninitializedHeapNumber((*this).object().op_deref());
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
            return IsWeakHomomorphicFixedArray((*this).object().op_deref());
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
    pub unsafe fn previous(this: *const Self, broker: *mut JSHeapBroker, depth: *mut usize) -> Self {
        if *depth == 0 {
            return *this;
        }
        let mut current: Tagged_Context = Self::object(this).op_deref();
        while *depth != 0 && IsContext(Context::unchecked_previous(current.op_arrow())) {
            current = Cast_Context_Object_Tagged(
                Context::unchecked_previous(current.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            *depth = (*depth).wrapping_sub(1);
        }
        // The `previous` field is immutable after initialization and the
        // context itself is read through an atomic load.
        MakeRefAssumeMemoryFence_Context(broker, current)
    }

    pub unsafe fn get(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> OptionalObjectRef {
        let _cmp = CmpLEImpl_i32_i32(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 <= index");
        // Length is immutable after initialization.
        if index >= Context::length_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), kRelaxedLoad) {
            return OptionalObjectRef::new();
        }
        TryMakeRef_Object_Tagged_Object(
            broker,
            Context::get_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), index, kRelaxedLoad),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl JSHeapBroker {
    pub unsafe fn InitializeAndStartSerializing(this: *mut Self, target_native_context: DirectHandle_NativeContext) {
        let _tracer = rt::scoped(TraceScope::new(this, c"JSHeapBroker::InitializeAndStartSerializing".as_ptr()));
        let _cmp = CmpEQImpl_BrokerMode_BrokerMode((*this).mode_, Self::kDisabled);
        rt::check!(_cmp, V8_Fatal, c"mode_ == kDisabled");
        (*this).mode_ = Self::kSerializing;
        // Throw away the dummy data that we created while disabled.
        unordered_map_FeedbackSource_0edb::clear(&raw mut (*this).feedback_.base);
        TemplateHashMapImpl_usize_3d41::Clear((*this).refs_ as *mut TemplateHashMapImpl_usize_3d41);
        (*this).refs_ = Zone::New_RefsMap_u32_ref_f233(
            Self::zone(this),
            JSHeapBroker_kInitialRefsBucketCount_.p(),
            &mut rt::zeroed!(AddressMatcher),
            &mut Self::zone(this),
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
    pub unsafe fn TryGetOrCreateData(
        this: *mut Self,
        mut object: Handle_Object,
        flags: GetOrCreateDataFlags,
    ) -> *mut ObjectData {
        let mut entry = RefsMap::Lookup((*this).refs_, &object.base.address());
        if !entry.is_null() {
            return (*entry).value;
        }
        if Self::mode(this) as i32 == Self::kDisabled as i32 {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            return Zone::New_ObjectData_f190(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut object,
                &mut if IsSmi_Tagged_Object(object.op_deref()) { kSmi } else { kUnserializedHeapObject },
            );
        }
        rt::check!(
            Self::mode(this) as i32 == Self::kSerializing as i32 || Self::mode(this) as i32 == Self::kSerialized as i32,
            V8_Fatal,
            c"mode() == JSHeapBroker::kSerializing || mode() == JSHeapBroker::kSerialized"
        );
        if IsSmi_Tagged_Object(object.op_deref()) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            return Zone::New_ObjectData_f190(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut object,
                &mut kSmi,
            );
        }
        let mut heap_object = Cast_HeapObject_Object_Handle(object, SourceLocation::CurrentIfDebug());
        let crash_on_error: bool =
            op_and_GetOrCreateDataFlags_ref_GetOrCreateDataFlag(flags, kCrashOnError).to_u32() != 0;
        if op_and_GetOrCreateDataFlags_ref_GetOrCreateDataFlag(flags, kAssumeMemoryFence).to_u32() == 0
            && Self::ObjectMayBeUninitialized_DirectHandle_Object(
                this,
                DirectHandle_Object::new_HeapObject(heap_object),
            )
        {
            if Self::tracing_enabled(this) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_Tagged_HeapObject_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_52c77(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        Self::Trace(t_2.p(), this);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Object may be uninitialized ".as_ptr() as *const [i8; 29]), heap_object.op_deref()), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1235), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            rt::check!(!crash_on_error, V8_Fatal, c"Ref construction failed");
            return std::ptr::null_mut::<ObjectData>();
        }
        if ReadOnlyHeap::SandboxSafeContains(heap_object.op_deref()) {
            entry = RefsMap::InsertNew((*this).refs_, &heap_object.base.address());
            return Zone::New_ObjectData_2968(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut heap_object,
                &mut kUnserializedReadOnlyHeapObject,
            );
        }
        let mut object_data = std::ptr::null_mut::<ObjectData>();
        let mut instance_type = Map::instance_type(HeapObject::map(heap_object.op_arrow().op_arrow()).op_arrow());
        if IsJSArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSArrayData_7248(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSArray::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSBoundFunction_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_3eae(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSBoundFunction_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSBoundFunction::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSDataView_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSDataViewData_6f27(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSDataView_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSDataView::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSFunction_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSFunctionData_cdbf(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSFunction_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSFunction::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSFunctionWithoutPrototype_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ba2e(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_93e0(object),
                &mut ObjectDataKindFor(ref_traits_JSFunctionWithoutPrototype::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSFunctionWithPrototype_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_d323(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSFunctionWithPrototype_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSFunctionWithPrototype::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSGlobalObject_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ac47(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSGlobalObject_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSGlobalObject::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSGlobalProxy_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_edcc(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSGlobalProxy_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSGlobalProxy::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSTypedArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSTypedArrayData_ff66(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSTypedArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSTypedArray::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSPrimitiveWrapper_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_f918(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSPrimitiveWrapper_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSPrimitiveWrapper::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsNativeContext_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_6075(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_NativeContext_Object(object),
                &mut ObjectDataKindFor(ref_traits_NativeContext::ref_serialization_kind),
            );
        } else if IsObjectBoilerplateDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_acb5(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_80b9(object),
                &mut ObjectDataKindFor(ref_traits_ObjectBoilerplateDescription::ref_serialization_kind),
            );
        } else if IsScriptContextTable_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_1c1e(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_ScriptContextTable_Object(object),
                &mut ObjectDataKindFor(ref_traits_ScriptContextTable::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsInternalizedString_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_7c53(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_InternalizedString_Object(object),
                &mut ObjectDataKindFor(ref_traits_InternalizedString::ref_serialization_kind),
            );
        } else if IsFixedArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_FixedArrayData_dbc7(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_FixedArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_FixedArray::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsFixedDoubleArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_da79(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_FixedDoubleArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_FixedDoubleArray::ref_serialization_kind),
            );
        } else if IsString_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_7623(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_String__Object(object),
                &mut ObjectDataKindFor(ref_traits_String_::ref_serialization_kind),
            );
        } else if IsSymbol_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_d969(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Symbol_Object(object),
                &mut ObjectDataKindFor(ref_traits_Symbol::ref_serialization_kind),
            );
        } else if IsJSObject_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSObjectData_0315(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSObject_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSObject::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsJSProxy_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSProxyData_0b9b(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSProxy_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSProxy::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsAccessorInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_75a4(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_AccessorInfo_Object(object),
                &mut ObjectDataKindFor(ref_traits_AccessorInfo::ref_serialization_kind),
            );
        } else if IsAllocationSite_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_52dd(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_AllocationSite_Object(object),
                &mut ObjectDataKindFor(ref_traits_AllocationSite::ref_serialization_kind),
            );
        } else if IsArrayBoilerplateDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_cd16(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_6b63(object),
                &mut ObjectDataKindFor(ref_traits_ArrayBoilerplateDescription::ref_serialization_kind),
            );
        } else if IsBigInt_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_BigIntData_7a31(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_BigInt_Object(object),
                &mut ObjectDataKindFor(ref_traits_BigInt::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsBytecodeArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_7cc5(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_BytecodeArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_BytecodeArray::ref_serialization_kind),
            );
        } else if IsCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_5c84(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Cell_Object(object),
                &mut ObjectDataKindFor(ref_traits_Cell::ref_serialization_kind),
            );
        } else if IsCode_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_a5ac(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Code_Object(object),
                &mut ObjectDataKindFor(ref_traits_Code::ref_serialization_kind),
            );
        } else if IsContext_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_3c76(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Context_Object(object),
                &mut ObjectDataKindFor(ref_traits_Context::ref_serialization_kind),
            );
        } else if IsDataHandler_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_cfcc(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_DataHandler_Object(object),
                &mut ObjectDataKindFor(ref_traits_DataHandler::ref_serialization_kind),
            );
        } else if IsDescriptorArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_a773(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_DescriptorArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_DescriptorArray::ref_serialization_kind),
            );
        } else if IsFeedbackCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_7a9f(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_FeedbackCell_Object(object),
                &mut ObjectDataKindFor(ref_traits_FeedbackCell::ref_serialization_kind),
            );
        } else if IsFeedbackVector_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_c64a(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_FeedbackVector_Object(object),
                &mut ObjectDataKindFor(ref_traits_FeedbackVector::ref_serialization_kind),
            );
        } else if IsFixedArrayBase_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_1c1b(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_FixedArrayBase_Object(object),
                &mut ObjectDataKindFor(ref_traits_FixedArrayBase::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_abaf(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_FunctionTemplateInfo_Object(object),
                &mut ObjectDataKindFor(ref_traits_FunctionTemplateInfo::ref_serialization_kind),
            );
        } else if IsHeapNumber_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_93f6(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_HeapNumber_Object(object),
                &mut ObjectDataKindFor(ref_traits_HeapNumber::ref_serialization_kind),
            );
        } else if IsUninitializedHeapNumber_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_d445(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_UninitializedHeapNumber_Object(object),
                &mut ObjectDataKindFor(ref_traits_UninitializedHeapNumber::ref_serialization_kind),
            );
        } else if IsContextCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_c7ed(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_ContextCell_Object(object),
                &mut ObjectDataKindFor(ref_traits_ContextCell::ref_serialization_kind),
            );
        } else if IsJSReceiver_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_JSReceiverData_1523(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_JSReceiver_Object(object),
                &mut ObjectDataKindFor(ref_traits_JSReceiver::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsMap_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_MapData_5ee6(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Map_Object(object),
                &mut ObjectDataKindFor(ref_traits_Map::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsName_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_aaed(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Name_Object(object),
                &mut ObjectDataKindFor(ref_traits_Name::ref_serialization_kind),
            );
        } else if IsPropertyCell_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_PropertyCellData_e02e(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_PropertyCell_Object(object),
                &mut ObjectDataKindFor(ref_traits_PropertyCell::ref_serialization_kind),
            ) as *mut ObjectData;
        } else if IsRegExpBoilerplateDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_6f10(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_e032(object),
                &mut ObjectDataKindFor(ref_traits_RegExpBoilerplateDescription::ref_serialization_kind),
            );
        } else if IsScopeInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_a07d(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_ScopeInfo_Object(object),
                &mut ObjectDataKindFor(ref_traits_ScopeInfo::ref_serialization_kind),
            );
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_04df(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_SharedFunctionInfo_Object(object),
                &mut ObjectDataKindFor(ref_traits_SharedFunctionInfo::ref_serialization_kind),
            );
        } else if IsSourceTextModule_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_5374(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_SourceTextModule_Object(object),
                &mut ObjectDataKindFor(ref_traits_SourceTextModule::ref_serialization_kind),
            );
        } else if IsTemplateObjectDescription_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_8acf(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_TemplateObjectDescription_Object(object),
                &mut ObjectDataKindFor(ref_traits_TemplateObjectDescription::ref_serialization_kind),
            );
        } else if IsTuple2_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_2511(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_Tuple2_Object(object),
                &mut ObjectDataKindFor(ref_traits_Tuple2::ref_serialization_kind),
            );
        } else if IsWeakHomomorphicFixedArray_InstanceType(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_ObjectData_8af3(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_WeakHomomorphicFixedArray_Object(object),
                &mut ObjectDataKindFor(ref_traits_WeakHomomorphicFixedArray::ref_serialization_kind),
            );
        } else if crate::src::objects::instance_type::IsHeapObject(instance_type) {
            entry = RefsMap::InsertNew((*this).refs_, &object.base.address());
            object_data = Zone::New_HeapObjectData_b27c(
                Self::zone(this),
                &mut { this },
                &mut &raw mut (*entry).value,
                &raw mut instance_type,
                &mut UncheckedCast_HeapObject_Object(object),
                &mut ObjectDataKindFor(ref_traits_HeapObject::ref_serialization_kind),
            ) as *mut ObjectData;
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Self::DrainJSFunctionCacheWorklist(this);
        object_data
    }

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
            rt::scoped(ScopedModification_bool::new(&raw mut (*this).is_draining_js_function_cache_worklist_, true));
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
        let mut v_1 = rt::room!(AccessorInfoRef);
        AccessorInfoRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsAllocationSite(this: *const Self) -> AllocationSiteRef {
        let mut v_1 = rt::room!(AllocationSiteRef);
        AllocationSiteRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsArrayBoilerplateDescription(this: *const Self) -> ArrayBoilerplateDescriptionRef {
        let mut v_1 = rt::room!(ArrayBoilerplateDescriptionRef);
        ArrayBoilerplateDescriptionRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsBigInt(this: *const Self) -> BigIntRef {
        let mut v_1 = rt::room!(BigIntRef);
        BigIntRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsBytecodeArray(this: *const Self) -> BytecodeArrayRef {
        let mut v_1 = rt::room!(BytecodeArrayRef);
        BytecodeArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsCell(this: *const Self) -> CellRef {
        let mut v_1 = rt::room!(CellRef);
        CellRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsCode(this: *const Self) -> CodeRef {
        let mut v_1 = rt::room!(CodeRef);
        CodeRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsContext(this: *const Self) -> ContextRef {
        let mut v_1 = rt::room!(ContextRef);
        ContextRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsContextCell(this: *const Self) -> ContextCellRef {
        let mut v_1 = rt::room!(ContextCellRef);
        ContextCellRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsDataHandler(this: *const Self) -> DataHandlerRef {
        let mut v_1 = rt::room!(DataHandlerRef);
        DataHandlerRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsDescriptorArray(this: *const Self) -> DescriptorArrayRef {
        let mut v_1 = rt::room!(DescriptorArrayRef);
        DescriptorArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsFeedbackCell(this: *const Self) -> FeedbackCellRef {
        let mut v_1 = rt::room!(FeedbackCellRef);
        FeedbackCellRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsFeedbackVector(this: *const Self) -> FeedbackVectorRef {
        let mut v_1 = rt::room!(FeedbackVectorRef);
        FeedbackVectorRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsFixedArray(this: *const Self) -> FixedArrayRef {
        let mut v_1 = rt::room!(FixedArrayRef);
        FixedArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsFixedArrayBase(this: *const Self) -> FixedArrayBaseRef {
        let mut v_1 = rt::room!(FixedArrayBaseRef);
        FixedArrayBaseRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsFixedDoubleArray(this: *const Self) -> FixedDoubleArrayRef {
        let mut v_1 = rt::room!(FixedDoubleArrayRef);
        FixedDoubleArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsFunctionTemplateInfo(this: *const Self) -> FunctionTemplateInfoRef {
        let mut v_1 = rt::room!(FunctionTemplateInfoRef);
        FunctionTemplateInfoRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsHeapNumber(this: *const Self) -> HeapNumberRef {
        let mut v_1 = rt::room!(HeapNumberRef);
        HeapNumberRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsHeapObject(this: *const Self) -> HeapObjectRef {
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsInternalizedString(this: *const Self) -> InternalizedStringRef {
        let mut v_1 = rt::room!(InternalizedStringRef);
        InternalizedStringRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSArray(this: *const Self) -> JSArrayRef {
        let mut v_1 = rt::room!(JSArrayRef);
        JSArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSBoundFunction(this: *const Self) -> JSBoundFunctionRef {
        let mut v_1 = rt::room!(JSBoundFunctionRef);
        JSBoundFunctionRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSDataView(this: *const Self) -> JSDataViewRef {
        let mut v_1 = rt::room!(JSDataViewRef);
        JSDataViewRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSFunction(this: *const Self) -> JSFunctionRef {
        let mut v_1 = rt::room!(JSFunctionRef);
        JSFunctionRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSFunctionWithPrototype(this: *const Self) -> JSFunctionWithPrototypeRef {
        let mut v_1 = rt::room!(JSFunctionWithPrototypeRef);
        JSFunctionWithPrototypeRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSFunctionWithoutPrototype(this: *const Self) -> JSFunctionWithoutPrototypeRef {
        let mut v_1 = rt::room!(JSFunctionWithoutPrototypeRef);
        JSFunctionWithoutPrototypeRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSGlobalObject(this: *const Self) -> JSGlobalObjectRef {
        let mut v_1 = rt::room!(JSGlobalObjectRef);
        JSGlobalObjectRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSGlobalProxy(this: *const Self) -> JSGlobalProxyRef {
        let mut v_1 = rt::room!(JSGlobalProxyRef);
        JSGlobalProxyRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSObject(this: *const Self) -> JSObjectRef {
        let mut v_1 = rt::room!(JSObjectRef);
        JSObjectRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSPrimitiveWrapper(this: *const Self) -> JSPrimitiveWrapperRef {
        let mut v_1 = rt::room!(JSPrimitiveWrapperRef);
        JSPrimitiveWrapperRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSProxy(this: *const Self) -> JSProxyRef {
        let mut v_1 = rt::room!(JSProxyRef);
        JSProxyRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSReceiver(this: *const Self) -> JSReceiverRef {
        let mut v_1 = rt::room!(JSReceiverRef);
        JSReceiverRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsJSTypedArray(this: *const Self) -> JSTypedArrayRef {
        let mut v_1 = rt::room!(JSTypedArrayRef);
        JSTypedArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsMap(this: *const Self) -> MapRef {
        let mut v_1 = rt::room!(MapRef);
        MapRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsName(this: *const Self) -> NameRef {
        let mut v_1 = rt::room!(NameRef);
        NameRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsNativeContext(this: *const Self) -> NativeContextRef {
        let mut v_1 = rt::room!(NativeContextRef);
        NativeContextRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsObjectBoilerplateDescription(this: *const Self) -> ObjectBoilerplateDescriptionRef {
        let mut v_1 = rt::room!(ObjectBoilerplateDescriptionRef);
        ObjectBoilerplateDescriptionRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsPropertyCell(this: *const Self) -> PropertyCellRef {
        let mut v_1 = rt::room!(PropertyCellRef);
        PropertyCellRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsRegExpBoilerplateDescription(this: *const Self) -> RegExpBoilerplateDescriptionRef {
        let mut v_1 = rt::room!(RegExpBoilerplateDescriptionRef);
        RegExpBoilerplateDescriptionRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsScopeInfo(this: *const Self) -> ScopeInfoRef {
        let mut v_1 = rt::room!(ScopeInfoRef);
        ScopeInfoRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsScriptContextTable(this: *const Self) -> ScriptContextTableRef {
        let mut v_1 = rt::room!(ScriptContextTableRef);
        ScriptContextTableRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsSharedFunctionInfo(this: *const Self) -> SharedFunctionInfoRef {
        let mut v_1 = rt::room!(SharedFunctionInfoRef);
        SharedFunctionInfoRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsSourceTextModule(this: *const Self) -> SourceTextModuleRef {
        let mut v_1 = rt::room!(SourceTextModuleRef);
        SourceTextModuleRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsString(this: *const Self) -> StringRef {
        let mut v_1 = rt::room!(StringRef);
        StringRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsSymbol(this: *const Self) -> SymbolRef {
        let mut v_1 = rt::room!(SymbolRef);
        SymbolRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsTemplateObjectDescription(this: *const Self) -> TemplateObjectDescriptionRef {
        let mut v_1 = rt::room!(TemplateObjectDescriptionRef);
        TemplateObjectDescriptionRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsTuple2(this: *const Self) -> Tuple2Ref {
        let mut v_1 = rt::room!(Tuple2Ref);
        Tuple2Ref::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsUninitializedHeapNumber(this: *const Self) -> UninitializedHeapNumberRef {
        let mut v_1 = rt::room!(UninitializedHeapNumberRef);
        UninitializedHeapNumberRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
    }

    pub unsafe fn AsWeakHomomorphicFixedArray(this: *const Self) -> WeakHomomorphicFixedArrayRef {
        let mut v_1 = rt::room!(WeakHomomorphicFixedArrayRef);
        WeakHomomorphicFixedArrayRef::ctor(&raw mut v_1, Self::data(this), true);
        v_1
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
        Cast_Smi_Object_Tagged(Self::object(this).op_deref(), SourceLocation::CurrentIfDebug()).value()
    }
}

impl MapRef {
    pub unsafe fn IsAbstractCodeMap(this: *const Self) -> bool { IsAbstractCode(Self::object(this).op_deref()) }

    pub unsafe fn IsAccessCheckInfoMap(this: *const Self) -> bool { IsAccessCheckInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsAccessorInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsAccessorInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsAccessorPairMap(this: *const Self) -> bool { IsAccessorPair(Self::object(this).op_deref()) }

    pub unsafe fn IsAliasedArgumentsEntryMap(this: *const Self) -> bool {
        IsAliasedArgumentsEntry(Self::object(this).op_deref())
    }

    pub unsafe fn IsAllocationSiteMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsAllocationSite(Self::object(this).op_deref())
    }

    pub unsafe fn IsArrayBoilerplateDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsArrayBoilerplateDescription(Self::object(this).op_deref())
    }

    pub unsafe fn IsArrayListMap(this: *const Self) -> bool { IsArrayList(Self::object(this).op_deref()) }

    pub unsafe fn IsAsyncGeneratorRequestMap(this: *const Self) -> bool {
        IsAsyncGeneratorRequest(Self::object(this).op_deref())
    }

    pub unsafe fn IsAsyncResumeTaskMap(this: *const Self) -> bool { IsAsyncResumeTask(Self::object(this).op_deref()) }

    pub unsafe fn IsAtomRegExpDataMap(this: *const Self) -> bool { IsAtomRegExpData(Self::object(this).op_deref()) }

    pub unsafe fn IsAwaitContextMap(this: *const Self) -> bool { IsAwaitContext(Self::object(this).op_deref()) }

    pub unsafe fn IsBigIntBaseMap(this: *const Self) -> bool { IsBigIntBase(Self::object(this).op_deref()) }

    pub unsafe fn IsBigIntMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsBigInt(Self::object(this).op_deref())
    }

    pub unsafe fn IsBigint64TypedArrayConstructorMap(this: *const Self) -> bool {
        IsBigint64TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsBiguint64TypedArrayConstructorMap(this: *const Self) -> bool {
        IsBiguint64TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsBlockContextMap(this: *const Self) -> bool { IsBlockContext(Self::object(this).op_deref()) }

    pub unsafe fn IsBreakPointInfoMap(this: *const Self) -> bool { IsBreakPointInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsBreakPointMap(this: *const Self) -> bool { IsBreakPoint(Self::object(this).op_deref()) }

    pub unsafe fn IsByteArrayMap(this: *const Self) -> bool { IsByteArray(Self::object(this).op_deref()) }

    pub unsafe fn IsBytecodeArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsBytecodeArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsBytecodeWrapperMap(this: *const Self) -> bool { IsBytecodeWrapper(Self::object(this).op_deref()) }

    pub unsafe fn IsCallSiteInfoMap(this: *const Self) -> bool { IsCallSiteInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsCallableJSFunctionMap(this: *const Self) -> bool {
        IsCallableJSFunction(Self::object(this).op_deref())
    }

    pub unsafe fn IsCallableTaskMap(this: *const Self) -> bool { IsCallableTask(Self::object(this).op_deref()) }

    pub unsafe fn IsCallbackTaskMap(this: *const Self) -> bool { IsCallbackTask(Self::object(this).op_deref()) }

    pub unsafe fn IsCatchContextMap(this: *const Self) -> bool { IsCatchContext(Self::object(this).op_deref()) }

    pub unsafe fn IsCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsCell(Self::object(this).op_deref())
    }

    pub unsafe fn IsClassBoilerplateMap(this: *const Self) -> bool { IsClassBoilerplate(Self::object(this).op_deref()) }

    pub unsafe fn IsClassPositionsMap(this: *const Self) -> bool { IsClassPositions(Self::object(this).op_deref()) }

    pub unsafe fn IsClosureFeedbackCellArrayMap(this: *const Self) -> bool {
        IsClosureFeedbackCellArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsCodeMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsCode(Self::object(this).op_deref())
    }

    pub unsafe fn IsCodeWrapperMap(this: *const Self) -> bool { IsCodeWrapper(Self::object(this).op_deref()) }

    pub unsafe fn IsConsStringMap(this: *const Self) -> bool { IsConsString(Self::object(this).op_deref()) }

    pub unsafe fn IsContextCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsContextCell(Self::object(this).op_deref())
    }

    pub unsafe fn IsContextMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsContext(Self::object(this).op_deref())
    }

    pub unsafe fn IsCoverageInfoMap(this: *const Self) -> bool { IsCoverageInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsCppGCManagedBaseMap(this: *const Self) -> bool { IsCppGCManagedBase(Self::object(this).op_deref()) }

    pub unsafe fn IsCppHeapExternalObjectMap(this: *const Self) -> bool {
        IsCppHeapExternalObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsCppHeapPointerWrapperObjectMap(this: *const Self) -> bool {
        IsCppHeapPointerWrapperObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsDataHandlerMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsDataHandler(Self::object(this).op_deref())
    }

    pub unsafe fn IsDebugEvaluateContextMap(this: *const Self) -> bool {
        IsDebugEvaluateContext(Self::object(this).op_deref())
    }

    pub unsafe fn IsDebugInfoMap(this: *const Self) -> bool { IsDebugInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsDebugScriptScopeInfoMap(this: *const Self) -> bool {
        IsDebugScriptScopeInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsDescriptorArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsDescriptorArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsDictionaryTemplateInfoMap(this: *const Self) -> bool {
        IsDictionaryTemplateInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsDoubleStringCacheMap(this: *const Self) -> bool {
        IsDoubleStringCache(Self::object(this).op_deref())
    }

    pub unsafe fn IsEmbedderDataArrayMap(this: *const Self) -> bool {
        IsEmbedderDataArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsEnumCacheMap(this: *const Self) -> bool { IsEnumCache(Self::object(this).op_deref()) }

    pub unsafe fn IsEphemeronHashTableMap(this: *const Self) -> bool {
        IsEphemeronHashTable(Self::object(this).op_deref())
    }

    pub unsafe fn IsErrorStackDataMap(this: *const Self) -> bool { IsErrorStackData(Self::object(this).op_deref()) }

    pub unsafe fn IsEvalContextMap(this: *const Self) -> bool { IsEvalContext(Self::object(this).op_deref()) }

    pub unsafe fn IsExposedTrustedObjectMap(this: *const Self) -> bool {
        IsExposedTrustedObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsExternalOneByteStringMap(this: *const Self) -> bool {
        IsExternalOneByteString(Self::object(this).op_deref())
    }

    pub unsafe fn IsExternalStringMap(this: *const Self) -> bool { IsExternalString(Self::object(this).op_deref()) }

    pub unsafe fn IsExternalTwoByteStringMap(this: *const Self) -> bool {
        IsExternalTwoByteString(Self::object(this).op_deref())
    }

    pub unsafe fn IsFeedbackCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFeedbackCell(Self::object(this).op_deref())
    }

    pub unsafe fn IsFeedbackMetadataMap(this: *const Self) -> bool { IsFeedbackMetadata(Self::object(this).op_deref()) }

    pub unsafe fn IsFeedbackVectorMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFeedbackVector(Self::object(this).op_deref())
    }

    pub unsafe fn IsFillerMap(this: *const Self) -> bool { IsFiller(Self::object(this).op_deref()) }

    pub unsafe fn IsFixedArrayBaseMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFixedArrayBase(Self::object(this).op_deref())
    }

    pub unsafe fn IsFixedArrayExactMap(this: *const Self) -> bool { IsFixedArrayExact(Self::object(this).op_deref()) }

    pub unsafe fn IsFixedArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFixedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsFixedDoubleArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFixedDoubleArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsFloat16TypedArrayConstructorMap(this: *const Self) -> bool {
        IsFloat16TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsFloat32TypedArrayConstructorMap(this: *const Self) -> bool {
        IsFloat32TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsFloat64TypedArrayConstructorMap(this: *const Self) -> bool {
        IsFloat64TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsForInEnumeratorHolderMap(this: *const Self) -> bool {
        IsForInEnumeratorHolder(Self::object(this).op_deref())
    }

    pub unsafe fn IsForeignMap(this: *const Self) -> bool { IsForeign(Self::object(this).op_deref()) }

    pub unsafe fn IsFreeSpaceMap(this: *const Self) -> bool { IsFreeSpace(Self::object(this).op_deref()) }

    pub unsafe fn IsFreeSpaceOrFillerMap(this: *const Self) -> bool {
        IsFreeSpaceOrFiller(Self::object(this).op_deref())
    }

    pub unsafe fn IsFunctionContextMap(this: *const Self) -> bool { IsFunctionContext(Self::object(this).op_deref()) }

    pub unsafe fn IsFunctionTemplateInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsFunctionTemplateInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsFunctionTemplateRareDataMap(this: *const Self) -> bool {
        IsFunctionTemplateRareData(Self::object(this).op_deref())
    }

    pub unsafe fn IsGcSafeCodeMap(this: *const Self) -> bool { IsGcSafeCode(Self::object(this).op_deref()) }

    pub unsafe fn IsGlobalDictionaryMap(this: *const Self) -> bool { IsGlobalDictionary(Self::object(this).op_deref()) }

    pub unsafe fn IsHashSeedWrapperMap(this: *const Self) -> bool { IsHashSeedWrapper(Self::object(this).op_deref()) }

    pub unsafe fn IsHashTableMap(this: *const Self) -> bool { IsHashTable(Self::object(this).op_deref()) }

    pub unsafe fn IsHeapNumberMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsHeapNumber(Self::object(this).op_deref())
    }

    pub unsafe fn IsHoleMap(this: *const Self) -> bool { IsHole(Self::object(this).op_deref()) }

    pub unsafe fn IsInstructionStreamMap(this: *const Self) -> bool {
        IsInstructionStream(Self::object(this).op_deref())
    }

    pub unsafe fn IsInt16TypedArrayConstructorMap(this: *const Self) -> bool {
        IsInt16TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsInt32TypedArrayConstructorMap(this: *const Self) -> bool {
        IsInt32TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsInt8TypedArrayConstructorMap(this: *const Self) -> bool {
        IsInt8TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsInterceptorInfoMap(this: *const Self) -> bool { IsInterceptorInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsInternalizedStringMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsInternalizedString(Self::object(this).op_deref())
    }

    pub unsafe fn IsInterpreterDataMap(this: *const Self) -> bool { IsInterpreterData(Self::object(this).op_deref()) }

    pub unsafe fn IsIrRegExpDataMap(this: *const Self) -> bool { IsIrRegExpData(Self::object(this).op_deref()) }

    pub unsafe fn IsJSAPIObjectWithEmbedderSlotsMap(this: *const Self) -> bool {
        IsJSAPIObjectWithEmbedderSlots(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSApiObjectMap(this: *const Self) -> bool { IsJSApiObject(Self::object(this).op_deref()) }

    pub unsafe fn IsJSApiWrapperObjectMap(this: *const Self) -> bool {
        IsJSApiWrapperObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSArgumentsObjectMap(this: *const Self) -> bool {
        IsJSArgumentsObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSArrayBufferMap(this: *const Self) -> bool { IsJSArrayBuffer(Self::object(this).op_deref()) }

    pub unsafe fn IsJSArrayBufferViewMap(this: *const Self) -> bool {
        IsJSArrayBufferView(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSArrayConstructorMap(this: *const Self) -> bool {
        IsJSArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSArrayIteratorMap(this: *const Self) -> bool { IsJSArrayIterator(Self::object(this).op_deref()) }

    pub unsafe fn IsJSArrayIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSArrayIteratorPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSAsyncDisposableStackMap(this: *const Self) -> bool {
        IsJSAsyncDisposableStack(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSAsyncFromSyncIteratorMap(this: *const Self) -> bool {
        IsJSAsyncFromSyncIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSAsyncFunctionObjectMap(this: *const Self) -> bool {
        IsJSAsyncFunctionObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSAsyncGeneratorObjectMap(this: *const Self) -> bool {
        IsJSAsyncGeneratorObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSBoundFunctionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSBoundFunction(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSClassConstructorMap(this: *const Self) -> bool {
        IsJSClassConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSCollatorMap(this: *const Self) -> bool { IsJSCollator(Self::object(this).op_deref()) }

    pub unsafe fn IsJSCollectionIteratorMap(this: *const Self) -> bool {
        IsJSCollectionIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSCollectionMap(this: *const Self) -> bool { IsJSCollection(Self::object(this).op_deref()) }

    pub unsafe fn IsJSContextExtensionObjectMap(this: *const Self) -> bool {
        IsJSContextExtensionObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSCustomElementsObjectMap(this: *const Self) -> bool {
        IsJSCustomElementsObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSDataViewMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSDataView(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSDataViewOrRabGsabDataViewMap(this: *const Self) -> bool {
        IsJSDataViewOrRabGsabDataView(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSDateMap(this: *const Self) -> bool { IsJSDate(Self::object(this).op_deref()) }

    pub unsafe fn IsJSDateTimeFormatMap(this: *const Self) -> bool { IsJSDateTimeFormat(Self::object(this).op_deref()) }

    pub unsafe fn IsJSDeferredModuleNamespaceMap(this: *const Self) -> bool {
        IsJSDeferredModuleNamespace(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSDetachedTypedArrayMap(this: *const Self) -> bool {
        IsJSDetachedTypedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSDisplayNamesMap(this: *const Self) -> bool { IsJSDisplayNames(Self::object(this).op_deref()) }

    pub unsafe fn IsJSDisposableStackBaseMap(this: *const Self) -> bool {
        IsJSDisposableStackBase(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSDurationFormatMap(this: *const Self) -> bool { IsJSDurationFormat(Self::object(this).op_deref()) }

    pub unsafe fn IsJSErrorMap(this: *const Self) -> bool { IsJSError(Self::object(this).op_deref()) }

    pub unsafe fn IsJSExternalObjectMap(this: *const Self) -> bool { IsJSExternalObject(Self::object(this).op_deref()) }

    pub unsafe fn IsJSFinalizationRegistryMap(this: *const Self) -> bool {
        IsJSFinalizationRegistry(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSFunctionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSFunction(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunctionMap(this: *const Self) -> bool {
        IsJSFunctionOrBoundFunctionOrWrappedFunction(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSFunctionWithPrototypeMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSFunctionWithPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSFunctionWithoutPrototypeMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSFunctionWithoutPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSGeneratorObjectMap(this: *const Self) -> bool {
        IsJSGeneratorObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSGlobalObjectMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSGlobalObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSGlobalProxyMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSGlobalProxy(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSInternalPrototypeBaseMap(this: *const Self) -> bool {
        IsJSInternalPrototypeBase(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorConcatHelperMap(this: *const Self) -> bool {
        IsJSIteratorConcatHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorDropHelperMap(this: *const Self) -> bool {
        IsJSIteratorDropHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorFilterHelperMap(this: *const Self) -> bool {
        IsJSIteratorFilterHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorFlatMapHelperMap(this: *const Self) -> bool {
        IsJSIteratorFlatMapHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorHelperMap(this: *const Self) -> bool { IsJSIteratorHelper(Self::object(this).op_deref()) }

    pub unsafe fn IsJSIteratorHelperSimpleMap(this: *const Self) -> bool {
        IsJSIteratorHelperSimple(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorMapHelperMap(this: *const Self) -> bool {
        IsJSIteratorMapHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSIteratorPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorTakeHelperMap(this: *const Self) -> bool {
        IsJSIteratorTakeHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorZipHelperMap(this: *const Self) -> bool {
        IsJSIteratorZipHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSIteratorZipKeyedHelperMap(this: *const Self) -> bool {
        IsJSIteratorZipKeyedHelper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSLastDummyApiObjectMap(this: *const Self) -> bool {
        IsJSLastDummyApiObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSListFormatMap(this: *const Self) -> bool { IsJSListFormat(Self::object(this).op_deref()) }

    pub unsafe fn IsJSLocaleMap(this: *const Self) -> bool { IsJSLocale(Self::object(this).op_deref()) }

    pub unsafe fn IsJSMapIteratorMap(this: *const Self) -> bool { IsJSMapIterator(Self::object(this).op_deref()) }

    pub unsafe fn IsJSMapIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSMapIteratorPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSMapKeyIteratorMap(this: *const Self) -> bool { IsJSMapKeyIterator(Self::object(this).op_deref()) }

    pub unsafe fn IsJSMapKeyValueIteratorMap(this: *const Self) -> bool {
        IsJSMapKeyValueIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSMapMap(this: *const Self) -> bool { IsJSMap(Self::object(this).op_deref()) }

    pub unsafe fn IsJSMapValueIteratorMap(this: *const Self) -> bool {
        IsJSMapValueIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSMessageObjectMap(this: *const Self) -> bool { IsJSMessageObject(Self::object(this).op_deref()) }

    pub unsafe fn IsJSModuleNamespaceMap(this: *const Self) -> bool {
        IsJSModuleNamespace(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSNumberFormatMap(this: *const Self) -> bool { IsJSNumberFormat(Self::object(this).op_deref()) }

    pub unsafe fn IsJSObjectExactMap(this: *const Self) -> bool { IsJSObjectExact(Self::object(this).op_deref()) }

    pub unsafe fn IsJSObjectMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSObjectPrototypeMap(this: *const Self) -> bool {
        IsJSObjectPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSObjectWithEmbedderSlotsMap(this: *const Self) -> bool {
        IsJSObjectWithEmbedderSlots(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSPluralRulesMap(this: *const Self) -> bool { IsJSPluralRules(Self::object(this).op_deref()) }

    pub unsafe fn IsJSPrimitiveWrapperMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSPrimitiveWrapper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSPromiseConstructorMap(this: *const Self) -> bool {
        IsJSPromiseConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSPromiseMap(this: *const Self) -> bool { IsJSPromise(Self::object(this).op_deref()) }

    pub unsafe fn IsJSPromisePrototypeMap(this: *const Self) -> bool {
        IsJSPromisePrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSProxyMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSProxy(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSRabGsabDataViewMap(this: *const Self) -> bool {
        IsJSRabGsabDataView(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSRawJsonMap(this: *const Self) -> bool { IsJSRawJson(Self::object(this).op_deref()) }

    pub unsafe fn IsJSReceiverMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSReceiver(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSRegExpConstructorMap(this: *const Self) -> bool {
        IsJSRegExpConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSRegExpMap(this: *const Self) -> bool { IsJSRegExp(Self::object(this).op_deref()) }

    pub unsafe fn IsJSRegExpPrototypeMap(this: *const Self) -> bool {
        IsJSRegExpPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSRegExpStringIteratorMap(this: *const Self) -> bool {
        IsJSRegExpStringIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSRelativeTimeFormatMap(this: *const Self) -> bool {
        IsJSRelativeTimeFormat(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSSegmentIteratorMap(this: *const Self) -> bool {
        IsJSSegmentIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSSegmenterMap(this: *const Self) -> bool { IsJSSegmenter(Self::object(this).op_deref()) }

    pub unsafe fn IsJSSegmentsMap(this: *const Self) -> bool { IsJSSegments(Self::object(this).op_deref()) }

    pub unsafe fn IsJSSetIteratorMap(this: *const Self) -> bool { IsJSSetIterator(Self::object(this).op_deref()) }

    pub unsafe fn IsJSSetIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSSetIteratorPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSSetKeyValueIteratorMap(this: *const Self) -> bool {
        IsJSSetKeyValueIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSSetMap(this: *const Self) -> bool { IsJSSet(Self::object(this).op_deref()) }

    pub unsafe fn IsJSSetPrototypeMap(this: *const Self) -> bool { IsJSSetPrototype(Self::object(this).op_deref()) }

    pub unsafe fn IsJSSetValueIteratorMap(this: *const Self) -> bool {
        IsJSSetValueIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSShadowRealmMap(this: *const Self) -> bool { IsJSShadowRealm(Self::object(this).op_deref()) }

    pub unsafe fn IsJSSpecialApiObjectMap(this: *const Self) -> bool {
        IsJSSpecialApiObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSSpecialObjectMap(this: *const Self) -> bool { IsJSSpecialObject(Self::object(this).op_deref()) }

    pub unsafe fn IsJSStringIteratorMap(this: *const Self) -> bool { IsJSStringIterator(Self::object(this).op_deref()) }

    pub unsafe fn IsJSStringIteratorPrototypeMap(this: *const Self) -> bool {
        IsJSStringIteratorPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSSyncDisposableStackMap(this: *const Self) -> bool {
        IsJSSyncDisposableStack(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalDurationMap(this: *const Self) -> bool {
        IsJSTemporalDuration(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalInstantMap(this: *const Self) -> bool {
        IsJSTemporalInstant(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalPlainDateMap(this: *const Self) -> bool {
        IsJSTemporalPlainDate(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalPlainDateTimeMap(this: *const Self) -> bool {
        IsJSTemporalPlainDateTime(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalPlainMonthDayMap(this: *const Self) -> bool {
        IsJSTemporalPlainMonthDay(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalPlainTimeMap(this: *const Self) -> bool {
        IsJSTemporalPlainTime(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalPlainYearMonthMap(this: *const Self) -> bool {
        IsJSTemporalPlainYearMonth(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTemporalZonedDateTimeMap(this: *const Self) -> bool {
        IsJSTemporalZonedDateTime(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTypedArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsJSTypedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSTypedArrayPrototypeMap(this: *const Self) -> bool {
        IsJSTypedArrayPrototype(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSV8BreakIteratorMap(this: *const Self) -> bool {
        IsJSV8BreakIterator(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSValidIteratorWrapperMap(this: *const Self) -> bool {
        IsJSValidIteratorWrapper(Self::object(this).op_deref())
    }

    pub unsafe fn IsJSWeakCollectionMap(this: *const Self) -> bool { IsJSWeakCollection(Self::object(this).op_deref()) }

    pub unsafe fn IsJSWeakMapMap(this: *const Self) -> bool { IsJSWeakMap(Self::object(this).op_deref()) }

    pub unsafe fn IsJSWeakRefMap(this: *const Self) -> bool { IsJSWeakRef(Self::object(this).op_deref()) }

    pub unsafe fn IsJSWeakSetMap(this: *const Self) -> bool { IsJSWeakSet(Self::object(this).op_deref()) }

    pub unsafe fn IsJSWrappedFunctionMap(this: *const Self) -> bool {
        IsJSWrappedFunction(Self::object(this).op_deref())
    }

    pub unsafe fn IsLoadHandlerMap(this: *const Self) -> bool { IsLoadHandler(Self::object(this).op_deref()) }

    pub unsafe fn IsMapMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsMap(Self::object(this).op_deref())
    }

    pub unsafe fn IsMaybeReadOnlyJSObjectMap(this: *const Self) -> bool {
        IsMaybeReadOnlyJSObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsMegaDomHandlerMap(this: *const Self) -> bool { IsMegaDomHandler(Self::object(this).op_deref()) }

    pub unsafe fn IsMicrotaskMap(this: *const Self) -> bool { IsMicrotask(Self::object(this).op_deref()) }

    pub unsafe fn IsModuleContextMap(this: *const Self) -> bool { IsModuleContext(Self::object(this).op_deref()) }

    pub unsafe fn IsModuleMap(this: *const Self) -> bool { IsModule(Self::object(this).op_deref()) }

    pub unsafe fn IsModuleRequestMap(this: *const Self) -> bool { IsModuleRequest(Self::object(this).op_deref()) }

    pub unsafe fn IsNameDictionaryMap(this: *const Self) -> bool { IsNameDictionary(Self::object(this).op_deref()) }

    pub unsafe fn IsNameMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsName(Self::object(this).op_deref())
    }

    pub unsafe fn IsNameToIndexHashTableMap(this: *const Self) -> bool {
        IsNameToIndexHashTable(Self::object(this).op_deref())
    }

    pub unsafe fn IsNativeContextMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsNativeContext(Self::object(this).op_deref())
    }

    pub unsafe fn IsNumberDictionaryMap(this: *const Self) -> bool { IsNumberDictionary(Self::object(this).op_deref()) }

    pub unsafe fn IsObjectBoilerplateDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsObjectBoilerplateDescription(Self::object(this).op_deref())
    }

    pub unsafe fn IsObjectTemplateInfoMap(this: *const Self) -> bool {
        IsObjectTemplateInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsOddballMap(this: *const Self) -> bool { IsOddball(Self::object(this).op_deref()) }

    pub unsafe fn IsOnHeapBasicBlockProfilerDataMap(this: *const Self) -> bool {
        IsOnHeapBasicBlockProfilerData(Self::object(this).op_deref())
    }

    pub unsafe fn IsOrderedHashMapMap(this: *const Self) -> bool { IsOrderedHashMap(Self::object(this).op_deref()) }

    pub unsafe fn IsOrderedHashSetMap(this: *const Self) -> bool { IsOrderedHashSet(Self::object(this).op_deref()) }

    pub unsafe fn IsOrderedNameDictionaryMap(this: *const Self) -> bool {
        IsOrderedNameDictionary(Self::object(this).op_deref())
    }

    pub unsafe fn IsPreparseDataMap(this: *const Self) -> bool { IsPreparseData(Self::object(this).op_deref()) }

    pub unsafe fn IsPrimitiveHeapObjectMap(this: *const Self) -> bool {
        IsPrimitiveHeapObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsPromiseCapabilityMap(this: *const Self) -> bool {
        IsPromiseCapability(Self::object(this).op_deref())
    }

    pub unsafe fn IsPromiseFulfillReactionJobTaskMap(this: *const Self) -> bool {
        IsPromiseFulfillReactionJobTask(Self::object(this).op_deref())
    }

    pub unsafe fn IsPromiseReactionJobTaskMap(this: *const Self) -> bool {
        IsPromiseReactionJobTask(Self::object(this).op_deref())
    }

    pub unsafe fn IsPromiseReactionMap(this: *const Self) -> bool { IsPromiseReaction(Self::object(this).op_deref()) }

    pub unsafe fn IsPromiseRejectReactionJobTaskMap(this: *const Self) -> bool {
        IsPromiseRejectReactionJobTask(Self::object(this).op_deref())
    }

    pub unsafe fn IsPromiseResolveThenableJobTaskMap(this: *const Self) -> bool {
        IsPromiseResolveThenableJobTask(Self::object(this).op_deref())
    }

    pub unsafe fn IsPropertyArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsPropertyArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsPropertyCellMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsPropertyCell(Self::object(this).op_deref())
    }

    pub unsafe fn IsPropertyDescriptorObjectMap(this: *const Self) -> bool {
        IsPropertyDescriptorObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsPropertyDictionaryMap(this: *const Self) -> bool {
        IsPropertyDictionary(Self::object(this).op_deref())
    }

    pub unsafe fn IsProtectedFixedArrayMap(this: *const Self) -> bool {
        IsProtectedFixedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsProtectedWeakFixedArrayMap(this: *const Self) -> bool {
        IsProtectedWeakFixedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsPrototypeInfoMap(this: *const Self) -> bool { IsPrototypeInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsPrototypeSharedClosureInfoMap(this: *const Self) -> bool {
        IsPrototypeSharedClosureInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsRegExpBoilerplateDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsRegExpBoilerplateDescription(Self::object(this).op_deref())
    }

    pub unsafe fn IsRegExpDataMap(this: *const Self) -> bool { IsRegExpData(Self::object(this).op_deref()) }

    pub unsafe fn IsRegExpDataWrapperMap(this: *const Self) -> bool {
        IsRegExpDataWrapper(Self::object(this).op_deref())
    }

    pub unsafe fn IsRegExpMatchInfoMap(this: *const Self) -> bool { IsRegExpMatchInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsRegisteredSymbolTableMap(this: *const Self) -> bool {
        IsRegisteredSymbolTable(Self::object(this).op_deref())
    }

    pub unsafe fn IsScopeInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsScopeInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsScriptContextMap(this: *const Self) -> bool { IsScriptContext(Self::object(this).op_deref()) }

    pub unsafe fn IsScriptContextTableMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsScriptContextTable(Self::object(this).op_deref())
    }

    pub unsafe fn IsScriptMap(this: *const Self) -> bool { IsScript(Self::object(this).op_deref()) }

    pub unsafe fn IsScriptOrModuleMap(this: *const Self) -> bool { IsScriptOrModule(Self::object(this).op_deref()) }

    pub unsafe fn IsSeqOneByteStringMap(this: *const Self) -> bool { IsSeqOneByteString(Self::object(this).op_deref()) }

    pub unsafe fn IsSeqStringMap(this: *const Self) -> bool { IsSeqString(Self::object(this).op_deref()) }

    pub unsafe fn IsSeqTwoByteStringMap(this: *const Self) -> bool { IsSeqTwoByteString(Self::object(this).op_deref()) }

    pub unsafe fn IsSharedFunctionInfoMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsSharedFunctionInfo(Self::object(this).op_deref())
    }

    pub unsafe fn IsSharedFunctionInfoWrapperMap(this: *const Self) -> bool {
        IsSharedFunctionInfoWrapper(Self::object(this).op_deref())
    }

    pub unsafe fn IsSimpleNameDictionaryMap(this: *const Self) -> bool {
        IsSimpleNameDictionary(Self::object(this).op_deref())
    }

    pub unsafe fn IsSimpleNumberDictionaryMap(this: *const Self) -> bool {
        IsSimpleNumberDictionary(Self::object(this).op_deref())
    }

    pub unsafe fn IsSlicedStringMap(this: *const Self) -> bool { IsSlicedString(Self::object(this).op_deref()) }

    pub unsafe fn IsSloppyArgumentsElementsMap(this: *const Self) -> bool {
        IsSloppyArgumentsElements(Self::object(this).op_deref())
    }

    pub unsafe fn IsSmallOrderedHashMapMap(this: *const Self) -> bool {
        IsSmallOrderedHashMap(Self::object(this).op_deref())
    }

    pub unsafe fn IsSmallOrderedHashSetMap(this: *const Self) -> bool {
        IsSmallOrderedHashSet(Self::object(this).op_deref())
    }

    pub unsafe fn IsSmallOrderedHashTableMap(this: *const Self) -> bool {
        IsSmallOrderedHashTable(Self::object(this).op_deref())
    }

    pub unsafe fn IsSmallOrderedNameDictionaryMap(this: *const Self) -> bool {
        IsSmallOrderedNameDictionary(Self::object(this).op_deref())
    }

    pub unsafe fn IsSortStateMap(this: *const Self) -> bool { IsSortState(Self::object(this).op_deref()) }

    pub unsafe fn IsSourceTextModuleInfoEntryMap(this: *const Self) -> bool {
        IsSourceTextModuleInfoEntry(Self::object(this).op_deref())
    }

    pub unsafe fn IsSourceTextModuleMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsSourceTextModule(Self::object(this).op_deref())
    }

    pub unsafe fn IsStackFrameInfoMap(this: *const Self) -> bool { IsStackFrameInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsStackTraceInfoMap(this: *const Self) -> bool { IsStackTraceInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsStoreHandlerMap(this: *const Self) -> bool { IsStoreHandler(Self::object(this).op_deref()) }

    pub unsafe fn IsStringMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsString(Self::object(this).op_deref())
    }

    pub unsafe fn IsStructMap(this: *const Self) -> bool { IsStruct(Self::object(this).op_deref()) }

    pub unsafe fn IsSwissNameDictionaryMap(this: *const Self) -> bool {
        IsSwissNameDictionary(Self::object(this).op_deref())
    }

    pub unsafe fn IsSymbolMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsSymbol(Self::object(this).op_deref())
    }

    pub unsafe fn IsSyntheticModuleMap(this: *const Self) -> bool { IsSyntheticModule(Self::object(this).op_deref()) }

    pub unsafe fn IsTemplateInfoMap(this: *const Self) -> bool { IsTemplateInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsTemplateInfoWithPropertiesMap(this: *const Self) -> bool {
        IsTemplateInfoWithProperties(Self::object(this).op_deref())
    }

    pub unsafe fn IsTemplateObjectDescriptionMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsTemplateObjectDescription(Self::object(this).op_deref())
    }

    pub unsafe fn IsThinStringMap(this: *const Self) -> bool { IsThinString(Self::object(this).op_deref()) }

    pub unsafe fn IsTransitionArrayMap(this: *const Self) -> bool { IsTransitionArray(Self::object(this).op_deref()) }

    pub unsafe fn IsTrustedByteArrayMap(this: *const Self) -> bool { IsTrustedByteArray(Self::object(this).op_deref()) }

    pub unsafe fn IsTrustedFixedArrayBaseMap(this: *const Self) -> bool {
        IsTrustedFixedArrayBase(Self::object(this).op_deref())
    }

    pub unsafe fn IsTrustedFixedArrayMap(this: *const Self) -> bool {
        IsTrustedFixedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsTrustedForeignMap(this: *const Self) -> bool { IsTrustedForeign(Self::object(this).op_deref()) }

    pub unsafe fn IsTrustedObjectMap(this: *const Self) -> bool { IsTrustedObject(Self::object(this).op_deref()) }

    pub unsafe fn IsTrustedWeakFixedArrayMap(this: *const Self) -> bool {
        IsTrustedWeakFixedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsTuple2Map(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsTuple2(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurbofanBitsetTypeMap(this: *const Self) -> bool {
        IsTurbofanBitsetType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurbofanHeapConstantTypeMap(this: *const Self) -> bool {
        IsTurbofanHeapConstantType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurbofanOtherNumberConstantTypeMap(this: *const Self) -> bool {
        IsTurbofanOtherNumberConstantType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurbofanRangeTypeMap(this: *const Self) -> bool {
        IsTurbofanRangeType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurbofanTypeMap(this: *const Self) -> bool { IsTurbofanType(Self::object(this).op_deref()) }

    pub unsafe fn IsTurbofanUnionTypeMap(this: *const Self) -> bool {
        IsTurbofanUnionType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftFloat64RangeTypeMap(this: *const Self) -> bool {
        IsTurboshaftFloat64RangeType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftFloat64SetTypeMap(this: *const Self) -> bool {
        IsTurboshaftFloat64SetType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftFloat64TypeMap(this: *const Self) -> bool {
        IsTurboshaftFloat64Type(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftTypeMap(this: *const Self) -> bool { IsTurboshaftType(Self::object(this).op_deref()) }

    pub unsafe fn IsTurboshaftWord32RangeTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord32RangeType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftWord32SetTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord32SetType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftWord32TypeMap(this: *const Self) -> bool {
        IsTurboshaftWord32Type(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftWord64RangeTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord64RangeType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftWord64SetTypeMap(this: *const Self) -> bool {
        IsTurboshaftWord64SetType(Self::object(this).op_deref())
    }

    pub unsafe fn IsTurboshaftWord64TypeMap(this: *const Self) -> bool {
        IsTurboshaftWord64Type(Self::object(this).op_deref())
    }

    pub unsafe fn IsTypedArrayConstructorMap(this: *const Self) -> bool {
        IsTypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsUint16TypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint16TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsUint32TypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint32TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsUint8ClampedTypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint8ClampedTypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsUint8TypedArrayConstructorMap(this: *const Self) -> bool {
        IsUint8TypedArrayConstructor(Self::object(this).op_deref())
    }

    pub unsafe fn IsUncompiledDataMap(this: *const Self) -> bool { IsUncompiledData(Self::object(this).op_deref()) }

    pub unsafe fn IsUncompiledDataWithPreparseDataAndJobMap(this: *const Self) -> bool {
        IsUncompiledDataWithPreparseDataAndJob(Self::object(this).op_deref())
    }

    pub unsafe fn IsUncompiledDataWithPreparseDataMap(this: *const Self) -> bool {
        IsUncompiledDataWithPreparseData(Self::object(this).op_deref())
    }

    pub unsafe fn IsUncompiledDataWithoutPreparseDataMap(this: *const Self) -> bool {
        IsUncompiledDataWithoutPreparseData(Self::object(this).op_deref())
    }

    pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJobMap(this: *const Self) -> bool {
        IsUncompiledDataWithoutPreparseDataWithJob(Self::object(this).op_deref())
    }

    pub unsafe fn IsUninitializedHeapNumberMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsUninitializedHeapNumber(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmArrayMap(this: *const Self) -> bool { IsWasmArray(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmCapiFunctionDataMap(this: *const Self) -> bool {
        IsWasmCapiFunctionData(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmContinuationObjectMap(this: *const Self) -> bool {
        IsWasmContinuationObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmCustomMapMap(this: *const Self) -> bool { IsWasmCustomMap(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmCustomMapWrapperMap(this: *const Self) -> bool {
        IsWasmCustomMapWrapper(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmDispatchTableForImportsMap(this: *const Self) -> bool {
        IsWasmDispatchTableForImports(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmDispatchTableMap(this: *const Self) -> bool {
        IsWasmDispatchTable(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmExceptionPackageMap(this: *const Self) -> bool {
        IsWasmExceptionPackage(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmExceptionTagMap(this: *const Self) -> bool { IsWasmExceptionTag(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmExportedFunctionDataMap(this: *const Self) -> bool {
        IsWasmExportedFunctionData(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmFastApiCallDataMap(this: *const Self) -> bool {
        IsWasmFastApiCallData(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmFuncRefMap(this: *const Self) -> bool { IsWasmFuncRef(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmFunctionDataMap(this: *const Self) -> bool { IsWasmFunctionData(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmGlobalObjectMap(this: *const Self) -> bool { IsWasmGlobalObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmImportDataMap(this: *const Self) -> bool { IsWasmImportData(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmInstanceObjectMap(this: *const Self) -> bool {
        IsWasmInstanceObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmInternalFunctionMap(this: *const Self) -> bool {
        IsWasmInternalFunction(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmMemoryObjectMap(this: *const Self) -> bool { IsWasmMemoryObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmModuleObjectMap(this: *const Self) -> bool { IsWasmModuleObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmObjectMap(this: *const Self) -> bool { IsWasmObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmResumeDataMap(this: *const Self) -> bool { IsWasmResumeData(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmStackObjectMap(this: *const Self) -> bool { IsWasmStackObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmStringViewIterMap(this: *const Self) -> bool {
        IsWasmStringViewIter(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmStructMap(this: *const Self) -> bool { IsWasmStruct(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmSuspenderObjectMap(this: *const Self) -> bool {
        IsWasmSuspenderObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmSuspendingObjectMap(this: *const Self) -> bool {
        IsWasmSuspendingObject(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmTableObjectMap(this: *const Self) -> bool { IsWasmTableObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmTagObjectMap(this: *const Self) -> bool { IsWasmTagObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmTrustedInstanceDataMap(this: *const Self) -> bool {
        IsWasmTrustedInstanceData(Self::object(this).op_deref())
    }

    pub unsafe fn IsWasmTypeInfoMap(this: *const Self) -> bool { IsWasmTypeInfo(Self::object(this).op_deref()) }

    pub unsafe fn IsWasmValueObjectMap(this: *const Self) -> bool { IsWasmValueObject(Self::object(this).op_deref()) }

    pub unsafe fn IsWeakArrayListMap(this: *const Self) -> bool { IsWeakArrayList(Self::object(this).op_deref()) }

    pub unsafe fn IsWeakCellMap(this: *const Self) -> bool { IsWeakCell(Self::object(this).op_deref()) }

    pub unsafe fn IsWeakFixedArrayMap(this: *const Self) -> bool { IsWeakFixedArray(Self::object(this).op_deref()) }

    pub unsafe fn IsWeakHomomorphicFixedArrayMap(this: *const Self) -> bool {
        crate::src::objects::instance_type::IsWeakHomomorphicFixedArray(Self::object(this).op_deref())
    }

    pub unsafe fn IsWithContextMap(this: *const Self) -> bool { IsWithContext(Self::object(this).op_deref()) }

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
        if Self::instance_type(this) == JS_DETACHED_TYPED_ARRAY_TYPE {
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

    pub unsafe fn AsElementsKind(this: *const Self, broker: *mut JSHeapBroker, kind: ElementsKind) -> OptionalMapRef {
        let current_kind = Self::elements_kind(this);
        if kind == current_kind {
            return OptionalMapRef::new_MapRef(*this);
        }
        let mut maybe_result = Map::TryAsElementsKind(
            JSHeapBroker::isolate(broker),
            DirectHandle_Map::new_Map(Self::object(this)),
            kind,
            concurrency_mode::kConcurrent,
        );
        if !maybe_result.base.base.base.base.base.has_value() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_MapRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"MapRef::AsElementsKind ".as_ptr() as *const [i8; 24]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1405), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return OptionalMapRef::new();
        }
        OptionalMapRef::new_MapRef(MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            *optional_Tagged_Map::value(&raw mut maybe_result),
        ))
    }

    pub unsafe fn PrototypesElementsDoNotHaveAccessorsOrThrow(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        prototype_maps: *mut ZoneVector_MapRef,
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
            ZoneVector_MapRef::internal_push_back_MapRef_ref_6dcae(prototype_maps, &raw const prototype_map);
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
    pub unsafe fn feedback_vector(this: *const Self, broker: *mut JSHeapBroker) -> OptionalFeedbackVectorRef {
        FeedbackCellRef::feedback_vector(&Self::raw_feedback_cell(this, broker), broker)
    }

    pub unsafe fn InitialMapInstanceSizeWithMinSlack(this: *const Self, broker: *mut JSHeapBroker) -> i32 {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return JSFunction::ComputeInstanceSizeWithMinSlack(
                Self::object(this).op_arrow().op_arrow(),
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
        if Self::instance_type(this) != ODDBALL_TYPE {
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
            FeedbackVector::closure_feedback_cell(Self::object(this).op_arrow().op_arrow(), index),
        )
    }

    pub unsafe fn GetClosureFeedbackCellArrayRef(this: *mut Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        MakeRefAssumeMemoryFence_ClosureFeedbackCellArray_Tagged_ClosureFeedbackCellArray(
            broker,
            FeedbackVector::closure_feedback_cell_array(Self::object(this).op_arrow().op_arrow()),
        )
    }
}

impl JSObjectRef {
    pub unsafe fn raw_properties_or_hash(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_7e22(
            broker,
            JSReceiver::raw_properties_or_hash(Self::object(this).op_arrow().op_arrow() as *const JSReceiver),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn RawInobjectPropertyAt(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: FieldIndex,
    ) -> OptionalObjectRef {
        rt::check!(index.is_inobject(), V8_Fatal, c"index.is_inobject()");
        let mut value = Handle_Object::new();
        let current_map = HeapObject::map_AcquireLoadTag(
            &raw const (*Self::object(this).op_arrow().op_arrow()).base.base,
            kAcquireLoad,
        );
        // If the map changed in some prior GC epoch, our {index} could be
        // outside the valid bounds of the cached map.
        if MapRef::object(&HeapObjectRef::map(&raw const (*this).base.base, broker))
            .op_deref()
            .base
            .base
            .op_ne_1_usize(current_map.base.base)
        {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Map change detected in ".as_ptr() as *const [i8; 24]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1521), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return OptionalObjectRef::new();
        }
        let mut maybe_value =
            JSObject::RawInobjectPropertyAt(Self::object(this).op_arrow().op_arrow(), current_map, index);
        if !maybe_value.base.base.base.base.base.has_value() {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_3, StdoutStream);
                    rt::temp!(t_4, string);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87038(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_3.live(), {
                        JSHeapBroker::Trace(t_4.p(), broker);
                        t_4.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"Unable to safely read property in ".as_ptr() as *const [i8; 35]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1529), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return OptionalObjectRef::new();
        }
        value = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            broker,
            *optional_Tagged_Object::value(&raw mut maybe_value),
        );
        TryMakeRef_Object(broker, value, GetOrCreateDataFlags::new())
    }
}

impl MapRef {
    pub unsafe fn GetFieldIndexFor(this: *const Self, descriptor_index: InternalIndex) -> FieldIndex {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        let result = FieldIndex::ForDescriptor(Self::object(this).op_deref(), descriptor_index);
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
        let fixed_cow_array_map = FactoryBase_Factory::fixed_cow_array_map(Isolate::factory(JSHeapBroker::isolate(
            broker,
        )) as *mut FactoryBase_Factory);
        ObjectRef::equals(&raw const (*this).base.base, MakeRef_Map(broker, fixed_cow_array_map).base.base)
    }

    pub unsafe fn IsPrimitiveMap(this: *const Self) -> bool {
        Self::instance_type(this) <= LAST_PRIMITIVE_HEAP_OBJECT_TYPE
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
            Map::FindFieldOwner(Self::object(this).op_arrow().op_arrow(), descriptor_index),
        )
    }
}

impl StringRef {
    pub unsafe fn GetCharAsStringOrUndefined(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: u32,
    ) -> OptionalObjectRef {
        let mut maybe_char = Tagged_String_::new();
        let result = ConcurrentLookupIterator::TryGetOwnChar(
            &raw mut maybe_char,
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate(broker),
            Self::object(this).op_deref(),
            index as usize,
        );
        if result as i32 == ConcurrentLookupIterator::kGaveUp as i32 {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_u32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40(op_shl_StdoutStream_StringRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_cab26(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"StringRef::GetCharAsStringOrUndefined on ".as_ptr() as *const [i8; 42]), *this), c" at index ".as_ptr() as *const [i8; 11]), index), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1589), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return OptionalObjectRef::new();
        }
        OptionalObjectRef::new_StringRef(TryMakeRef_String__Tagged_String_(
            broker,
            maybe_char,
            GetOrCreateDataFlags::new(),
        ))
    }

    pub unsafe fn SupportedStringKind(this: *const Self) -> bool {
        ObjectRef::IsInternalizedString(&raw const (*this).base.base.base)
            || IsThinString_Tagged_HeapObject(Self::object(this).op_deref().base)
    }

    pub unsafe fn IsContentAccessible(this: *const Self) -> bool {
        (*(*this).base.base.base.data_).kind() != kNeverSerializedHeapObject || Self::SupportedStringKind(this)
    }

    pub unsafe fn IsOneByteRepresentation(this: *const Self) -> bool {
        String_::IsOneByteRepresentation(Self::object(this).op_arrow().op_arrow())
    }

    // TODO(leszeks): The broker is only needed here for tracing, maybe we could get
    // it from a thread local instead.
    pub unsafe fn ObjectIfContentAccessible(this: *mut Self, broker: *mut JSHeapBroker) -> optional_Handle_String_ {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_StringRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b573e(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"content for kNeverSerialized unsupported string kind ".as_ptr() as *const [i8; 54]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1616), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            optional_Handle_String_::new(nullopt)
        } else {
            optional_Handle_String_::new_Handle_String__0(Self::object(this))
        }
    }

    pub unsafe fn length(this: *const Self) -> u32 {
        String_::length_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad)
    }

    pub unsafe fn GetFirstChar(this: *const Self, broker: *mut JSHeapBroker) -> optional_u16 {
        Self::GetChar(this, broker, 0)
    }

    pub unsafe fn GetChar(this: *const Self, broker: *mut JSHeapBroker, index: u32) -> optional_u16 {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_StringRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_187f2(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"get char for kNeverSerialized unsupported string kind ".as_ptr() as *const [i8; 55]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1634), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_u16::new_nullopt_t(nullopt);
        }
        if !JSHeapBroker::IsMainThread(broker) {
            optional_u16::new_u16_0(String_::Get_LocalIsolate_ptr(
                Self::object(this).op_arrow().op_arrow(),
                index,
                JSHeapBroker::local_isolate(broker),
            ))
        } else {
            // TODO(solanes, v8:7790): Remove this case once the inlining phase is
            // done concurrently all the time.
            optional_u16::new_u16_0(String_::Get(Self::object(this).op_arrow().op_arrow(), index))
        }
    }

    pub unsafe fn ToNumber(this: *mut Self, broker: *mut JSHeapBroker) -> optional_f64 {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_StringRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_564b0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"number for kNeverSerialized unsupported string kind ".as_ptr() as *const [i8; 53]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1651), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_f64::new_nullopt_t(nullopt);
        }
        TryStringToDouble(
            JSHeapBroker::local_isolate(broker),
            DirectHandle_String_::new_String_(Self::object(this)),
            23,
        )
    }

    pub unsafe fn ToInt(this: *mut Self, broker: *mut JSHeapBroker, radix: i32) -> optional_f64 {
        if !Self::IsContentAccessible(this) {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_StringRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_a53a4(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"toInt for kNeverSerialized unsupported string kind ".as_ptr() as *const [i8; 52]), *this), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 1661), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_f64::new_nullopt_t(nullopt);
        }
        TryStringToInt(
            JSHeapBroker::local_isolate(broker),
            DirectHandle_String_::new_String_(Self::object(this)),
            radix,
        )
    }

    pub unsafe fn UnpackIfThin(this: *mut Self, broker: *mut JSHeapBroker) -> Self {
        let obj = Self::object(this);
        if IsThinString(HeapObject::map_AcquireLoadTag(
            &raw const (*obj.op_arrow().op_arrow()).base.base.base,
            kAcquireLoad,
        )) {
            // String::MakeThin sets the map with ReleaseStore after storing actual().
            return MakeRefAssumeMemoryFence_InternalizedString_Tagged_InternalizedString(
                broker,
                ThinString::actual(
                    Cast_ThinString_String__Handle(obj, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                ),
            )
            .base;
        }
        *this
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn constants_elements_length(this: *const Self) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            ArrayBoilerplateDescription::constant_elements(Self::object(this).op_arrow().op_arrow()).op_arrow(),
        ))
    }
}

impl FixedArrayRef {
    pub unsafe fn TryGet(this: *const Self, broker: *mut JSHeapBroker, i: u32) -> OptionalObjectRef {
        let mut value = Handle_Object::new();
        value = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            broker,
            TaggedArrayBase_FixedArray_Object::get_AcquireLoadTag(
                Self::object(this).op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
                kAcquireLoad,
            ),
        );
        if i >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length_AcquireLoadTag(
            &raw const (*Self::object(this).op_arrow().op_arrow()).base.base,
            kAcquireLoad,
        )) {
            let _cmp = CmpLTImpl_u32_u32(i, FixedArrayBaseRef::length(this as *const FixedArrayBaseRef));
            rt::check!(_cmp, V8_Fatal, c"i < length()");
            return OptionalObjectRef::new();
        }
        TryMakeRef_Object(broker, value, GetOrCreateDataFlags::new())
    }
}

impl FixedDoubleArrayRef {
    pub unsafe fn GetFromImmutableFixedDoubleArray(this: *const Self, i: i32) -> Float64 {
        rt::check!((*(*this).base.base.base.data_).should_access_heap(), V8_Fatal, c"data_->should_access_heap()");
        Float64::FromBits(FixedDoubleArray::get_representation(Self::object(this).op_arrow().op_arrow(), i as u32))
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        FixedArrayBase::length(&raw const (*Self::object(this).op_arrow().op_arrow()).base.base)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn SourcePositionTable(this: *const Self, broker: *mut JSHeapBroker) -> Handle_TrustedByteArray {
        JSHeapBroker::CanonicalPersistentHandle_TrustedByteArray(
            broker,
            BytecodeArray::SourcePositionTable(Self::object(this).op_arrow().op_arrow()),
        )
    }

    pub unsafe fn handler_table_address(this: *const Self) -> usize {
        PrimitiveArrayBase_TrustedByteArray_4388::begin(
            BytecodeArray::handler_table(Self::object(this).op_arrow().op_arrow()).op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        ) as usize
    }

    pub unsafe fn handler_table_size(this: *const Self) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*BytecodeArray::handler_table(Self::object(this).op_arrow().op_arrow()).op_arrow()).base.base,
        ))
    }
}

impl AllocationSiteRef {
    pub unsafe fn nested_site(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        MakeRefAssumeMemoryFence_Union_Smi_AllocationSite(
            broker,
            AllocationSite::nested_site(Self::object(this).op_arrow().op_arrow()),
        )
    }

    pub unsafe fn IsSpeculationDisabled(this: *const Self) -> bool {
        AllocationSite::IsSpeculationDisabled(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn PointsToLiteral(this: *const Self) -> bool {
        AllocationSite::PointsToLiteral(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn GetElementsKind(this: *const Self) -> ElementsKind {
        AllocationSite::GetElementsKind(Self::object(this).op_arrow().op_arrow())
    }
}

impl BigIntRef {
    pub unsafe fn AsUint64(this: *const Self) -> usize {
        if (*(*this).base.base.data_).should_access_heap() {
            return BigInt::AsUint64(Self::object(this).op_arrow().op_arrow(), std::ptr::null_mut::<bool>());
        }
        BigIntData::AsUint64(ObjectData::AsBigInt(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn AsInt64(this: *const Self, lossless: *mut bool) -> isize {
        if (*(*this).base.base.data_).should_access_heap() {
            return BigInt::AsInt64(Self::object(this).op_arrow().op_arrow(), lossless);
        }
        BigIntData::AsInt64(ObjectData::AsBigInt(ObjectRef::data(&raw const (*this).base.base)), lossless)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn length(this: *const Self) -> i32 { BytecodeArray::length(Self::object(this).op_arrow().op_arrow()) }

    pub unsafe fn register_count(this: *const Self) -> i32 {
        BytecodeArray::register_count(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        BytecodeArray::parameter_count(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn parameter_count_without_receiver(this: *const Self) -> u16 {
        BytecodeArray::parameter_count_without_receiver(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn max_arguments(this: *const Self) -> u16 {
        BytecodeArray::max_arguments(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn incoming_new_target_or_generator_register(this: *const Self) -> Register {
        BytecodeArray::incoming_new_target_or_generator_register(Self::object(this).op_arrow().op_arrow())
    }
}

impl HeapObjectRef {
    pub unsafe fn map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        if (*(*this).base.data_).should_access_heap() {
            return MakeRef_Map_Tagged_Map(
                broker,
                Cast_Map_Map_Tagged(
                    HeapObject::map(Self::object(this).op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        {
            let mut v_1 = rt::room!(MapRef);
            MapRef::ctor(
                &raw mut v_1,
                HeapObjectData::map(ObjectData::AsHeapObject(ObjectRef::data(this as *const ObjectRef))),
                true,
            );
            v_1
        }
    }
}

impl HeapNumberRef {
    pub unsafe fn value(this: *const Self) -> f64 { HeapNumber::value(Self::object(this).op_arrow().op_arrow()) }

    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        HeapNumber::value_as_bits(Self::object(this).op_arrow().op_arrow())
    }
}

impl ContextCellRef {
    pub unsafe fn state(this: *const Self) -> ContextCell_State {
        ContextCell::state(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn tagged_value(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_JSAny(
            broker,
            ContextCell::tagged_value(Self::object(this).op_arrow().op_arrow()),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn bound_target_function(this: *const Self, broker: *mut JSHeapBroker) -> JSReceiverRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_JSCallable(
            broker,
            JSBoundFunction::bound_target_function(Self::object(this).op_arrow().op_arrow()),
        )
    }

    pub unsafe fn bound_this(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_368b(broker, JSBoundFunction::bound_this(Self::object(this).op_arrow().op_arrow()))
    }

    pub unsafe fn bound_arguments(this: *const Self, broker: *mut JSHeapBroker) -> FixedArrayRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_FixedArray_Tagged_FixedArray(
            broker,
            JSBoundFunction::bound_arguments(Self::object(this).op_arrow().op_arrow()),
        )
    }
}

impl JSDataViewRef {
    pub unsafe fn byte_length(this: *const Self) -> usize {
        JSArrayBufferView::byte_length(&raw const (*Self::object(this).op_arrow().op_arrow()).base.base)
    }
}

impl MapRef {
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::elements_kind(Self::object(this).op_arrow().op_arrow());
        }
        BitField_ElementsKind_2_6_u8::decode(
            MapData::bit_field2(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).base.to_u8(),
        )
    }

    pub unsafe fn is_dictionary_map(this: *const Self) -> bool {
        Map::is_dictionary_map(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_deprecated(this: *const Self) -> bool {
        Map::is_deprecated(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn NumberOfOwnDescriptors(this: *const Self) -> i32 {
        Map::NumberOfOwnDescriptors(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_migration_target(this: *const Self) -> bool {
        Map::is_migration_target(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_prototype_map(this: *const Self) -> bool {
        Map::is_prototype_map(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_extensible(this: *const Self) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::is_extensible(Self::object(this).op_arrow().op_arrow());
        }
        BitField_bool_27_1::decode(
            MapData::bit_field3(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).base.to_u32(),
        )
    }

    pub unsafe fn construction_counter(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::construction_counter(Self::object(this).op_arrow().op_arrow());
        }
        BitField_i32_29_3::decode(
            MapData::bit_field3(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).base.to_u32(),
        )
    }

    pub unsafe fn is_access_check_needed(this: *const Self) -> bool {
        Map::is_access_check_needed(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_callable(this: *const Self) -> bool { Map::is_callable(Self::object(this).op_arrow().op_arrow()) }

    pub unsafe fn has_indexed_interceptor(this: *const Self) -> bool {
        Map::has_indexed_interceptor(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn has_named_interceptor(this: *const Self) -> bool {
        Map::has_named_interceptor(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_constructor(this: *const Self) -> bool {
        Map::is_constructor(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        Map::is_undetectable(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn instance_size(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::instance_size(Self::object(this).op_arrow().op_arrow());
        }
        MapData::instance_size(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn NextFreeFieldStorageLocation(this: *const Self) -> FieldStorageLocation {
        Map::NextFreeFieldStorageLocation(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn UnusedPropertyFields(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::UnusedPropertyFields(Self::object(this).op_arrow().op_arrow());
        }
        MapData::UnusedPropertyFields(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn instance_type(this: *const Self) -> InstanceType {
        Map::instance_type(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::is_abandoned_prototype_map(Self::object(this).op_arrow().op_arrow());
        }
        MapData::is_abandoned_prototype_map(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn boilerplate_properties_count(this: *const Self) -> i32 {
        ObjectBoilerplateDescription::boilerplate_properties_count(Self::object(this).op_arrow().op_arrow())
    }
}

impl PropertyCellRef {
    pub unsafe fn value(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        if (*(*this).base.base.data_).should_access_heap() {
            return MakeRef_Object_Tagged_Object(
                broker,
                Cast_Object_Object_Tagged(
                    PropertyCell::value(Self::object(this).op_arrow().op_arrow()),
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
            return PropertyCell::property_details(Self::object(this).op_arrow().op_arrow());
        }
        PropertyCellData::property_details(ObjectData::AsPropertyCell(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn data(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject(
            broker,
            Cast_HeapObject_RegExpData_Tagged(
                RegExpBoilerplateDescription::data(
                    Self::object(this).op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(JSHeapBroker::isolate(broker)),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn flags(this: *const Self) -> i32 {
        RegExpBoilerplateDescription::flags(Self::object(this).op_arrow().op_arrow())
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn callback(this: *const Self, broker: *mut JSHeapBroker) -> usize {
        FunctionTemplateInfo::callback(
            Self::object(this).op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(JSHeapBroker::isolate(broker)),
        )
    }

    pub unsafe fn callback_data(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        let data = MakeRefAssumeMemoryFence_Object_Tagged_Object(
            broker,
            FunctionTemplateInfo::callback_data(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
        );
        if ObjectRef::IsTheHole(&raw const data) {
            return OptionalObjectRef::new();
        }
        OptionalObjectRef::new_ObjectRef(data)
    }

    pub unsafe fn is_signature_undefined(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        IsUndefined_Tagged_HeapObject(FunctionTemplateInfo::signature(Self::object(this).op_arrow().op_arrow()).base)
    }

    pub unsafe fn accept_any_receiver(this: *const Self) -> bool {
        FunctionTemplateInfo::accept_any_receiver(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn allowed_receiver_instance_type_range_start(this: *const Self) -> i16 {
        FunctionTemplateInfo::allowed_receiver_instance_type_range_start(Self::object(this).op_arrow().op_arrow())
            as i16
    }

    pub unsafe fn allowed_receiver_instance_type_range_end(this: *const Self) -> i16 {
        FunctionTemplateInfo::allowed_receiver_instance_type_range_end(Self::object(this).op_arrow().op_arrow()) as i16
    }

    pub unsafe fn LookupHolderOfExpectedType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        receiver_map: MapRef,
    ) -> HolderLookupResult {
        let not_found =
            HolderLookupResult::new(CallOptimization::kHolderNotFound, OptionalJSObjectRef::new_nullopt_t(nullopt));
        if !MapRef::IsJSObjectMap(&raw const receiver_map)
            || (MapRef::is_access_check_needed(&raw const receiver_map)
                && !FunctionTemplateInfo::accept_any_receiver(Self::object(this).op_arrow().op_arrow()))
        {
            return not_found;
        }
        let mut expected_receiver_type = DirectHandle_FunctionTemplateInfo::new();
        let signature = FunctionTemplateInfo::signature(Self::object(this).op_arrow().op_arrow()).base;
        if IsUndefined_Tagged_HeapObject(signature) {
            return HolderLookupResult::new(
                CallOptimization::kHolderIsReceiver,
                OptionalJSObjectRef::new_nullopt_t(nullopt),
            );
        }
        expected_receiver_type = DirectHandle_FunctionTemplateInfo::new_FunctionTemplateInfo(
            JSHeapBroker::CanonicalPersistentHandle_FunctionTemplateInfo(
                broker,
                Cast_26ba(signature, SourceLocation::CurrentIfDebug()),
            ),
        );
        if FunctionTemplateInfo::IsTemplateFor(
            expected_receiver_type.op_arrow().op_arrow().op_arrow(),
            MapRef::object(&raw const receiver_map).op_deref(),
        ) {
            return HolderLookupResult::new(
                CallOptimization::kHolderIsReceiver,
                OptionalJSObjectRef::new_nullopt_t(nullopt),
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
            expected_receiver_type.op_arrow().op_arrow().op_arrow(),
            HeapObject::map(HeapObjectRef::object(&raw const prototype).op_arrow().op_arrow()),
        ) {
            return not_found;
        }
        rt::check!(ObjectRef::IsJSObject(&raw const prototype.base), V8_Fatal, c"prototype.IsJSObject()");
        HolderLookupResult::new(
            CallOptimization::kHolderFound,
            OptionalJSObjectRef::new_JSObjectRef(ObjectRef::AsJSObject(&raw const prototype.base)),
        )
    }
}

impl ScopeInfoRef {
    pub unsafe fn ContextLength(this: *const Self) -> i32 {
        ScopeInfo::ContextLength(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn ContextHeaderLength(this: *const Self) -> i32 {
        ScopeInfo::ContextHeaderLength(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn FunctionContextSlotIndex(this: *const Self) -> i32 {
        ScopeInfo::FunctionContextSlotIndex(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn ContextLocalMaybeAssignedFlag(this: *const Self, var: i32) -> MaybeAssignedFlag {
        ScopeInfo::ContextLocalMaybeAssignedFlag(Self::object(this).op_arrow().op_arrow(), var)
    }

    pub unsafe fn ContextLocalMode(this: *const Self, var: i32) -> VariableMode {
        ScopeInfo::ContextLocalMode(Self::object(this).op_arrow().op_arrow(), var)
    }

    pub unsafe fn HasContextExtensionSlot(this: *const Self) -> bool {
        ScopeInfo::HasContextExtensionSlot(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn SomeContextHasExtension(this: *const Self) -> bool {
        ScopeInfo::SomeContextHasExtension(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn HasOuterScopeInfo(this: *const Self) -> bool {
        ScopeInfo::HasOuterScopeInfo(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn HasContext(this: *const Self) -> bool {
        ScopeInfo::HasContext(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn HasContextCells(this: *const Self) -> bool {
        ScopeInfo::HasContextCells(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn ClassScopeHasPrivateBrand(this: *const Self) -> bool {
        ScopeInfo::ClassScopeHasPrivateBrand(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn SloppyEvalCanExtendVars(this: *const Self) -> bool {
        ScopeInfo::SloppyEvalCanExtendVars(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn HasAllocatedReceiver(this: *const Self) -> bool {
        ScopeInfo::HasAllocatedReceiver(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType {
        ScopeInfo::scope_type(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn function_kind(this: *const Self) -> FunctionKind {
        ScopeInfo::function_kind(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn ReceiverContextSlotIndex(this: *const Self) -> i32 {
        ScopeInfo::ReceiverContextSlotIndex(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn OuterScopeInfo(this: *const Self, broker: *mut JSHeapBroker) -> Self {
        MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
            broker,
            ScopeInfo::OuterScopeInfo(Self::object(this).op_arrow().op_arrow()),
        )
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn builtin_id(this: *const Self) -> Builtin {
        SharedFunctionInfo::builtin_id(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn GetBytecodeArray(this: *const Self, broker: *mut JSHeapBroker) -> BytecodeArrayRef {
        rt::check!(Self::HasBytecodeArray(this), V8_Fatal, c"HasBytecodeArray()");
        let mut bytecode_array = Tagged_BytecodeArray::new();
        if !JSHeapBroker::IsMainThread(broker) {
            bytecode_array = SharedFunctionInfo::GetBytecodeArray_LocalIsolate(
                Self::object(this).op_arrow().op_arrow(),
                JSHeapBroker::local_isolate(broker),
            );
        } else {
            bytecode_array = SharedFunctionInfo::GetBytecodeArray_Isolate(
                Self::object(this).op_arrow().op_arrow(),
                JSHeapBroker::isolate(broker),
            );
        }
        MakeRefAssumeMemoryFence_BytecodeArray(broker, bytecode_array)
    }

    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        SharedFunctionInfo::function_literal_id(Self::object(this).op_arrow().op_arrow(), kRelaxedLoad)
            == kFunctionLiteralIdTopLevel
    }

    pub unsafe fn HasBuiltinId(this: *const Self) -> bool {
        SharedFunctionInfo::HasBuiltinId(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn HasBytecodeArray(this: *const Self) -> bool {
        SharedFunctionInfo::HasBytecodeArray(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn IsUserJavaScript(this: *const Self) -> bool {
        SharedFunctionInfo::IsUserJavaScript(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn StartPosition(this: *const Self) -> i32 {
        SharedFunctionInfo::StartPosition(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn construct_as_builtin(this: *const Self) -> bool {
        SharedFunctionInfo::construct_as_builtin(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn function_map_index(this: *const Self) -> i32 {
        SharedFunctionInfo::function_map_index(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        SharedFunctionInfo::has_duplicate_parameters(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn has_simple_parameters(this: *const Self) -> bool {
        SharedFunctionInfo::has_simple_parameters(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_compiled(this: *const Self) -> bool {
        SharedFunctionInfo::is_compiled(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        SharedFunctionInfo::kind(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        SharedFunctionInfo::language_mode(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn native(this: *const Self) -> bool {
        SharedFunctionInfo::native(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        SharedFunctionInfo::requires_instance_members_initializer(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn is_eager_inlining_disabled(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if !(*v8_flags.p()).allow_natives_syntax.to_bool() {
            return false;
        }
        ManualOptimizationTable::IsMarkedForDisabledEagerInlining(
            JSHeapBroker::local_isolate_or_isolate(broker),
            Self::object(this).op_deref(),
        )
    }

    pub unsafe fn HasBreakInfo(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if JSHeapBroker::IsMainThread(broker) {
            SharedFunctionInfo::HasBreakInfo(Self::object(this).op_arrow().op_arrow(), JSHeapBroker::isolate(broker))
        } else {
            let local_isolate = JSHeapBroker::local_isolate(broker);
            let mut mutex_guard = rt::room!(MutexGuardIfOffThread_LocalIsolate);
            MutexGuardIfOffThread_LocalIsolate::ctor(
                &raw mut mutex_guard,
                LocalIsolate::shared_function_info_access(local_isolate),
                local_isolate,
            );
            let _mutex_guard = rt::guard(&raw mut mutex_guard);
            SharedFunctionInfo::HasBreakInfo(
                Self::object(this).op_arrow().op_arrow(),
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
                Self::object(this).op_arrow().op_arrow(),
                code_kind,
                JSHeapBroker::isolate(broker),
            )
        } else {
            SharedFunctionInfo::GetInlineability_LocalIsolate(
                Self::object(this).op_arrow().op_arrow(),
                code_kind,
                JSHeapBroker::local_isolate(broker),
            )
        }
    }
}

impl FeedbackCellRef {
    pub unsafe fn value(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        MakeRefAssumeMemoryFence_4c7c(
            broker,
            FeedbackCell::value_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
        )
    }
}

impl MapRef {
    pub unsafe fn GetStrongValue(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> OptionalObjectRef {
        let _cmp = CmpLTImpl_i32_i32(descriptor_index.as_int(), Self::NumberOfOwnDescriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_index.as_int() < NumberOfOwnDescriptors()");
        DescriptorArrayRef::GetStrongValue(&Self::instance_descriptors(this, broker), broker, descriptor_index)
    }

    pub unsafe fn instance_descriptors(this: *const Self, broker: *mut JSHeapBroker) -> DescriptorArrayRef {
        MakeRefAssumeMemoryFence_DescriptorArray_Tagged_DescriptorArray(
            broker,
            Map::instance_descriptors_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
        )
    }

    pub unsafe fn prototype(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        MakeRefAssumeMemoryFence_HeapObject_Tagged_HeapObject(
            broker,
            Cast_HeapObject_JSPrototype_Tagged(
                Map::prototype(Self::object(this).op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn FindRootMap(this: *const Self, broker: *mut JSHeapBroker) -> Self {
        // TODO(solanes, v8:7790): Consider caching the result of the root map.
        MakeRefAssumeMemoryFence_Map_Tagged_Map(broker, Map::FindRootMap(Self::object(this).op_arrow().op_arrow()))
    }

    pub unsafe fn GetConstructor(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        // Keep in sync with Map::GetConstructor.
        let mut current = (*this).base;
        loop {
            // Follow any back pointers.
            let maybe_ctor = TryMakeRef_Object_Tagged_Object(
                broker,
                Map::constructor_or_back_pointer_RelaxedLoadTag(
                    Self::object(&ObjectRef::AsMap(&raw const current.base)).op_arrow().op_arrow(),
                    kRelaxedLoad,
                ),
                GetOrCreateDataFlags::new(),
            );
            if !maybe_ctor.has_value() {
                return OptionalObjectRef::new();
            }
            current =
                ObjectRef::AsHeapObject(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut maybe_ctor.op_arrow()));
            if !ObjectRef::IsMap(&raw const current.base) {
                break;
            }
        }
        if ObjectRef::IsTuple2(&raw const current.base) {
            // Get constructor from the {constructor, non-instance_prototype} tuple.
            return Tuple2Ref::value1(&ObjectRef::AsTuple2(&raw const current.base), broker);
        }
        OptionalObjectRef::new_HeapObjectRef(current)
    }

    pub unsafe fn native_context(this: *const Self, broker: *mut JSHeapBroker) -> NativeContextRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_NativeContext(broker, Map::native_context(Self::object(this).op_arrow().op_arrow()))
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

    pub unsafe fn GetBackPointer(this: *const Self, broker: *mut JSHeapBroker) -> OptionalHeapObjectRef {
        // Keep in sync with Map::GetBackpointer.
        let maybe_bptr = TryMakeRef_Object_Tagged_Object(
            broker,
            Map::constructor_or_back_pointer_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), kRelaxedLoad),
            GetOrCreateDataFlags::new(),
        );
        if !maybe_bptr.has_value() {
            return OptionalHeapObjectRef::new();
        }
        if ObjectRef::IsMap(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut maybe_bptr.op_arrow())) {
            return OptionalHeapObjectRef::new_MapRef(ObjectRef::AsMap(
                OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut maybe_bptr.op_arrow()),
            ));
        }
        OptionalHeapObjectRef::new_HeapObjectRef(JSHeapBroker::undefined_value(broker))
    }
}

impl JSTypedArrayRef {
    pub unsafe fn is_on_heap(this: *const Self) -> bool {
        // Underlying field written 1. during initialization or 2. with release-store.
        JSTypedArray::is_on_heap_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad)
    }

    pub unsafe fn length(this: *const Self, broker: *mut JSHeapBroker) -> usize {
        if MapRef::instance_type(&HeapObjectRef::map(&raw const (*this).base.base.base, broker))
            == JS_DETACHED_TYPED_ARRAY_TYPE
        {
            return 0;
        }
        rt::div(Self::byte_length(this), ElementsKindToByteSize(Self::elements_kind(this, broker)) as usize)
    }

    pub unsafe fn byte_length(this: *const Self) -> usize {
        if JSArrayBuffer::was_detached_AcquireLoadTag(
            JSArrayBufferView::buffer(Self::object(this).op_arrow().op_arrow() as *const JSArrayBufferView).op_arrow(),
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
            JSArrayBufferView::buffer(Self::object(this).op_arrow().op_arrow() as *const JSArrayBufferView).base,
        )
    }

    pub unsafe fn data_ptr(this: *const Self) -> *mut rt::c_void {
        rt::check!(!Self::is_on_heap(this), V8_Fatal, c"!is_on_heap()");
        // Underlying field written 1. during initialization or 2. protected by the
        // is_on_heap release/acquire semantics (external_pointer store happens-before
        // base_pointer store, and this external_pointer load happens-after
        // base_pointer load).
        JSTypedArray::DataPtr(Self::object(this).op_arrow().op_arrow())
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
            return Map::GetConstructorFunctionIndex(Self::object(this).op_arrow().op_arrow());
        }
        MapData::GetConstructorFunctionIndex(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn is_stable(this: *const Self) -> bool {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::is_stable(Self::object(this).op_arrow().op_arrow());
        }
        !MapData::bit_field3(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base))).is_unstable()
    }

    pub unsafe fn CanBeDeprecated(this: *const Self) -> bool {
        Map::CanBeDeprecated(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn CanTransition(this: *const Self) -> bool {
        let type_ = Self::instance_type(this);
        IsJSObject_InstanceType(type_) && !IsMaybeReadOnlyJSObject_InstanceType(type_)
    }

    pub unsafe fn GetInObjectPropertiesStartInWords(this: *const Self) -> u8 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::GetInObjectPropertiesStartInWords(Self::object(this).op_arrow().op_arrow());
        }
        MapData::GetInObjectPropertiesStartInWords(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }

    pub unsafe fn GetInObjectProperties(this: *const Self) -> i32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return Map::GetInObjectProperties(Self::object(this).op_arrow().op_arrow());
        }
        MapData::in_object_properties(ObjectData::AsMap(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl StringRef {
    pub unsafe fn IsExternalString(this: *const Self) -> bool {
        IsExternalString_Tagged_HeapObject(Self::object(this).op_deref().base)
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn c_functions_with_signatures(
        ret: *mut ZoneVector_CFunctionInfoWithDetails,
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) {
        GetCFunctionsWithSignatures(
            ret,
            Cast_FixedArray_FixedArray_Tagged(
                FunctionTemplateInfo::GetCFunctionOverloads(Self::object(this).op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            JSHeapBroker::isolate(broker),
            JSHeapBroker::zone(broker),
        );
    }
}

impl StringRef {
    pub unsafe fn IsSeqString(this: *const Self) -> bool {
        IsSeqString_Tagged_HeapObject(Self::object(this).op_deref().base)
    }
}

impl ContextRef {
    pub unsafe fn scope_info(this: *const Self, broker: *mut JSHeapBroker) -> ScopeInfoRef {
        // The scope_info is immutable after initialization.
        MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
            broker,
            Context::scope_info(Self::object(this).op_arrow().op_arrow()),
        )
    }
}

impl NativeContextRef {
    pub unsafe fn GetFunctionMapFromIndex(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> MapRef {
        let _cmp =
            CmpLTImpl_i32_i32(index, Context::length(Self::object(this).op_arrow().op_arrow() as *const Context));
        rt::check!(_cmp, V8_Fatal, c"index < object()->length()");
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Object_Tagged(
                Context::GetNoCell_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *mut Context,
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
            Cast_JSFunction_JSFunction_Tagged(
                Context::array_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn async_function_object_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::async_function_object_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn bigint_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::bigint_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn block_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::block_context_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn boolean_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::boolean_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn bound_function_with_constructor_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::bound_function_with_constructor_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn bound_function_without_constructor_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::bound_function_without_constructor_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn catch_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::catch_context_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn eval_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::eval_context_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn fast_aliased_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::fast_aliased_arguments_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn function_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::function_context_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn function_prototype_apply(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::function_prototype_apply_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn global_object(this: *const Self, broker: *mut JSHeapBroker) -> JSGlobalObjectRef {
        MakeRefAssumeMemoryFence_JSGlobalObject(
            broker,
            Cast_JSGlobalObject_54d4(
                NativeContext::global_object_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn global_proxy_object(this: *const Self, broker: *mut JSHeapBroker) -> JSGlobalProxyRef {
        MakeRefAssumeMemoryFence_JSGlobalProxy(
            broker,
            Cast_JSGlobalProxy_c5fb(
                Context::global_proxy_object_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_array_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::initial_array_iterator_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_array_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        MakeRefAssumeMemoryFence_JSObject(
            broker,
            Cast_JSObject_JSObject_Tagged(
                Context::initial_array_prototype_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_object_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        MakeRefAssumeMemoryFence_JSObject(
            broker,
            Cast_JSObject_JSObject_Tagged(
                Context::initial_object_prototype_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn initial_string_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::initial_string_iterator_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn iterator_result_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::iterator_result_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_holey_double_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::js_array_holey_double_elements_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_holey_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::js_array_holey_elements_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_holey_smi_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::js_array_holey_smi_elements_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_packed_double_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::js_array_packed_double_elements_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_packed_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::js_array_packed_elements_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn js_array_packed_smi_elements_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::js_array_packed_smi_elements_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn map_key_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::map_key_iterator_map(Self::object(this).op_arrow().op_arrow() as *const Context, kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn map_key_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::map_key_value_iterator_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn map_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::map_value_iterator_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn meta_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::meta_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn number_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::number_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn object_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::object_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn promise_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::promise_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn promise_prototype(this: *const Self, broker: *mut JSHeapBroker) -> JSObjectRef {
        MakeRefAssumeMemoryFence_JSObject(
            broker,
            Cast_JSObject_JSObject_Tagged(
                Context::promise_prototype(Self::object(this).op_arrow().op_arrow() as *const Context, kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn promise_then(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::promise_then_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn regexp_exec_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::regexp_exec_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn regexp_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::regexp_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn script_context_table(this: *const Self, broker: *mut JSHeapBroker) -> ScriptContextTableRef {
        MakeRefAssumeMemoryFence_ScriptContextTable(
            broker,
            Cast_c214(
                Context::script_context_table_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn set_key_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::set_key_value_iterator_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn set_value_iterator_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::set_value_iterator_map(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn sloppy_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::sloppy_arguments_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn slow_object_with_null_prototype_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::slow_object_with_null_prototype_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn strict_arguments_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::strict_arguments_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn string_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::string_function_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
                    kAcquireLoad,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn symbol_function(this: *const Self, broker: *mut JSHeapBroker) -> JSFunctionRef {
        MakeRefAssumeMemoryFence_JSFunction_Tagged_JSFunction(
            broker,
            Cast_JSFunction_JSFunction_Tagged(
                Context::symbol_function(Self::object(this).op_arrow().op_arrow() as *const Context, kAcquireLoad),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    pub unsafe fn with_context_map(this: *const Self, broker: *mut JSHeapBroker) -> MapRef {
        MakeRefAssumeMemoryFence_Map_Tagged_Map(
            broker,
            Cast_Map_Map_Tagged(
                Context::with_context_map_AcquireLoadTag(
                    Self::object(this).op_arrow().op_arrow() as *const Context,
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
    ) -> OptionalJSFunctionRef {
        rt::check!(MapRef::IsPrimitiveMap(&raw const map), V8_Fatal, c"map.IsPrimitiveMap()");
        match MapRef::constructor_function_index(&raw const map) {
            Map::kNoConstructorFunctionIndex => OptionalJSFunctionRef::new_nullopt_t(nullopt),
            52 /* BIGINT_FUNCTION_INDEX */ => OptionalJSFunctionRef::new_JSFunctionRef(Self::bigint_function(this, broker)),
            53 /* BOOLEAN_FUNCTION_INDEX */ => OptionalJSFunctionRef::new_JSFunctionRef(Self::boolean_function(this, broker)),
            165 /* NUMBER_FUNCTION_INDEX */ => OptionalJSFunctionRef::new_JSFunctionRef(Self::number_function(this, broker)),
            224 /* STRING_FUNCTION_INDEX */ => OptionalJSFunctionRef::new_JSFunctionRef(Self::string_function(this, broker)),
            226 /* SYMBOL_FUNCTION_INDEX */ => OptionalJSFunctionRef::new_JSFunctionRef(Self::symbol_function(this, broker)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl ObjectRef {
    pub unsafe fn IsNull(this: *const Self) -> bool { IsNull(Self::object(this).op_deref()) }

    pub unsafe fn IsUndefined(this: *const Self) -> bool { IsUndefined(Self::object(this).op_deref()) }

    pub unsafe fn IsAnyHole(this: *const Self) -> bool { IsAnyHole(Self::object(this).op_deref()) }

    pub unsafe fn IsTheHole(this: *const Self) -> bool { IsTheHole(Self::object(this).op_deref()) }

    pub unsafe fn IsTdzHole(this: *const Self) -> bool { IsTdzHole(Self::object(this).op_deref()) }

    pub unsafe fn IsPropertyCellHole(this: *const Self) -> bool { IsPropertyCellHole(Self::object(this).op_deref()) }

    pub unsafe fn IsHashTableHole(this: *const Self) -> bool { IsHashTableHole(Self::object(this).op_deref()) }

    pub unsafe fn HoleType(this: *const Self) -> HoleType {
        if !IsAnyHole(Self::object(this).op_deref()) {
            return hole_type::kNone;
        }
        if IsTheHole(Self::object(this).op_deref()) {
            return hole_type::kTheHole;
        }
        if IsPropertyCellHole(Self::object(this).op_deref()) {
            return hole_type::kPropertyCellHole;
        }
        if IsHashTableHole(Self::object(this).op_deref()) {
            return hole_type::kHashTableHole;
        }
        if IsPromiseHole(Self::object(this).op_deref()) {
            return hole_type::kPromiseHole;
        }
        if IsTdzHole(Self::object(this).op_deref()) {
            return hole_type::kTdzHole;
        }
        if IsExceptionHole(Self::object(this).op_deref()) {
            return hole_type::kExceptionHole;
        }
        if IsTerminationException(Self::object(this).op_deref()) {
            return hole_type::kTerminationException;
        }
        if IsUninitializedHole(Self::object(this).op_deref()) {
            return hole_type::kUninitializedHole;
        }
        if IsArgumentsMarker(Self::object(this).op_deref()) {
            return hole_type::kArgumentsMarker;
        }
        if IsOptimizedOut(Self::object(this).op_deref()) {
            return hole_type::kOptimizedOut;
        }
        if IsStaleRegister(Self::object(this).op_deref()) {
            return hole_type::kStaleRegister;
        }
        if IsSelfReferenceMarker(Self::object(this).op_deref()) {
            return hole_type::kSelfReferenceMarker;
        }
        if IsBasicBlockCountersMarker(Self::object(this).op_deref()) {
            return hole_type::kBasicBlockCountersMarker;
        }
        hole_type::kNone
    }

    pub unsafe fn IsNullOrUndefined(this: *const Self) -> bool { Self::IsNull(this) || Self::IsUndefined(this) }

    pub unsafe fn IsUndefinedContextCell(this: *const Self) -> bool {
        IsUndefinedContextCell(Self::object(this).op_deref())
    }

    pub unsafe fn TryGetBooleanValue(this: *const Self, broker: *mut JSHeapBroker) -> optional_bool {
        if (*(*this).data_).should_access_heap() {
            return optional_bool::new_bool_0(Object::BooleanValue_Isolate(
                Self::object(this).op_deref(),
                JSHeapBroker::isolate(broker),
            ));
        }
        if Self::IsSmi(this) {
            return optional_bool::new_bool_0(Self::AsSmi(this) != 0);
        }
        HeapObjectData::TryGetBooleanValue(ObjectData::AsHeapObject(Self::data(this)), broker)
    }

    pub unsafe fn OddballToNumber(this: *const Self, broker: *mut JSHeapBroker) -> Maybe_f64 {
        let type_ = MapRef::oddball_type(&HeapObjectRef::map(&Self::AsHeapObject(this), broker), broker);
        match type_ {
            oddball_type::kBoolean => {
                let true_ref = JSHeapBroker::true_value(broker).base;
                if Self::equals(this, true_ref) { Just_f64_148(1.0) } else { Just_f64_148(0.0) }
            }
            oddball_type::kUndefined => Just_f64_148(f64::NAN),
            oddball_type::kNull => Just_f64_148(0.0),
            _ => Nothing_f64(),
        }
    }

    pub unsafe fn should_access_heap(this: *const Self) -> bool { (*Self::data(this)).should_access_heap() }

    pub unsafe fn is_read_only(this: *const Self) -> bool {
        (*Self::data(this)).kind() == kUnserializedReadOnlyHeapObject
    }
}

impl JSProxyRef {
    // TODO(leszeks): Could/should these use the BIMODAL_ACCESSORS macro?
    pub unsafe fn GetTarget(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_JSPrototype(
            broker,
            JSProxy::target(Self::object(this).op_arrow().op_arrow()),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn GetHandler(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_JSPrototype(
            broker,
            JSProxy::handler(Self::object(this).op_arrow().op_arrow()),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn is_revocable(this: *const Self) -> bool {
        JSProxy::is_revocable(Self::object(this).op_arrow().op_arrow())
    }
}

impl JSObjectRef {
    pub unsafe fn GetOwnConstantElement(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements_ref: FixedArrayBaseRef,
        index: u32,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalObjectRef {
        let mut maybe_element = Self::GetOwnConstantElementFromHeap(
            this,
            broker,
            FixedArrayBaseRef::object(&raw const elements_ref).op_deref(),
            MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base, broker)),
            index,
        );
        if !maybe_element.base.base.base.base.base.has_value() {
            return OptionalObjectRef::new();
        }
        let result = TryMakeRef_Object_Tagged_Object(
            broker,
            *optional_Tagged_Object::value(&raw mut maybe_element),
            GetOrCreateDataFlags::new(),
        );
        if result.has_value() {
            CompilationDependencies::DependOnOwnConstantElement(dependencies, *this, index, result.op_deref());
        }
        result
    }

    pub unsafe fn GetOwnConstantElementFromHeap(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements: Tagged_FixedArrayBase,
        elements_kind: ElementsKind,
        index: u32,
    ) -> optional_Tagged_Object {
        let holder = DirectHandle_JSObject::new_JSObject(Self::object(this));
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
        if IsJSArray_Tagged_HeapObject(holder.op_deref().base) {
            let array_length_obj = JSArray::length_RelaxedLoadTag(
                Cast_JSArray_JSObject_Tagged(holder.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                kRelaxedLoad,
            )
            .base;
            if !IsSmi_Tagged_Object(array_length_obj) {
                // Can't safely read into HeapNumber objects without atomic semantics
                // (relaxed would be sufficient due to the guarantees above).
                return optional_Tagged_Object::new();
            }
            let mut array_length: u32 = 0;
            if !Object::ToArrayLength(array_length_obj, &raw mut array_length) {
                return optional_Tagged_Object::new();
            }
            // See also ElementsAccessorBase::GetMaxIndex.
            if index >= array_length {
                return optional_Tagged_Object::new();
            }
        }
        let mut maybe_element = Tagged_Object::new();
        let result = ConcurrentLookupIterator::TryGetOwnConstantElement(
            &raw mut maybe_element,
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate(broker),
            holder.op_deref(),
            elements,
            elements_kind,
            index as usize,
        );
        if result as i32 == ConcurrentLookupIterator::kGaveUp as i32 {
            if JSHeapBroker::tracing_enabled(broker) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_41f9f(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_90ec3(op_shl_StdoutStream_u32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_44d40(op_shl_StdoutStream_JSObjectRef_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_67ee3(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(op_shl_StdoutStream_string_0(t_1.live(), {
                        JSHeapBroker::Trace(t_2.p(), broker);
                        t_2.live()
                    }), c"Missing ".as_ptr() as *const [i8; 9]), c"JSObject::GetOwnConstantElement on ".as_ptr() as *const [i8; 36]), *this), c" at index ".as_ptr() as *const [i8; 11]), index), c" (".as_ptr() as *const [i8; 3]), c"../../src/compiler/heap-refs.cc".as_ptr() as *const [i8; 32]), c":".as_ptr() as *const [i8; 2]), 2363), c")".as_ptr() as *const [i8; 2]) as *mut ostream, Some(endl_i8_char_traits_i8))
                };
            }
            return optional_Tagged_Object::new();
        } else if result as i32 == ConcurrentLookupIterator::kNotPresent as i32 {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(maybe_element)
    }

    pub unsafe fn GetOwnFastConstantDataProperty(
        this: *const Self,
        broker: *mut JSHeapBroker,
        field_representation: Representation,
        index: FieldIndex,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalObjectRef {
        let mut constant = GetOwnFastConstantDataPropertyFromHeap(broker, *this, field_representation, index);
        if !constant.to_bool() {
            return OptionalObjectRef::new();
        }
        let result = TryMakeRef_Object(
            broker,
            JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
                broker,
                *optional_Tagged_Object::value(&raw mut constant),
            ),
            GetOrCreateDataFlags::new(),
        );
        if !result.has_value() {
            return OptionalObjectRef::new();
        }
        CompilationDependencies::DependOnOwnConstantDataProperty(
            dependencies,
            *this,
            HeapObjectRef::map(&raw const (*this).base.base, broker),
            index,
            result.op_deref(),
        );
        result
    }

    pub unsafe fn GetOwnFastConstantDoubleProperty(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: FieldIndex,
        dependencies: *mut CompilationDependencies,
    ) -> optional_Float64 {
        let mut constant = GetOwnFastConstantDataPropertyFromHeap(broker, *this, Representation::Double(), index);
        if !constant.to_bool() {
            return optional_Float64::new();
        }
        let unboxed_value = Float64::FromBits(RacyReadHeapNumberBits(Cast_HeapNumber_Object_Tagged(
            *optional_Tagged_Object::value(&raw mut constant),
            SourceLocation::CurrentIfDebug(),
        )));
        CompilationDependencies::DependOnOwnConstantDoubleProperty(
            dependencies,
            *this,
            HeapObjectRef::map(&raw const (*this).base.base, broker),
            index,
            unboxed_value,
        );
        optional_Float64::new_Float64_0(unboxed_value)
    }

    pub unsafe fn GetOwnDictionaryProperty(
        this: *const Self,
        broker: *mut JSHeapBroker,
        index: InternalIndex,
        dependencies: *mut CompilationDependencies,
    ) -> OptionalObjectRef {
        rt::check!(index.is_found(), V8_Fatal, c"index.is_found()");
        let result =
            GetOwnDictionaryPropertyFromHeap(broker, DirectHandle_JSObject::new_JSObject(Self::object(this)), index);
        if result.has_value() {
            CompilationDependencies::DependOnOwnConstantDictionaryProperty(
                dependencies,
                *this,
                index,
                result.op_deref(),
            );
        }
        result
    }
}

impl JSArrayRef {
    pub unsafe fn GetBoilerplateLength(this: *const Self, broker: *mut JSHeapBroker) -> ObjectRef {
        // Safe to read concurrently because:
        // - boilerplates are immutable after initialization.
        // - boilerplates are published into the feedback vector.
        // These facts also mean we can expect a valid value.
        Self::length_unsafe(this, broker).value()
    }

    pub unsafe fn length_unsafe(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_Number(
            broker,
            JSArray::length_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), kRelaxedLoad),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn GetOwnCowElement(
        this: *const Self,
        broker: *mut JSHeapBroker,
        elements_ref: FixedArrayBaseRef,
        index: u32,
    ) -> OptionalObjectRef {
        // Due to concurrency, the kind read here may not be consistent with
        // `elements_ref`. The caller has to guarantee consistency at runtime by
        // other means (e.g. through a runtime equality check or a compilation
        // dependency).
        let elements_kind = MapRef::elements_kind(&HeapObjectRef::map(&raw const (*this).base.base.base, broker));
        // We only inspect fixed COW arrays, which may only occur for fast
        // smi/objects elements kinds.
        if !IsSmiOrObjectElementsKind(elements_kind) {
            return OptionalObjectRef::new();
        }
        if !MapRef::IsFixedCowArrayMap(&HeapObjectRef::map(&raw const elements_ref.base, broker), broker) {
            return OptionalObjectRef::new();
        }
        // As the name says, the `length` read here is unsafe and may not match
        // `elements`. We rely on the invariant that any `length` change will
        // also result in an `elements` change to make this safe. The `elements`
        // consistency check in the caller thus also guards the value of `length`.
        let length_ref = Self::length_unsafe(this, broker);
        if !length_ref.has_value() {
            return OptionalObjectRef::new();
        }
        // Likewise we only deal with smi lengths.
        if !ObjectRef::IsSmi(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut length_ref.op_arrow())) {
            return OptionalObjectRef::new();
        }
        let mut result = ConcurrentLookupIterator::TryGetOwnCowElement(
            JSHeapBroker::isolate(broker),
            FixedArrayRef::object(&ObjectRef::AsFixedArray(&raw const elements_ref.base.base)).op_deref(),
            elements_kind,
            ObjectRef::AsSmi(OptionalObjectRef_ArrowOperatorHelper::op_arrow(&mut length_ref.op_arrow())),
            index as usize,
        );
        if !result.base.base.base.base.base.has_value() {
            return OptionalObjectRef::new();
        }
        TryMakeRef_Object_Tagged_Object(
            broker,
            *optional_Tagged_Object::value(&raw mut result),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl SourceTextModuleRef {
    pub unsafe fn GetCell(this: *const Self, broker: *mut JSHeapBroker, cell_index: i32) -> OptionalCellRef {
        TryMakeRef_Cell_Tagged_Cell(
            broker,
            SourceTextModule::GetCell(Self::object(this).op_arrow().op_arrow(), cell_index),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn import_meta(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_Union_TheHole_JSObject(
            broker,
            SourceTextModule::import_meta(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl Tuple2Ref {
    pub unsafe fn value1(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_Object_Tagged_Object(
            broker,
            Tuple2::value1_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), kRelaxedLoad),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn value2(this: *const Self, broker: *mut JSHeapBroker) -> OptionalObjectRef {
        TryMakeRef_Object_Tagged_Object(
            broker,
            Tuple2::value2_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), kRelaxedLoad),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl HeapObjectRef {
    pub unsafe fn map_direct_read(this: *const Self, broker: *mut JSHeapBroker) -> OptionalMapRef {
        TryMakeRef_Map_Tagged_Map(
            broker,
            HeapObject::map_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
            GetOrCreateDataFlags::new_GetOrCreateDataFlag(kAssumeMemoryFence),
        )
    }
}

pub unsafe fn GetOddballType(isolate: *mut Isolate, map: Tagged_Map) -> OddballType {
    if Map::instance_type(map.op_arrow()) != ODDBALL_TYPE {
        return oddball_type::kNone;
    }
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    if map.base.base.op_eq_1_usize(roots.undefined_map().base.base.base) {
        return oddball_type::kUndefined;
    }
    if map.base.base.op_eq_1_usize(roots.null_map().base.base.base) {
        return oddball_type::kNull;
    }
    if map.base.base.op_eq_1_usize(roots.boolean_map().base.base.base) {
        return oddball_type::kBoolean;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl HeapObjectRef {
    pub unsafe fn GetHeapObjectType(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectType {
        if (*(*this).base.data_).should_access_heap() {
            let map = HeapObject::map(
                Cast_HeapObject_HeapObject_Handle(Self::object(this), SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow(),
            );
            let mut flags = base_Flags_Flag_u8_4d7a8::new(0);
            if Map::is_undetectable(map.op_arrow()) {
                base_Flags_Flag_u8_4d7a8::op_or_assign(&raw mut flags, HeapObjectType::kUndetectable);
            }
            if Map::is_callable(map.op_arrow()) {
                base_Flags_Flag_u8_4d7a8::op_or_assign(&raw mut flags, HeapObjectType::kCallable);
            }
            return HeapObjectType::new(
                Map::instance_type(map.op_arrow()),
                Map::elements_kind(map.op_arrow()),
                flags,
                GetOddballType(JSHeapBroker::isolate(broker), map),
                ObjectRef::HoleType(this as *const ObjectRef),
            );
        }
        let mut flags = base_Flags_Flag_u8_4d7a8::new(0);
        if MapRef::is_undetectable(&Self::map(this, broker)) {
            base_Flags_Flag_u8_4d7a8::op_or_assign(&raw mut flags, HeapObjectType::kUndetectable);
        }
        if MapRef::is_callable(&Self::map(this, broker)) {
            base_Flags_Flag_u8_4d7a8::op_or_assign(&raw mut flags, HeapObjectType::kCallable);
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
    pub unsafe fn boilerplate(this: *const Self, broker: *mut JSHeapBroker) -> OptionalJSObjectRef {
        if !Self::PointsToLiteral(this) {
            return OptionalJSObjectRef::new();
        }
        TryMakeRef_JSObject_Tagged_JSObject(
            broker,
            AllocationSite::boilerplate_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl JSObjectRef {
    pub unsafe fn elements(
        this: *const Self,
        broker: *mut JSHeapBroker,
        tag: RelaxedLoadTag,
    ) -> OptionalFixedArrayBaseRef {
        TryMakeRef_FixedArrayBase(
            broker,
            JSObject::elements_RelaxedLoadTag(Self::object(this).op_arrow().op_arrow(), tag),
            GetOrCreateDataFlags::new(),
        )
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn length(this: *const Self) -> u32 {
        if (*(*this).base.base.data_).should_access_heap() {
            return *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                Self::object(this).op_arrow().op_arrow(),
            ));
        }
        FixedArrayBaseData::length(ObjectData::AsFixedArrayBase(ObjectRef::data(&raw const (*this).base.base)))
    }
}

impl DescriptorArrayRef {
    pub unsafe fn GetPropertyDetails(this: *const Self, descriptor_index: InternalIndex) -> PropertyDetails {
        DescriptorArray::GetDetails(Self::object(this).op_arrow().op_arrow(), descriptor_index)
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
            DescriptorArray::GetKey(Self::object(this).op_arrow().op_arrow(), descriptor_index),
        );
        rt::check!(NameRef::IsUniqueName(&raw const result), V8_Fatal, c"result.IsUniqueName()");
        result
    }

    pub unsafe fn GetStrongValue(
        this: *const Self,
        broker: *mut JSHeapBroker,
        descriptor_index: InternalIndex,
    ) -> OptionalObjectRef {
        let mut heap_object = Tagged_HeapObject::new();
        if !DescriptorArray::GetValue(Self::object(this).op_arrow().op_arrow(), descriptor_index)
            .base
            .GetHeapObjectIfStrong(&raw mut heap_object)
        {
            return OptionalObjectRef::new();
        }
        // Since the descriptors in the descriptor array can be changed in-place
        // via DescriptorArray::Replace, we might get a value that we haven't seen
        // before.
        OptionalObjectRef::new_HeapObjectRef_OptionalHeapObjectRef(TryMakeRef_HeapObject_Tagged_HeapObject(
            broker,
            heap_object,
            GetOrCreateDataFlags::new(),
        ))
    }
}

impl FeedbackCellRef {
    pub unsafe fn feedback_vector(this: *const Self, broker: *mut JSHeapBroker) -> OptionalFeedbackVectorRef {
        let contents = Self::value(this, broker);
        if !ObjectRef::IsFeedbackVector(&raw const contents) {
            return OptionalFeedbackVectorRef::new();
        }
        OptionalFeedbackVectorRef::new_FeedbackVectorRef(ObjectRef::AsFeedbackVector(&raw const contents))
    }

    pub unsafe fn shared_function_info(this: *const Self, broker: *mut JSHeapBroker) -> OptionalSharedFunctionInfoRef {
        let vector = Self::feedback_vector(this, broker);
        if !vector.has_value() {
            return OptionalSharedFunctionInfoRef::new();
        }
        OptionalSharedFunctionInfoRef::new_SharedFunctionInfoRef(FeedbackVectorRef::shared_function_info(
            OptionalFeedbackVectorRef_ArrowOperatorHelper::op_arrow(&mut vector.op_arrow()),
            broker,
        ))
    }

    pub unsafe fn dispatch_handle(this: *const Self) -> JSDispatchHandle {
        FeedbackCell::dispatch_handle(Self::object(this).op_arrow().op_arrow())
    }
}

impl FeedbackVectorRef {
    pub unsafe fn shared_function_info(this: *const Self, broker: *mut JSHeapBroker) -> SharedFunctionInfoRef {
        // Immutable after initialization.
        MakeRefAssumeMemoryFence_SharedFunctionInfo_Tagged_SharedFunctionInfo(
            broker,
            FeedbackVector::shared_function_info(Self::object(this).op_arrow().op_arrow()),
        )
    }
}

impl NameRef {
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
    pub unsafe fn object(this: *const Self) -> Handle_Object { (*(*this).data_).object() }
}

impl AccessorInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle_AccessorInfo {
        Handle_AccessorInfo::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl AllocationSiteRef {
    pub unsafe fn object(this: *const Self) -> Handle_AllocationSite {
        Handle_AllocationSite::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ArrayBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle_ArrayBoilerplateDescription {
        Handle_ArrayBoilerplateDescription::new_usize_ptr(
            (*(*this).base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl BigIntRef {
    pub unsafe fn object(this: *const Self) -> Handle_BigInt {
        Handle_BigInt::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl BytecodeArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_BytecodeArray {
        Handle_BytecodeArray::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl CellRef {
    pub unsafe fn object(this: *const Self) -> Handle_Cell {
        Handle_Cell::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl CodeRef {
    pub unsafe fn object(this: *const Self) -> Handle_Code {
        Handle_Code::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ContextCellRef {
    pub unsafe fn object(this: *const Self) -> Handle_ContextCell {
        Handle_ContextCell::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ContextRef {
    pub unsafe fn object(this: *const Self) -> Handle_Context {
        Handle_Context::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl DataHandlerRef {
    pub unsafe fn object(this: *const Self) -> Handle_DataHandler {
        Handle_DataHandler::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl DescriptorArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_DescriptorArray {
        Handle_DescriptorArray::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FeedbackCellRef {
    pub unsafe fn object(this: *const Self) -> Handle_FeedbackCell {
        Handle_FeedbackCell::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FeedbackVectorRef {
    pub unsafe fn object(this: *const Self) -> Handle_FeedbackVector {
        Handle_FeedbackVector::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FixedArrayBaseRef {
    pub unsafe fn object(this: *const Self) -> Handle_FixedArrayBase {
        Handle_FixedArrayBase::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl FixedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl FixedDoubleArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_FixedDoubleArray {
        Handle_FixedDoubleArray::new((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl FunctionTemplateInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle_FunctionTemplateInfo {
        Handle_FunctionTemplateInfo::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl HeapNumberRef {
    pub unsafe fn object(this: *const Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl HeapObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle_HeapObject {
        Handle_HeapObject::new_usize_ptr((*(*this).base.data_).object().base.address() as *mut usize)
    }
}

impl InternalizedStringRef {
    pub unsafe fn object(this: *const Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSArray {
        Handle_JSArray::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSBoundFunctionRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSBoundFunction {
        Handle_JSBoundFunction::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSDataViewRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSDataView {
        Handle_JSDataView::new((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSFunctionRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSFunction {
        Handle_JSFunction::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSFunctionWithPrototypeRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSFunctionWithPrototype {
        Handle_JSFunctionWithPrototype::new(
            (*(*this).base.base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSFunctionWithoutPrototypeRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSFunctionWithoutPrototype {
        Handle_JSFunctionWithoutPrototype::new(
            (*(*this).base.base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSGlobalObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSGlobalObject {
        Handle_JSGlobalObject::new((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSGlobalProxyRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSGlobalProxy {
        Handle_JSGlobalProxy::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSObjectRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSObject {
        Handle_JSObject::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSPrimitiveWrapperRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSPrimitiveWrapper {
        Handle_JSPrimitiveWrapper::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl JSProxyRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSProxy {
        Handle_JSProxy::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSReceiverRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSReceiver {
        Handle_JSReceiver::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl JSTypedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_JSTypedArray {
        Handle_JSTypedArray::new_usize_ptr((*(*this).base.base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl MapRef {
    pub unsafe fn object(this: *const Self) -> Handle_Map {
        Handle_Map::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl NameRef {
    pub unsafe fn object(this: *const Self) -> Handle_Name {
        Handle_Name::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl NativeContextRef {
    pub unsafe fn object(this: *const Self) -> Handle_NativeContext {
        Handle_NativeContext::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl ObjectBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle_ObjectBoilerplateDescription {
        Handle_ObjectBoilerplateDescription::new_usize_ptr(
            (*(*this).base.base.base.base.data_).object().base.address() as *mut usize
        )
    }
}

impl PropertyCellRef {
    pub unsafe fn object(this: *const Self) -> Handle_PropertyCell {
        Handle_PropertyCell::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl RegExpBoilerplateDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle_RegExpBoilerplateDescription {
        Handle_RegExpBoilerplateDescription::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ScopeInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ScriptContextTableRef {
    pub unsafe fn object(this: *const Self) -> Handle_ScriptContextTable {
        Handle_ScriptContextTable::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn object(this: *const Self) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl SourceTextModuleRef {
    pub unsafe fn object(this: *const Self) -> Handle_SourceTextModule {
        Handle_SourceTextModule::new_usize_ptr((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl StringRef {
    pub unsafe fn object(this: *const Self) -> Handle_String_ {
        Handle_String_::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl SymbolRef {
    pub unsafe fn object(this: *const Self) -> Handle_Symbol {
        Handle_Symbol::new_usize_ptr((*(*this).base.base.base.data_).object().base.address() as *mut usize)
    }
}

impl TemplateObjectDescriptionRef {
    pub unsafe fn object(this: *const Self) -> Handle_TemplateObjectDescription {
        Handle_TemplateObjectDescription::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl Tuple2Ref {
    pub unsafe fn object(this: *const Self) -> Handle_Tuple2 {
        Handle_Tuple2::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl UninitializedHeapNumberRef {
    pub unsafe fn object(this: *const Self) -> Handle_UninitializedHeapNumber {
        Handle_UninitializedHeapNumber::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl WeakHomomorphicFixedArrayRef {
    pub unsafe fn object(this: *const Self) -> Handle_WeakHomomorphicFixedArray {
        Handle_WeakHomomorphicFixedArray::new((*(*this).base.base.data_).object().base.address() as *mut usize)
    }
}

impl ObjectRef {
    pub unsafe fn data(this: *const Self) -> *mut ObjectData { (*this).data_ }
}

impl JSFunctionRef {
    pub unsafe fn has_initial_map(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return JSFunction::has_initial_map(Self::object(this).op_arrow().op_arrow());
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
            return JSFunction::has_instance_prototype(Self::object(this).op_arrow().op_arrow());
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
            return JSFunction::PrototypeRequiresRuntimeLookup(Self::object(this).op_arrow().op_arrow());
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
                Cast_Map_Map_Tagged(
                    JSFunction::initial_map(Self::object(this).op_arrow().op_arrow()),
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
            let mut v_1 = rt::room!(MapRef);
            MapRef::ctor(
                &raw mut v_1,
                JSFunctionData::initial_map(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))) as *mut ObjectData,
                true,
            );
            v_1
        }
    }

    pub unsafe fn instance_prototype(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_HeapObject_Tagged_HeapObject(
                broker,
                Cast_HeapObject_JSReceiver_Tagged(
                    JSFunction::instance_prototype(Self::object(this).op_arrow().op_arrow()),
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
            let mut v_1 = rt::room!(HeapObjectRef);
            HeapObjectRef::ctor(
                &raw mut v_1,
                JSFunctionData::instance_prototype(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            v_1
        }
    }

    pub unsafe fn raw_feedback_cell(this: *const Self, broker: *mut JSHeapBroker) -> FeedbackCellRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_FeedbackCell_Tagged_FeedbackCell(
                broker,
                Cast_FeedbackCell_FeedbackCell_Tagged(
                    JSFunction::raw_feedback_cell(Self::object(this).op_arrow().op_arrow()),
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
            let mut v_1 = rt::room!(FeedbackCellRef);
            FeedbackCellRef::ctor(
                &raw mut v_1,
                JSFunctionData::raw_feedback_cell(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            v_1
        }
    }

    pub unsafe fn context(this: *const Self, broker: *mut JSHeapBroker) -> ContextRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_Context_Tagged_Context(
                broker,
                Cast_Context_Context_Tagged(
                    JSFunction::context(Self::object(this).op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        {
            let mut v_1 = rt::room!(ContextRef);
            ContextRef::ctor(
                &raw mut v_1,
                JSFunctionData::context(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            v_1
        }
    }

    pub unsafe fn shared(this: *const Self, broker: *mut JSHeapBroker) -> SharedFunctionInfoRef {
        if (*(*this).base.base.base.base.data_).should_access_heap() {
            return MakeRef_SharedFunctionInfo_Tagged_SharedFunctionInfo(
                broker,
                Cast_9f6d(
                    JSFunction::shared(Self::object(this).op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
        {
            let mut v_1 = rt::room!(SharedFunctionInfoRef);
            SharedFunctionInfoRef::ctor(
                &raw mut v_1,
                JSFunctionData::shared(ObjectData::AsJSFunction(ObjectRef::data(
                    &raw const (*this).base.base.base.base,
                ))),
                true,
            );
            v_1
        }
    }

    pub unsafe fn dispatch_handle(this: *const Self) -> JSDispatchHandle {
        JSFunction::dispatch_handle(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn code(this: *const Self, broker: *mut JSHeapBroker) -> OptionalCodeRef {
        TryMakeRef_Code(
            broker,
            JSFunction::code(
                Self::object(this).op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(JSHeapBroker::isolate(broker)),
            ),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn native_context(this: *const Self, broker: *mut JSHeapBroker) -> NativeContextRef {
        MakeRefAssumeMemoryFence_NativeContext(
            broker,
            Context::native_context(ContextRef::object(&Self::context(this, broker)).op_arrow().op_arrow()),
        )
    }
}

impl SharedFunctionInfoRef {
    pub unsafe fn function_template_info(
        this: *const Self,
        broker: *mut JSHeapBroker,
    ) -> OptionalFunctionTemplateInfoRef {
        if !SharedFunctionInfo::IsApiFunction(Self::object(this).op_arrow().op_arrow()) {
            return OptionalFunctionTemplateInfoRef::new();
        }
        TryMakeRef_FunctionTemplateInfo(
            broker,
            SharedFunctionInfo::api_func_data(Self::object(this).op_arrow().op_arrow()),
            GetOrCreateDataFlags::new(),
        )
    }

    pub unsafe fn context_header_size(this: *const Self) -> i32 {
        ScopeInfo::ContextHeaderLength(
            SharedFunctionInfo::scope_info(Self::object(this).op_arrow().op_arrow()).op_arrow(),
        )
    }

    pub unsafe fn context_parameters_start(this: *const Self) -> i32 {
        ScopeInfo::ParametersStartIndex(
            SharedFunctionInfo::scope_info(Self::object(this).op_arrow().op_arrow()).op_arrow(),
        )
    }

    pub unsafe fn scope_info(this: *const Self, broker: *mut JSHeapBroker) -> ScopeInfoRef {
        MakeRefAssumeMemoryFence_ScopeInfo_Tagged_ScopeInfo(
            broker,
            SharedFunctionInfo::scope_info_AcquireLoadTag(Self::object(this).op_arrow().op_arrow(), kAcquireLoad),
        )
    }

    pub unsafe fn internal_formal_parameter_count_with_receiver_deprecated(this: *const Self) -> i32 {
        SharedFunctionInfo::internal_formal_parameter_count_with_receiver(Self::object(this).op_arrow().op_arrow())
            as i32
    }

    pub unsafe fn internal_formal_parameter_count_without_receiver_deprecated(this: *const Self) -> i32 {
        SharedFunctionInfo::internal_formal_parameter_count_without_receiver(Self::object(this).op_arrow().op_arrow())
            as i32
    }
}

impl JSObjectRef {
    pub unsafe fn GetObjectCreateMap(this: *const Self, broker: *mut JSHeapBroker) -> OptionalMapRef {
        let map_ref = HeapObjectRef::map(&raw const (*this).base.base, broker);
        // Note: implemented as an acquire-load.
        if !MapRef::is_prototype_map(&raw const map_ref) {
            return OptionalMapRef::new();
        }
        let native_context = JSHeapBroker::target_native_context(broker);
        if !MapRef::BelongsToSameNativeContextAs(&raw const map_ref, broker, native_context.base) {
            return OptionalMapRef::new();
        }
        let maybe_proto_info = DirectHandle_Object::new_a91c(JSHeapBroker::CanonicalPersistentHandle_2dde(
            broker,
            Map::prototype_info_AcquireLoadTag(MapRef::object(&raw const map_ref).op_arrow().op_arrow(), kAcquireLoad),
        ));
        if !crate::src::objects::heap_object::IsPrototypeInfo(maybe_proto_info.op_deref()) {
            return OptionalMapRef::new();
        }
        let maybe_object_create_map = PrototypeInfo::ObjectCreateMap(
            Cast_PrototypeInfo_1257(maybe_proto_info, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
            kAcquireLoad,
        );
        if !maybe_object_create_map.base.IsWeak() {
            return OptionalMapRef::new();
        }
        let mut object_create_map = rt::room!(MapRef);
        MapRef::ctor(
            &raw mut object_create_map,
            JSHeapBroker::GetOrCreateData_HeapObject(
                broker,
                maybe_object_create_map.base.GetHeapObjectAssumeWeak(),
                GetOrCreateDataFlags::new_GetOrCreateDataFlag(kAssumeMemoryFence),
            ),
            true,
        );
        // A JSGlobalProxy might have navigated concurrently on the main thread and
        // populated PrototypeInfo with a map from a different native context.
        if !MapRef::BelongsToSameNativeContextAs(&raw const object_create_map, broker, native_context.base) {
            return OptionalMapRef::new();
        }
        if MapRef::IsJSGlobalProxyMap(&raw const map_ref) {
            // Subscribe to map changes on the global proxy so that if it detaches or
            // navigates to another context, the optimized code is deoptimized and stops
            // using the pre-navigation ObjectCreateMap.
            if !MapRef::is_stable(&raw const map_ref) {
                return OptionalMapRef::new();
            }
            CompilationDependencies::DependOnStableMap(JSHeapBroker::dependencies(broker), map_ref);
        }
        OptionalMapRef::new_MapRef(object_create_map)
    }

    pub unsafe fn IsArrayOrObjectPrototype(this: *const Self, broker: *mut JSHeapBroker) -> bool {
        let map = HeapObjectRef::map(&raw const (*this).base.base, broker);
        if MapRef::instance_type(&raw const map) == JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        // Keep in sync with Isolate::IsInCreationContext:
        let metamap = HeapObjectRef::map(&raw const map.base, broker);
        // Filter out native-context independent objects.
        if MapRef::object(&raw const metamap)
            .op_deref()
            .base
            .base
            .op_eq_1_usize(GetReadOnlyRoots().meta_map().base.base.base)
        {
            return false;
        }
        let native_context =
            OptionalNativeContextRef::new_NativeContextRef(MapRef::native_context(&raw const metamap, broker));
        if !native_context.has_value() {
            return false;
        }
        ObjectRef::equals(
            &NativeContextRef::initial_array_prototype(
                OptionalNativeContextRef_ArrowOperatorHelper::op_arrow(&mut native_context.op_arrow()),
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
            JSHeapBroker::mode(broker) as i32 == JSHeapBroker::kSerializing as i32
                || JSHeapBroker::mode(broker) as i32 == JSHeapBroker::kSerialized as i32,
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
    pub unsafe fn GetPropertyCell(
        this: *const Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        access_mode: AccessMode,
    ) -> OptionalPropertyCellRef {
        let mut maybe_cell = ConcurrentLookupIterator::TryGetPropertyCell(
            JSHeapBroker::isolate(broker),
            JSHeapBroker::local_isolate_or_isolate(broker),
            DirectHandle_JSGlobalObject::new_JSGlobalObject(Self::object(&NativeContextRef::global_object(
                &JSHeapBroker::target_native_context(broker),
                broker,
            ))),
            DirectHandle_Name::new_Name(NameRef::object(&raw const name)),
            if access_mode == access_mode::kLoad {
                concurrent_lookup_iterator_search_cached_property::kYes
            } else {
                concurrent_lookup_iterator_search_cached_property::kNo
            },
        );
        if !maybe_cell.base.base.base.base.base.has_value() {
            return OptionalPropertyCellRef::new();
        }
        TryMakeRef_PropertyCell_Tagged_PropertyCell(
            broker,
            *optional_Tagged_PropertyCell::op_deref(&raw mut maybe_cell),
            GetOrCreateDataFlags::new(),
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
        let code: Tagged_Code = Self::object(this).op_deref();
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
        DataHandler::data_field_count(Self::object(this).op_arrow().op_arrow())
    }

    pub unsafe fn data(this: *const Self, broker: *mut JSHeapBroker, index: i32) -> OptionalObjectRef {
        let array_index: i32 = index.wrapping_sub(1);
        let data_val = TaggedMember_MaybeObject::Relaxed_Load(
            (DataHandler::data(Self::object(this).op_arrow().op_arrow()) as *mut TaggedMember_MaybeObject)
                .offset(array_index as isize),
        );
        if data_val.base.IsSmi() {
            return OptionalObjectRef::new_ObjectRef(MakeRefAssumeMemoryFence_Smi(
                broker,
                Cast_Smi_MaybeObject_Tagged(data_val, SourceLocation::CurrentIfDebug()),
            ));
        }
        let mut heap_object = Tagged_HeapObject::new();
        if data_val.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
            return TryMakeRef_Object_Tagged_Object(
                broker,
                Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
                GetOrCreateDataFlags::new_GetOrCreateDataFlag(kAssumeMemoryFence),
            );
        }
        OptionalObjectRef::new_nullopt_t(nullopt)
    }

    pub unsafe fn IsFastProxyHandler(this: *const Self) -> bool {
        let smi_handler = DataHandler::smi_handler(Self::object(this).op_arrow().op_arrow());
        if !smi_handler.base.base.IsSmi() {
            return false;
        }
        if base_BitField_Kind_0_4_7db43::decode(
            Cast_Smi_Union_Smi_Code_Tagged(smi_handler, SourceLocation::CurrentIfDebug()).value() as u32,
        ) != load_handler_kind::kProxy
        {
            return false;
        }
        Self::data_field_count(this) == LoadHandler::kProxyDataFieldCount
    }
}

// Whether we are loading a property or storing to a property.
// For a store during literal creation, do not walk up the prototype chain.
// For a define operation, we behave similarly to kStoreInLiteral, but with
// distinct semantics for private class fields (in which private field
// accesses must throw when storing a field which does not exist, or
// adding/defining a field which already exists).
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
    pub const kNone: u8 = 0;
    pub const kBoolean: u8 = 1;
    pub const kUndefined: u8 = 2;
    pub const kNull: u8 = 3;
}

pub type HoleType = u8;
pub mod hole_type {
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
    pub const kNeverSerialized: i32 = 0;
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

// Wrapper around heap refs which works roughly like a std::optional, but
// doesn't use extra storage for a boolean, but instead uses a null data pointer
// as a sentinel no value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalAllocationSiteRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalArrayBoilerplateDescriptionRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalBytecodeArrayRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCellRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCodeRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalContextCellRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalContextRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalDescriptorArrayRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFeedbackCellRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFeedbackVectorRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFixedArrayBaseRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFixedArrayRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFunctionTemplateInfoRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalHeapNumberRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalHeapObjectRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalInternalizedStringRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSArrayRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSFunctionRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSGlobalObjectRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSGlobalProxyRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSObjectRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSReceiverRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSTypedArrayRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMapRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalNameRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalNativeContextRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalObjectBoilerplateDescriptionRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalObjectRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalPropertyCellRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalRegExpBoilerplateDescriptionRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalScopeInfoRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalScriptContextTableRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalSharedFunctionInfoRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalStringRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalSymbolRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalTemplateObjectDescriptionRef {
    pub data_: *mut ObjectData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalWeakHomomorphicFixedArrayRef {
    pub data_: *mut ObjectData,
}

// {ArrowOperatorHelper} is returned by {OptionalRef::operator->}. It should
// never be stored anywhere or used in any other code; no one should ever have
// to spell out {ArrowOperatorHelper} in code. Its only purpose is to be
// dereferenced immediately by "operator-> chaining". Returning the address of
// the field is valid because this objects lifetime only ends at the end of
// the full statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalAllocationSiteRef_ArrowOperatorHelper {
    pub object_: AllocationSiteRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalBytecodeArrayRef_ArrowOperatorHelper {
    pub object_: BytecodeArrayRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCodeRef_ArrowOperatorHelper {
    pub object_: CodeRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalContextRef_ArrowOperatorHelper {
    pub object_: ContextRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFeedbackVectorRef_ArrowOperatorHelper {
    pub object_: FeedbackVectorRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalFixedArrayRef_ArrowOperatorHelper {
    pub object_: FixedArrayRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalHeapObjectRef_ArrowOperatorHelper {
    pub object_: HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSFunctionRef_ArrowOperatorHelper {
    pub object_: JSFunctionRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSObjectRef_ArrowOperatorHelper {
    pub object_: JSObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalJSTypedArrayRef_ArrowOperatorHelper {
    pub object_: JSTypedArrayRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMapRef_ArrowOperatorHelper {
    pub object_: MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalNameRef_ArrowOperatorHelper {
    pub object_: NameRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalNativeContextRef_ArrowOperatorHelper {
    pub object_: NativeContextRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalObjectRef_ArrowOperatorHelper {
    pub object_: ObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalScopeInfoRef_ArrowOperatorHelper {
    pub object_: ScopeInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalSharedFunctionInfoRef_ArrowOperatorHelper {
    pub object_: SharedFunctionInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalStringRef_ArrowOperatorHelper {
    pub object_: StringRef,
}

impl OptionalAllocationSiteRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut AllocationSiteRef { &raw mut (*this).object_ }
}

impl OptionalBytecodeArrayRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut BytecodeArrayRef { &raw mut (*this).object_ }
}

impl OptionalCodeRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut CodeRef { &raw mut (*this).object_ }
}

impl OptionalContextRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ContextRef { &raw mut (*this).object_ }
}

impl OptionalFeedbackVectorRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut FeedbackVectorRef { &raw mut (*this).object_ }
}

impl OptionalFixedArrayRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut FixedArrayRef { &raw mut (*this).object_ }
}

impl OptionalHeapObjectRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut HeapObjectRef { &raw mut (*this).object_ }
}

impl OptionalJSFunctionRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut JSFunctionRef { &raw mut (*this).object_ }
}

impl OptionalJSObjectRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut JSObjectRef { &raw mut (*this).object_ }
}

impl OptionalJSTypedArrayRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut JSTypedArrayRef { &raw mut (*this).object_ }
}

impl OptionalMapRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut MapRef { &raw mut (*this).object_ }
}

impl OptionalNameRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut NameRef { &raw mut (*this).object_ }
}

impl OptionalNativeContextRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut NativeContextRef { &raw mut (*this).object_ }
}

impl OptionalObjectRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ObjectRef { &raw mut (*this).object_ }
}

impl OptionalScopeInfoRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ScopeInfoRef { &raw mut (*this).object_ }
}

impl OptionalSharedFunctionInfoRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut SharedFunctionInfoRef { &raw mut (*this).object_ }
}

impl OptionalStringRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut StringRef { &raw mut (*this).object_ }
}

impl OptionalAllocationSiteRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: AllocationSiteRef) -> Self { Self { object_: object } }
}

impl OptionalBytecodeArrayRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: BytecodeArrayRef) -> Self { Self { object_: object } }
}

impl OptionalCodeRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: CodeRef) -> Self { Self { object_: object } }
}

impl OptionalContextRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: ContextRef) -> Self { Self { object_: object } }
}

impl OptionalFeedbackVectorRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: FeedbackVectorRef) -> Self { Self { object_: object } }
}

impl OptionalFixedArrayRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: FixedArrayRef) -> Self { Self { object_: object } }
}

impl OptionalHeapObjectRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: HeapObjectRef) -> Self { Self { object_: object } }
}

impl OptionalJSFunctionRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: JSFunctionRef) -> Self { Self { object_: object } }
}

impl OptionalJSObjectRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: JSObjectRef) -> Self { Self { object_: object } }
}

impl OptionalJSTypedArrayRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: JSTypedArrayRef) -> Self { Self { object_: object } }
}

impl OptionalMapRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: MapRef) -> Self { Self { object_: object } }
}

impl OptionalNameRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: NameRef) -> Self { Self { object_: object } }
}

impl OptionalNativeContextRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: NativeContextRef) -> Self { Self { object_: object } }
}

impl OptionalObjectRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: ObjectRef) -> Self { Self { object_: object } }
}

impl OptionalScopeInfoRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: ScopeInfoRef) -> Self { Self { object_: object } }
}

impl OptionalSharedFunctionInfoRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: SharedFunctionInfoRef) -> Self { Self { object_: object } }
}

impl OptionalStringRef_ArrowOperatorHelper {
    #[inline]
    pub unsafe fn new(object: StringRef) -> Self { Self { object_: object } }
}

impl OptionalAllocationSiteRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalArrayBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalBytecodeArrayRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalCellRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalCodeRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalContextCellRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalContextRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalDescriptorArrayRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalFeedbackCellRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalFeedbackVectorRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalFixedArrayBaseRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalFixedArrayRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalFunctionTemplateInfoRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalHeapNumberRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalInternalizedStringRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSArrayRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSGlobalObjectRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSGlobalProxyRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSReceiverRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalJSTypedArrayRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalNativeContextRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalObjectBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalPropertyCellRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalRegExpBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalScopeInfoRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalScriptContextTableRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalStringRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalSymbolRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalTemplateObjectDescriptionRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalWeakHomomorphicFixedArrayRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<ObjectData>() } }
}

impl OptionalAllocationSiteRef {
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalBytecodeArrayRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalJSTypedArrayRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalScopeInfoRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self::new() }
}

impl OptionalObjectRef {
    // Allow implicit upcasting from OptionalRefs with compatible refs.
    #[inline(always)]
    pub unsafe fn new_HeapObjectRef_OptionalHeapObjectRef(ref_: OptionalHeapObjectRef) -> Self {
        Self { data_: ref_.data_ }
    }

    #[inline(always)]
    pub unsafe fn new_StringRef(ref_: OptionalStringRef) -> Self { Self { data_: ref_.data_ } }
}

impl OptionalAllocationSiteRef {
    // Allow implicit upcasting from compatible refs.
    #[inline(always)]
    pub unsafe fn new_AllocationSiteRef(ref_: AllocationSiteRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalArrayBoilerplateDescriptionRef {
    #[inline(always)]
    pub unsafe fn new_ArrayBoilerplateDescriptionRef(ref_: ArrayBoilerplateDescriptionRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalBytecodeArrayRef {
    #[inline(always)]
    pub unsafe fn new_BytecodeArrayRef(ref_: BytecodeArrayRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalCellRef {
    #[inline(always)]
    pub unsafe fn new_CellRef(ref_: CellRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalCodeRef {
    #[inline(always)]
    pub unsafe fn new_CodeRef(ref_: CodeRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalContextCellRef {
    #[inline(always)]
    pub unsafe fn new_ContextCellRef(ref_: ContextCellRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalContextRef {
    #[inline(always)]
    pub unsafe fn new_ContextRef(ref_: ContextRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalDescriptorArrayRef {
    #[inline(always)]
    pub unsafe fn new_DescriptorArrayRef(ref_: DescriptorArrayRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalFeedbackCellRef {
    #[inline(always)]
    pub unsafe fn new_FeedbackCellRef(ref_: FeedbackCellRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalFeedbackVectorRef {
    #[inline(always)]
    pub unsafe fn new_FeedbackVectorRef(ref_: FeedbackVectorRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalFixedArrayBaseRef {
    #[inline(always)]
    pub unsafe fn new_FixedArrayBaseRef(ref_: FixedArrayBaseRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalFixedArrayRef {
    #[inline(always)]
    pub unsafe fn new_FixedArrayRef(ref_: FixedArrayRef) -> Self { Self { data_: ref_.base.base.base.data_ } }
}

impl OptionalFunctionTemplateInfoRef {
    #[inline(always)]
    pub unsafe fn new_FunctionTemplateInfoRef(ref_: FunctionTemplateInfoRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalHeapNumberRef {
    #[inline(always)]
    pub unsafe fn new_HeapNumberRef(ref_: HeapNumberRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalHeapObjectRef {
    #[inline(always)]
    pub unsafe fn new_HeapObjectRef(ref_: HeapObjectRef) -> Self { Self { data_: ref_.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_JSFunctionRef(ref_: JSFunctionRef) -> Self { Self { data_: ref_.base.base.base.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_MapRef(ref_: MapRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalInternalizedStringRef {
    #[inline(always)]
    pub unsafe fn new_InternalizedStringRef(ref_: InternalizedStringRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_ }
    }
}

impl OptionalJSArrayRef {
    #[inline(always)]
    pub unsafe fn new_JSArrayRef(ref_: JSArrayRef) -> Self { Self { data_: ref_.base.base.base.base.data_ } }
}

impl OptionalJSFunctionRef {
    #[inline(always)]
    pub unsafe fn new_JSFunctionRef(ref_: JSFunctionRef) -> Self { Self { data_: ref_.base.base.base.base.data_ } }
}

impl OptionalJSGlobalObjectRef {
    #[inline(always)]
    pub unsafe fn new_JSGlobalObjectRef(ref_: JSGlobalObjectRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_ }
    }
}

impl OptionalJSGlobalProxyRef {
    #[inline(always)]
    pub unsafe fn new_JSGlobalProxyRef(ref_: JSGlobalProxyRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_ }
    }
}

impl OptionalJSObjectRef {
    #[inline(always)]
    pub unsafe fn new_JSFunctionRef(ref_: JSFunctionRef) -> Self { Self { data_: ref_.base.base.base.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_JSObjectRef(ref_: JSObjectRef) -> Self { Self { data_: ref_.base.base.base.data_ } }
}

impl OptionalJSReceiverRef {
    #[inline(always)]
    pub unsafe fn new_JSReceiverRef(ref_: JSReceiverRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalJSTypedArrayRef {
    #[inline(always)]
    pub unsafe fn new_JSTypedArrayRef(ref_: JSTypedArrayRef) -> Self { Self { data_: ref_.base.base.base.base.data_ } }
}

impl OptionalMapRef {
    #[inline(always)]
    pub unsafe fn new_MapRef(ref_: MapRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalNameRef {
    #[inline(always)]
    pub unsafe fn new_NameRef(ref_: NameRef) -> Self { Self { data_: ref_.base.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_SymbolRef(ref_: SymbolRef) -> Self { Self { data_: ref_.base.base.base.data_ } }
}

impl OptionalNativeContextRef {
    #[inline(always)]
    pub unsafe fn new_NativeContextRef(ref_: NativeContextRef) -> Self { Self { data_: ref_.base.base.base.data_ } }
}

impl OptionalObjectBoilerplateDescriptionRef {
    #[inline(always)]
    pub unsafe fn new_ObjectBoilerplateDescriptionRef(ref_: ObjectBoilerplateDescriptionRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_ }
    }
}

impl OptionalObjectRef {
    #[inline(always)]
    pub unsafe fn new_CellRef(ref_: CellRef) -> Self { Self { data_: ref_.base.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_ContextRef(ref_: ContextRef) -> Self { Self { data_: ref_.base.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_HeapObjectRef(ref_: HeapObjectRef) -> Self { Self { data_: ref_.base.data_ } }

    #[inline(always)]
    pub unsafe fn new_ObjectRef(ref_: ObjectRef) -> Self { Self { data_: ref_.data_ } }

    #[inline(always)]
    pub unsafe fn new_PropertyCellRef(ref_: PropertyCellRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalPropertyCellRef {
    #[inline(always)]
    pub unsafe fn new_PropertyCellRef(ref_: PropertyCellRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalRegExpBoilerplateDescriptionRef {
    #[inline(always)]
    pub unsafe fn new_RegExpBoilerplateDescriptionRef(ref_: RegExpBoilerplateDescriptionRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalScopeInfoRef {
    #[inline(always)]
    pub unsafe fn new_ScopeInfoRef(ref_: ScopeInfoRef) -> Self { Self { data_: ref_.base.base.data_ } }
}

impl OptionalScriptContextTableRef {
    #[inline(always)]
    pub unsafe fn new_ScriptContextTableRef(ref_: ScriptContextTableRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalSharedFunctionInfoRef {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfoRef(ref_: SharedFunctionInfoRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalStringRef {
    #[inline(always)]
    pub unsafe fn new_InternalizedStringRef(ref_: InternalizedStringRef) -> Self {
        Self { data_: ref_.base.base.base.base.data_ }
    }

    #[inline(always)]
    pub unsafe fn new_StringRef(ref_: StringRef) -> Self { Self { data_: ref_.base.base.base.data_ } }
}

impl OptionalSymbolRef {
    #[inline(always)]
    pub unsafe fn new_SymbolRef(ref_: SymbolRef) -> Self { Self { data_: ref_.base.base.base.data_ } }
}

impl OptionalTemplateObjectDescriptionRef {
    #[inline(always)]
    pub unsafe fn new_TemplateObjectDescriptionRef(ref_: TemplateObjectDescriptionRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalWeakHomomorphicFixedArrayRef {
    #[inline(always)]
    pub unsafe fn new_WeakHomomorphicFixedArrayRef(ref_: WeakHomomorphicFixedArrayRef) -> Self {
        Self { data_: ref_.base.base.data_ }
    }
}

impl OptionalAllocationSiteRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalBytecodeArrayRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalCellRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalCodeRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalContextRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalFeedbackVectorRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalFixedArrayBaseRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalFixedArrayRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalFunctionTemplateInfoRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalHeapNumberRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalInternalizedStringRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalJSArrayRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalJSReceiverRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalJSTypedArrayRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalNativeContextRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalPropertyCellRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalScopeInfoRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalStringRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalSymbolRef {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data_.is_null() }
}

impl OptionalAllocationSiteRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalCodeRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalContextRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalFeedbackVectorRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalFixedArrayRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalHeapNumberRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalInternalizedStringRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalJSReceiverRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalJSTypedArrayRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalScopeInfoRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalStringRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalSymbolRef {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }
}

impl OptionalAllocationSiteRef {
    #[inline]
    pub unsafe fn value(self) -> AllocationSiteRef {
        let mut v_1 = rt::room!(AllocationSiteRef);
        AllocationSiteRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalArrayBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn value(self) -> ArrayBoilerplateDescriptionRef {
        let mut v_1 = rt::room!(ArrayBoilerplateDescriptionRef);
        ArrayBoilerplateDescriptionRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalBytecodeArrayRef {
    #[inline]
    pub unsafe fn value(self) -> BytecodeArrayRef {
        let mut v_1 = rt::room!(BytecodeArrayRef);
        BytecodeArrayRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalCellRef {
    #[inline]
    pub unsafe fn value(self) -> CellRef {
        let mut v_1 = rt::room!(CellRef);
        CellRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalCodeRef {
    #[inline]
    pub unsafe fn value(self) -> CodeRef {
        let mut v_1 = rt::room!(CodeRef);
        CodeRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalContextCellRef {
    #[inline]
    pub unsafe fn value(self) -> ContextCellRef {
        let mut v_1 = rt::room!(ContextCellRef);
        ContextCellRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalContextRef {
    #[inline]
    pub unsafe fn value(self) -> ContextRef {
        let mut v_1 = rt::room!(ContextRef);
        ContextRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalDescriptorArrayRef {
    #[inline]
    pub unsafe fn value(self) -> DescriptorArrayRef {
        let mut v_1 = rt::room!(DescriptorArrayRef);
        DescriptorArrayRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalFeedbackCellRef {
    #[inline]
    pub unsafe fn value(self) -> FeedbackCellRef {
        let mut v_1 = rt::room!(FeedbackCellRef);
        FeedbackCellRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalFeedbackVectorRef {
    #[inline]
    pub unsafe fn value(self) -> FeedbackVectorRef {
        let mut v_1 = rt::room!(FeedbackVectorRef);
        FeedbackVectorRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalFixedArrayBaseRef {
    #[inline]
    pub unsafe fn value(self) -> FixedArrayBaseRef {
        let mut v_1 = rt::room!(FixedArrayBaseRef);
        FixedArrayBaseRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalFixedArrayRef {
    #[inline]
    pub unsafe fn value(self) -> FixedArrayRef {
        let mut v_1 = rt::room!(FixedArrayRef);
        FixedArrayRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalFunctionTemplateInfoRef {
    #[inline]
    pub unsafe fn value(self) -> FunctionTemplateInfoRef {
        let mut v_1 = rt::room!(FunctionTemplateInfoRef);
        FunctionTemplateInfoRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalHeapNumberRef {
    #[inline]
    pub unsafe fn value(self) -> HeapNumberRef {
        let mut v_1 = rt::room!(HeapNumberRef);
        HeapNumberRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn value(self) -> HeapObjectRef {
        let mut v_1 = rt::room!(HeapObjectRef);
        HeapObjectRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalInternalizedStringRef {
    #[inline]
    pub unsafe fn value(self) -> InternalizedStringRef {
        let mut v_1 = rt::room!(InternalizedStringRef);
        InternalizedStringRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSArrayRef {
    #[inline]
    pub unsafe fn value(self) -> JSArrayRef {
        let mut v_1 = rt::room!(JSArrayRef);
        JSArrayRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn value(self) -> JSFunctionRef {
        let mut v_1 = rt::room!(JSFunctionRef);
        JSFunctionRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSGlobalObjectRef {
    #[inline]
    pub unsafe fn value(self) -> JSGlobalObjectRef {
        let mut v_1 = rt::room!(JSGlobalObjectRef);
        JSGlobalObjectRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSGlobalProxyRef {
    #[inline]
    pub unsafe fn value(self) -> JSGlobalProxyRef {
        let mut v_1 = rt::room!(JSGlobalProxyRef);
        JSGlobalProxyRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn value(self) -> JSObjectRef {
        let mut v_1 = rt::room!(JSObjectRef);
        JSObjectRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSReceiverRef {
    #[inline]
    pub unsafe fn value(self) -> JSReceiverRef {
        let mut v_1 = rt::room!(JSReceiverRef);
        JSReceiverRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalJSTypedArrayRef {
    #[inline]
    pub unsafe fn value(self) -> JSTypedArrayRef {
        let mut v_1 = rt::room!(JSTypedArrayRef);
        JSTypedArrayRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn value(self) -> MapRef {
        let mut v_1 = rt::room!(MapRef);
        MapRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn value(self) -> NameRef {
        let mut v_1 = rt::room!(NameRef);
        NameRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalNativeContextRef {
    #[inline]
    pub unsafe fn value(self) -> NativeContextRef {
        let mut v_1 = rt::room!(NativeContextRef);
        NativeContextRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalObjectBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn value(self) -> ObjectBoilerplateDescriptionRef {
        let mut v_1 = rt::room!(ObjectBoilerplateDescriptionRef);
        ObjectBoilerplateDescriptionRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn value(self) -> ObjectRef { ObjectRef::new(self.data_, false) }
}

impl OptionalPropertyCellRef {
    #[inline]
    pub unsafe fn value(self) -> PropertyCellRef {
        let mut v_1 = rt::room!(PropertyCellRef);
        PropertyCellRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalRegExpBoilerplateDescriptionRef {
    #[inline]
    pub unsafe fn value(self) -> RegExpBoilerplateDescriptionRef {
        let mut v_1 = rt::room!(RegExpBoilerplateDescriptionRef);
        RegExpBoilerplateDescriptionRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalScopeInfoRef {
    #[inline]
    pub unsafe fn value(self) -> ScopeInfoRef {
        let mut v_1 = rt::room!(ScopeInfoRef);
        ScopeInfoRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalScriptContextTableRef {
    #[inline]
    pub unsafe fn value(self) -> ScriptContextTableRef {
        let mut v_1 = rt::room!(ScriptContextTableRef);
        ScriptContextTableRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn value(self) -> SharedFunctionInfoRef {
        let mut v_1 = rt::room!(SharedFunctionInfoRef);
        SharedFunctionInfoRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalStringRef {
    #[inline]
    pub unsafe fn value(self) -> StringRef {
        let mut v_1 = rt::room!(StringRef);
        StringRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalSymbolRef {
    #[inline]
    pub unsafe fn value(self) -> SymbolRef {
        let mut v_1 = rt::room!(SymbolRef);
        SymbolRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalTemplateObjectDescriptionRef {
    #[inline]
    pub unsafe fn value(self) -> TemplateObjectDescriptionRef {
        let mut v_1 = rt::room!(TemplateObjectDescriptionRef);
        TemplateObjectDescriptionRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalWeakHomomorphicFixedArrayRef {
    #[inline]
    pub unsafe fn value(self) -> WeakHomomorphicFixedArrayRef {
        let mut v_1 = rt::room!(WeakHomomorphicFixedArrayRef);
        WeakHomomorphicFixedArrayRef::ctor(&raw mut v_1, self.data_, false);
        v_1
    }
}

impl OptionalAllocationSiteRef {
    #[inline]
    pub unsafe fn op_deref(self) -> AllocationSiteRef { self.value() }
}

impl OptionalCellRef {
    #[inline]
    pub unsafe fn op_deref(self) -> CellRef { self.value() }
}

impl OptionalContextRef {
    #[inline]
    pub unsafe fn op_deref(self) -> ContextRef { self.value() }
}

impl OptionalFeedbackVectorRef {
    #[inline]
    pub unsafe fn op_deref(self) -> FeedbackVectorRef { self.value() }
}

impl OptionalFixedArrayBaseRef {
    #[inline]
    pub unsafe fn op_deref(self) -> FixedArrayBaseRef { self.value() }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn op_deref(self) -> HeapObjectRef { self.value() }
}

impl OptionalJSArrayRef {
    #[inline]
    pub unsafe fn op_deref(self) -> JSArrayRef { self.value() }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn op_deref(self) -> JSFunctionRef { self.value() }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn op_deref(self) -> JSObjectRef { self.value() }
}

impl OptionalJSReceiverRef {
    #[inline]
    pub unsafe fn op_deref(self) -> JSReceiverRef { self.value() }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn op_deref(self) -> MapRef { self.value() }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn op_deref(self) -> NameRef { self.value() }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn op_deref(self) -> ObjectRef { self.value() }
}

impl OptionalPropertyCellRef {
    #[inline]
    pub unsafe fn op_deref(self) -> PropertyCellRef { self.value() }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn op_deref(self) -> SharedFunctionInfoRef { self.value() }
}

impl OptionalStringRef {
    #[inline]
    pub unsafe fn op_deref(self) -> StringRef { self.value() }
}

impl OptionalAllocationSiteRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalAllocationSiteRef_ArrowOperatorHelper {
        OptionalAllocationSiteRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalBytecodeArrayRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalBytecodeArrayRef_ArrowOperatorHelper {
        OptionalBytecodeArrayRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalCodeRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalCodeRef_ArrowOperatorHelper {
        OptionalCodeRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalContextRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalContextRef_ArrowOperatorHelper {
        OptionalContextRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalFeedbackVectorRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalFeedbackVectorRef_ArrowOperatorHelper {
        OptionalFeedbackVectorRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalFixedArrayRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalFixedArrayRef_ArrowOperatorHelper {
        OptionalFixedArrayRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalHeapObjectRef_ArrowOperatorHelper {
        OptionalHeapObjectRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalJSFunctionRef_ArrowOperatorHelper {
        OptionalJSFunctionRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalJSObjectRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalJSObjectRef_ArrowOperatorHelper {
        OptionalJSObjectRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalJSTypedArrayRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalJSTypedArrayRef_ArrowOperatorHelper {
        OptionalJSTypedArrayRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalMapRef_ArrowOperatorHelper {
        OptionalMapRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalNameRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalNameRef_ArrowOperatorHelper {
        OptionalNameRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalNativeContextRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalNativeContextRef_ArrowOperatorHelper {
        OptionalNativeContextRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalObjectRef_ArrowOperatorHelper {
        OptionalObjectRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalScopeInfoRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalScopeInfoRef_ArrowOperatorHelper {
        OptionalScopeInfoRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalSharedFunctionInfoRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalSharedFunctionInfoRef_ArrowOperatorHelper {
        OptionalSharedFunctionInfoRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalStringRef {
    #[inline]
    pub unsafe fn op_arrow(self) -> OptionalStringRef_ArrowOperatorHelper {
        OptionalStringRef_ArrowOperatorHelper::new(self.value())
    }
}

impl OptionalHeapObjectRef {
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl OptionalJSFunctionRef {
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl OptionalObjectRef {
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.data_ == other.data_ }
}

impl OptionalMapRef {
    #[inline]
    pub unsafe fn hash_value(self) -> usize {
        if self.has_value() { ObjectRef::hash_value(&self.value().base.base) } else { hash_value_i32(0) }
    }
}

#[inline]
pub unsafe fn op_eq_JSFunctionRef(lhs: OptionalJSFunctionRef, rhs: OptionalJSFunctionRef) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn op_eq_MapRef(lhs: OptionalMapRef, rhs: OptionalMapRef) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn op_eq_ObjectRef(lhs: OptionalObjectRef, rhs: OptionalObjectRef) -> bool { lhs.equals(rhs) }

#[inline]
pub unsafe fn hash_value_MapRef(ref_: OptionalMapRef) -> usize { ref_.hash_value() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectRef {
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

// Temporary class that carries information from a Map. We'd like to remove
// this class and use MapRef instead, but we can't as long as we support the
// kDisabled broker mode. That's because obtaining the MapRef via
// HeapObjectRef::map() requires a HandleScope when the broker is disabled.
// During OptimizeGraph we generally don't have a HandleScope, however. There
// are two places where we therefore use GetHeapObjectType() instead. Both that
// function and this class should eventually be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectType {
    pub instance_type_: InstanceType,
    pub elements_kind_: ElementsKind,
    pub oddball_type_: OddballType,
    pub hole_type_: HoleType,
    pub flags_: base_Flags_Flag_u8_4d7a8,
}

pub type HeapObjectType_Flag = u8;
impl HeapObjectType {
    pub const kUndetectable: HeapObjectType_Flag = 1 << 0;
    pub const kCallable: HeapObjectType_Flag = 1 << 1;

    #[inline]
    pub unsafe fn new(
        instance_type: InstanceType,
        elements_kind: ElementsKind,
        flags: base_Flags_Flag_u8_4d7a8,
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

    // For compatibility with MapRef.
    #[inline]
    pub unsafe fn oddball_type_JSHeapBroker_ptr(self, broker: *mut JSHeapBroker) -> OddballType { self.oddball_type_ }

    #[inline]
    pub unsafe fn instance_type(self) -> InstanceType { self.instance_type_ }

    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.elements_kind_ }

    #[inline]
    pub unsafe fn is_callable(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u8_ref_Flag_d2636((*this).flags_, Self::kCallable).to_u8() != 0
    }

    #[inline]
    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u8_ref_Flag_d2636((*this).flags_, Self::kUndetectable).to_u8() != 0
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

// HeapNumberRef is only created for immutable HeapNumbers and for initialized
// Double fields of boilerplate objects read via RawInobjectPropertyAt.
// Mutable HeapNumbers (those owned by in-object or backing store fields with
// representation type Double) are not exposed to the compiler through
// HeapNumberRef. Instead, we read their value, and protect that read
// with a field-constness Dependency.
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

// UninitializedHeapNumberRef is only created for uninitialized Double fields
// of boilerplate objects read via RawInobjectPropertyAt.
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
    pub holder: OptionalJSObjectRef,
}

impl HolderLookupResult {
    #[inline]
    pub unsafe fn new(lookup_: CallOptimization_HolderLookup, holder_: OptionalJSObjectRef) -> Self {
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
        Self::GetInlineability(this, code_kind, broker) as i32 == SharedFunctionInfo::kIsInlineable as i32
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
        let mut v_1 = rt::room!(MapRef);
        MapRef::ctor(&raw mut v_1, ptr, true);
        v_1
    }
}

#[inline]
pub unsafe fn AnyMapIsHeapNumber(maps: *const ZoneCompactSet_MapRef) -> bool {
    __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_094e0(
        ZoneCompactSet_MapRef::begin(maps),
        ZoneCompactSet_MapRef::end(maps),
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
