// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::handles::handles::{
    DirectHandle_1ba2, DirectHandle_30d8, DirectHandle_33d3, DirectHandle_AbstractCode, DirectHandle_AccessorInfo,
    DirectHandle_AccessorPair, DirectHandle_AllocationSite, DirectHandle_ArrayBoilerplateDescription,
    DirectHandle_ArrayList, DirectHandle_AtomRegExpData, DirectHandle_BigInt, DirectHandle_BreakPoint,
    DirectHandle_BreakPointInfo, DirectHandle_BytecodeArray, DirectHandle_BytecodeWrapper, DirectHandle_Cell,
    DirectHandle_Code, DirectHandle_CodeWrapper, DirectHandle_ConsString, DirectHandle_Context,
    DirectHandle_ContextCell, DirectHandle_CppGCManaged_WasmStreaming, DirectHandle_EphemeronHashTable,
    DirectHandle_ExposedTrustedObject, DirectHandle_ExtendedMap, DirectHandle_ExternalOneByteString,
    DirectHandle_ExternalString, DirectHandle_ExternalTwoByteString, DirectHandle_FieldType, DirectHandle_FixedArray,
    DirectHandle_FixedArrayBase, DirectHandle_FixedDoubleArray, DirectHandle_FunctionTemplateInfo,
    DirectHandle_HeapNumber, DirectHandle_HeapObject, DirectHandle_InState_Module_1_2, DirectHandle_InState_Module_2,
    DirectHandle_InState_SourceTextModule_1_2, DirectHandle_InState_SourceTextModule_2, DirectHandle_InterceptorInfo,
    DirectHandle_InternalizedString, DirectHandle_IrRegExpData, DirectHandle_JSAny, DirectHandle_JSArray,
    DirectHandle_JSArrayBuffer, DirectHandle_JSArrayBufferView, DirectHandle_JSArrayIterator,
    DirectHandle_JSAsyncDisposableStack, DirectHandle_JSBoundFunction, DirectHandle_JSDataViewOrRabGsabDataView,
    DirectHandle_JSDate, DirectHandle_JSDateTimeFormat, DirectHandle_JSDeferredModuleNamespace,
    DirectHandle_JSFunction, DirectHandle_JSGeneratorObject, DirectHandle_JSGlobalObject, DirectHandle_JSGlobalProxy,
    DirectHandle_JSInterceptorMap, DirectHandle_JSIteratorResult, DirectHandle_JSLocale, DirectHandle_JSMap,
    DirectHandle_JSMapIterator, DirectHandle_JSMessageObject, DirectHandle_JSModuleNamespace,
    DirectHandle_JSNumberFormat, DirectHandle_JSObject, DirectHandle_JSObjectOrUndefined,
    DirectHandle_JSPrimitiveWrapper, DirectHandle_JSPromise, DirectHandle_JSPrototype, DirectHandle_JSProxy,
    DirectHandle_JSRawJson, DirectHandle_JSReceiver, DirectHandle_JSRegExp, DirectHandle_JSSegmentIterator,
    DirectHandle_JSSegments, DirectHandle_JSSet, DirectHandle_JSSetIterator, DirectHandle_JSShadowRealm,
    DirectHandle_JSTemporalDuration, DirectHandle_JSTemporalInstant, DirectHandle_JSTemporalPlainDate,
    DirectHandle_JSTemporalPlainDateTime, DirectHandle_JSTemporalPlainMonthDay, DirectHandle_JSTemporalPlainTime,
    DirectHandle_JSTemporalPlainYearMonth, DirectHandle_JSTemporalZonedDateTime, DirectHandle_JSTypedArray,
    DirectHandle_JSWeakCollection, DirectHandle_JSWeakRef, DirectHandle_JSWrappedFunction, DirectHandle_Map,
    DirectHandle_Microtask, DirectHandle_Module, DirectHandle_Name, DirectHandle_NameDictionary,
    DirectHandle_NativeContext, DirectHandle_NormalizedMapCache, DirectHandle_Number, DirectHandle_NumberDictionary,
    DirectHandle_Object, DirectHandle_ObjectBoilerplateDescription, DirectHandle_ObjectHashTable,
    DirectHandle_ObjectTemplateInfo, DirectHandle_Oddball, DirectHandle_OrderedHashSet,
    DirectHandle_PrimitiveHeapObject, DirectHandle_PromiseCapability, DirectHandle_PromiseFulfillReactionJobTask,
    DirectHandle_PromiseReaction, DirectHandle_PromiseReactionJobTask, DirectHandle_PromiseRejectReactionJobTask,
    DirectHandle_PromiseResolveThenableJobTask, DirectHandle_PropertyCell, DirectHandle_PrototypeInfo,
    DirectHandle_RegExpData, DirectHandle_RegExpDataWrapper, DirectHandle_RegExpMatchInfo, DirectHandle_ScopeInfo,
    DirectHandle_Script, DirectHandle_SeqOneByteString, DirectHandle_SeqString, DirectHandle_SeqTwoByteString,
    DirectHandle_SharedFunctionInfo, DirectHandle_SlicedString, DirectHandle_SloppyArgumentsElements, DirectHandle_Smi,
    DirectHandle_SourceTextModule, DirectHandle_StackTraceInfo, DirectHandle_StoreHandler, DirectHandle_String_,
    DirectHandle_Symbol, DirectHandle_SyntheticModule, DirectHandle_ThinString, DirectHandle_TrustedObject,
    DirectHandle_Tuple2, DirectHandle_Union_JSArrayBuffer_Undefined, DirectHandle_Union_JSObject_JSProxy,
    DirectHandle_Union_JSReceiver_Null_Hole, DirectHandle_Union_Map_PropertyCell, DirectHandle_Union_Smi_FixedArray,
    DirectHandle_Union_Smi_JSFunction, DirectHandle_WasmArray, DirectHandle_WasmCapiFunction,
    DirectHandle_WasmCustomMap, DirectHandle_WasmCustomMapWrapper, DirectHandle_WasmExceptionPackage,
    DirectHandle_WasmExportedFunction, DirectHandle_WasmExportedFunctionData, DirectHandle_WasmFuncRef,
    DirectHandle_WasmFunctionData, DirectHandle_WasmGlobalObject, DirectHandle_WasmInstanceObject,
    DirectHandle_WasmMemoryObject, DirectHandle_WasmModuleObject, DirectHandle_WasmObject, DirectHandle_WasmStruct,
    DirectHandle_WasmSuspendingObject, DirectHandle_WasmTableObject, DirectHandle_WasmTagObject,
    DirectHandle_WasmValueObject, DirectHandle_WeakFixedArray, DirectHandle_a0a7, DirectHandle_acfd, DirectHandle_bff9,
    Handle_1815, Handle_338b, Handle_3826, Handle_3ca6, Handle_7954, Handle_8116, Handle_AbstractCode,
    Handle_AccessorInfo, Handle_AccessorPair, Handle_AllocationSite, Handle_ArrayBoilerplateDescription,
    Handle_ArrayList, Handle_AsyncResumeTask, Handle_AtomRegExpData, Handle_BigInt, Handle_Boolean, Handle_ByteArray,
    Handle_CallSiteInfo, Handle_Cell, Handle_ClassBoilerplate, Handle_ClosureFeedbackCellArray, Handle_Code,
    Handle_CompilationCacheTable, Handle_ConsString, Handle_Context, Handle_ContextCell, Handle_DebugInfo,
    Handle_DeoptimizationFrameTranslation, Handle_DeoptimizationLiteralArray, Handle_DependentCode,
    Handle_DescriptorArray, Handle_EmbedderDataArray, Handle_EphemeronHashTable, Handle_ErrorStackData,
    Handle_ExposedTrustedObject, Handle_ExternalString, Handle_False, Handle_FeedbackCell, Handle_FeedbackVector,
    Handle_FixedArray, Handle_FixedArrayBase, Handle_FixedDoubleArray, Handle_FixedInt32Array, Handle_FixedUInt16Array,
    Handle_FixedUInt32Array, Handle_Foreign, Handle_FreshlyAllocatedBigInt, Handle_FunctionTemplateInfo,
    Handle_GlobalDictionary, Handle_HeapNumber, Handle_HeapObject, Handle_InState_Module_1, Handle_InState_Module_3,
    Handle_InState_SourceTextModule_1, Handle_InState_SourceTextModule_1_2, Handle_InState_SourceTextModule_3,
    Handle_InState_SyntheticModule_1, Handle_InState_SyntheticModule_3, Handle_InstructionStream,
    Handle_InterceptorInfo, Handle_InternalizedString, Handle_InterpreterData, Handle_JSAny, Handle_JSArray,
    Handle_JSArrayBuffer, Handle_JSArrayBufferView, Handle_JSArrayIterator, Handle_JSAsyncDisposableStack,
    Handle_JSAsyncFromSyncIterator, Handle_JSAsyncFunctionObject, Handle_JSAsyncGeneratorObject,
    Handle_JSBoundFunction, Handle_JSCollator, Handle_JSDataView, Handle_JSDataViewOrRabGsabDataView, Handle_JSDate,
    Handle_JSDateTimeFormat, Handle_JSDeferredModuleNamespace, Handle_JSDisplayNames, Handle_JSDisposableStackBase,
    Handle_JSDurationFormat, Handle_JSExternalObject, Handle_JSFinalizationRegistry, Handle_JSFunction,
    Handle_JSGeneratorObject, Handle_JSGlobalProxy, Handle_JSIteratorResult, Handle_JSListFormat, Handle_JSLocale,
    Handle_JSMap, Handle_JSModuleNamespace, Handle_JSNumberFormat, Handle_JSObject, Handle_JSPluralRules,
    Handle_JSPrimitiveWrapper, Handle_JSPromise, Handle_JSPrototype, Handle_JSProxy, Handle_JSRawJson,
    Handle_JSReceiver, Handle_JSRegExp, Handle_JSRegExpResultIndices, Handle_JSRelativeTimeFormat,
    Handle_JSSegmentDataObject, Handle_JSSegmentIterator, Handle_JSSegmenter, Handle_JSSegments, Handle_JSSet,
    Handle_JSShadowRealm, Handle_JSStringIterator, Handle_JSSyncDisposableStack, Handle_JSTemporalDuration,
    Handle_JSTemporalInstant, Handle_JSTemporalPlainDate, Handle_JSTemporalPlainDateTime,
    Handle_JSTemporalPlainMonthDay, Handle_JSTemporalPlainTime, Handle_JSTemporalPlainYearMonth,
    Handle_JSTemporalZonedDateTime, Handle_JSTypedArray, Handle_JSUint8ArraySetFromResult, Handle_JSV8BreakIterator,
    Handle_JSWeakCollection, Handle_JSWrappedFunction, Handle_Managed_BreakIterator, Handle_Managed_Collator,
    Handle_Managed_DateIntervalFormat, Handle_Managed_ListFormatter, Handle_Managed_Locale,
    Handle_Managed_LocalizedNumberFormatter, Handle_Managed_SimpleDateFormat, Handle_Map, Handle_MegaDomHandler,
    Handle_Module, Handle_MutableBigInt, Handle_Name, Handle_NameDictionary, Handle_NameToIndexHashTable,
    Handle_NativeContext, Handle_Null, Handle_Number, Handle_NumberDictionary, Handle_Object,
    Handle_ObjectBoilerplateDescription, Handle_ObjectHashSet, Handle_ObjectHashTable, Handle_ObjectTwoHashTable,
    Handle_Oddball, Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary, Handle_PodArray_State,
    Handle_PodArray_pair_i32_i32, Handle_PromiseCapability, Handle_PromiseReactionJobTask,
    Handle_PromiseResolveThenableJobTask, Handle_PropertyArray, Handle_PropertyCell, Handle_ProtectedFixedArray,
    Handle_ProtectedWeakFixedArray, Handle_ReadOnly_FixedArray, Handle_RegExpData, Handle_RegExpMatchInfo,
    Handle_RegisteredSymbolTable, Handle_ScopeInfo, Handle_Script, Handle_SeqOneByteString, Handle_SeqTwoByteString,
    Handle_SharedFunctionInfo, Handle_SimpleNameDictionary, Handle_SimpleNumberDictionary, Handle_SmallOrderedHashMap,
    Handle_SmallOrderedHashSet, Handle_SmallOrderedNameDictionary, Handle_Smi, Handle_SmiStringCache,
    Handle_SourceTextModule, Handle_SourceTextModuleInfo, Handle_SourceTextModuleInfoEntry, Handle_StringSet,
    Handle_String_, Handle_SwissNameDictionary, Handle_Symbol, Handle_TemplateLiteralObject,
    Handle_TemplateObjectDescription, Handle_TheHole, Handle_ThinString, Handle_TransitionArray, Handle_True,
    Handle_TrustedByteArray, Handle_TrustedFixedAddressArray, Handle_TrustedFixedArray, Handle_TrustedForeign,
    Handle_TrustedManaged_BackingStore, Handle_TrustedManaged_NativeModule, Handle_TrustedObject,
    Handle_TrustedPodArray_InliningPosition, Handle_TrustedPodArray_WireBytesRef, Handle_TrustedWeakFixedArray,
    Handle_Uint8JSTypedArray, Handle_Undefined, Handle_Union_JSObject_TheHole, Handle_Union_Smi_Cell,
    Handle_Union_Undefined_FixedArray, Handle_WasmCustomMapWrapper, Handle_WasmExceptionPackage,
    Handle_WasmInstanceObject, Handle_WasmModuleObject, Handle_WasmNull, Handle_WasmValueObject, Handle_WeakArrayList,
    Handle_WeakCell, Handle_WeakFixedArray, Handle_WeakHomomorphicFixedArray, Handle_a520, Handle_abfe, Handle_b39c,
    Handle_bc16, Handle_fe3d, Is_3cd0, Is_41c8, Is_519a, Is_51a4, Is_5ab2, Is_9048, Is_92fa, Is_9328,
    Is_BytecodeArray_e801, Is_Code_HeapObject_DirectHandle_HeapObject, Is_Code_fc7b,
    Is_HeapObject_Object_DirectHandle_Object, Is_JSAny_Object_DirectHandle_Object, Is_JSArrayBuffer_d726,
    Is_JSReceiver_JSAny_DirectHandle_JSAny, Is_JSReceiver_Object_DirectHandle_Object, Is_SourceTextModule_98ce,
    Is_c587, Is_d3c8, Is_e3ce, Is_f7f8, UncheckedCast_0171, UncheckedCast_0315, UncheckedCast_0b01, UncheckedCast_0c8e,
    UncheckedCast_0ccd, UncheckedCast_0d3f, UncheckedCast_1072, UncheckedCast_16ae, UncheckedCast_195d,
    UncheckedCast_1a12, UncheckedCast_1f7b, UncheckedCast_256d, UncheckedCast_2847, UncheckedCast_293b,
    UncheckedCast_2940, UncheckedCast_2b28, UncheckedCast_2b51, UncheckedCast_2ef9, UncheckedCast_3325,
    UncheckedCast_38e4, UncheckedCast_3d88, UncheckedCast_3e84, UncheckedCast_40d7, UncheckedCast_41cc,
    UncheckedCast_46c0, UncheckedCast_4e29, UncheckedCast_4fd7, UncheckedCast_5344, UncheckedCast_567c,
    UncheckedCast_5839, UncheckedCast_602a, UncheckedCast_605b, UncheckedCast_61a7, UncheckedCast_650c,
    UncheckedCast_68af, UncheckedCast_6b63, UncheckedCast_6ff8, UncheckedCast_73c1, UncheckedCast_7657,
    UncheckedCast_7834, UncheckedCast_7895, UncheckedCast_7cf4, UncheckedCast_7e46, UncheckedCast_80b9,
    UncheckedCast_8601, UncheckedCast_881a, UncheckedCast_8b20, UncheckedCast_AbstractCode_Code_DirectHandle_Code,
    UncheckedCast_AccessorInfo_Object_DirectHandle_Object, UncheckedCast_AccessorPair_Object_DirectHandle_Object,
    UncheckedCast_AllocationSite_09da, UncheckedCast_AllocationSite_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_ArrayList_ArrayList, UncheckedCast_ArrayList_Object_DirectHandle_Object,
    UncheckedCast_AsyncResumeTask_Object, UncheckedCast_AtomRegExpData_RegExpData_DirectHandle_RegExpData,
    UncheckedCast_BigInt_MutableBigInt, UncheckedCast_BigInt_Object_DirectHandle_Object, UncheckedCast_Boolean_False,
    UncheckedCast_Boolean_True, UncheckedCast_BreakPointInfo_Object_DirectHandle_Object,
    UncheckedCast_BreakPoint_Object_DirectHandle_Object, UncheckedCast_ByteArray_ByteArray,
    UncheckedCast_BytecodeArray_0911, UncheckedCast_BytecodeArray_b6b2,
    UncheckedCast_BytecodeWrapper_Object_DirectHandle_Object, UncheckedCast_Cell_Object_DirectHandle_Object,
    UncheckedCast_Cell_Union_Smi_Cell, UncheckedCast_ClassBoilerplate_Object,
    UncheckedCast_CodeWrapper_Object_DirectHandle_Object, UncheckedCast_Code_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_Code_f6f8, UncheckedCast_CompilationCacheTable_FixedArray,
    UncheckedCast_ConsString_String__DirectHandle_String_, UncheckedCast_ContextCell_104b,
    UncheckedCast_ContextCell_Object_DirectHandle_Object, UncheckedCast_Context_Object_DirectHandle_Object,
    UncheckedCast_DependentCode_WeakArrayList, UncheckedCast_EphemeronHashTable_FixedArray,
    UncheckedCast_ErrorStackData_Object, UncheckedCast_FixedArrayBase_FixedArray,
    UncheckedCast_FixedArrayBase_FixedArrayBase,
    UncheckedCast_FixedArrayBase_NumberDictionary_DirectHandle_NumberDictionary, UncheckedCast_FixedArray_5872,
    UncheckedCast_FixedArray_6220, UncheckedCast_FixedArray_FixedArrayBase_DirectHandle_FixedArrayBase,
    UncheckedCast_FixedArray_Object_DirectHandle_Object, UncheckedCast_FixedArray_OrderedHashSet,
    UncheckedCast_FixedArray_Union_Smi_FixedArray_DirectHandle_Union_Smi_FixedArray,
    UncheckedCast_FixedDoubleArray_0866, UncheckedCast_FixedDoubleArray_FixedArrayBase_DirectHandle_FixedArrayBase,
    UncheckedCast_FixedUInt16Array_ByteArray, UncheckedCast_FunctionTemplateInfo_Object_DirectHandle_Object,
    UncheckedCast_GlobalDictionary_FixedArray, UncheckedCast_HeapNumber_Object_DirectHandle_Object,
    UncheckedCast_HeapObject_Boolean, UncheckedCast_HeapObject_Code_DirectHandle_Code,
    UncheckedCast_HeapObject_HeapObject_DirectHandle_HeapObject, UncheckedCast_HeapObject_JSAny_DirectHandle_JSAny,
    UncheckedCast_HeapObject_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_HeapObject_Object_DirectHandle_Object,
    UncheckedCast_HeapObject_Undefined, UncheckedCast_InterceptorInfo_Object_DirectHandle_Object,
    UncheckedCast_InternalizedString_HeapObject, UncheckedCast_InternalizedString_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_InternalizedString_String__DirectHandle_String_,
    UncheckedCast_IrRegExpData_RegExpData_DirectHandle_RegExpData, UncheckedCast_JSAny_Object_DirectHandle_Object,
    UncheckedCast_JSAny_f5ce, UncheckedCast_JSArrayBufferView_Object_DirectHandle_Object,
    UncheckedCast_JSArrayBuffer_5a28, UncheckedCast_JSArrayBuffer_JSAny, UncheckedCast_JSArrayBuffer_JSObject,
    UncheckedCast_JSArrayBuffer_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSArrayBuffer_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSArrayBuffer_Object_DirectHandle_Object, UncheckedCast_JSArrayIterator_JSObject,
    UncheckedCast_JSArrayIterator_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSArray_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSArray_JSObjectOrUndefined_DirectHandle_JSObjectOrUndefined,
    UncheckedCast_JSArray_JSObject_DirectHandle_JSObject, UncheckedCast_JSArray_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSArray_Object_DirectHandle_Object, UncheckedCast_JSAsyncDisposableStack_JSAny,
    UncheckedCast_JSAsyncDisposableStack_JSObject, UncheckedCast_JSAsyncDisposableStack_Object_DirectHandle_Object,
    UncheckedCast_JSAsyncFromSyncIterator_JSObject, UncheckedCast_JSBoundFunction_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSBoundFunction_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSBoundFunction_Object_DirectHandle_Object, UncheckedCast_JSCollator_JSAny,
    UncheckedCast_JSCollator_JSObject, UncheckedCast_JSDataView_15d3, UncheckedCast_JSDateTimeFormat_JSAny,
    UncheckedCast_JSDateTimeFormat_JSObject, UncheckedCast_JSDateTimeFormat_Object_DirectHandle_Object,
    UncheckedCast_JSDate_JSAny, UncheckedCast_JSDate_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSDate_Object_DirectHandle_Object,
    UncheckedCast_JSDeferredModuleNamespace_Object_DirectHandle_Object, UncheckedCast_JSDisplayNames_JSAny,
    UncheckedCast_JSDisplayNames_JSObject, UncheckedCast_JSDisposableStackBase_JSObject,
    UncheckedCast_JSDurationFormat_JSAny, UncheckedCast_JSDurationFormat_JSObject,
    UncheckedCast_JSExternalObject_JSObject, UncheckedCast_JSFinalizationRegistry_JSAny,
    UncheckedCast_JSFunction_JSAny, UncheckedCast_JSFunction_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSFunction_JSFunction_DirectHandle_JSFunction,
    UncheckedCast_JSFunction_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSFunction_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSFunction_Object_DirectHandle_Object,
    UncheckedCast_JSGeneratorObject_JSObject, UncheckedCast_JSGeneratorObject_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSGeneratorObject_Object_DirectHandle_Object, UncheckedCast_JSGlobalObject_2f2a,
    UncheckedCast_JSGlobalObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSGlobalObject_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSGlobalObject_Object_DirectHandle_Object, UncheckedCast_JSGlobalProxy_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSGlobalProxy_Object_DirectHandle_Object,
    UncheckedCast_JSInterceptorMap_ExtendedMap_DirectHandle_ExtendedMap, UncheckedCast_JSIteratorResult_JSObject,
    UncheckedCast_JSIteratorResult_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSListFormat_JSAny,
    UncheckedCast_JSListFormat_JSObject, UncheckedCast_JSLocale_JSAny, UncheckedCast_JSLocale_JSObject,
    UncheckedCast_JSLocale_Object_DirectHandle_Object, UncheckedCast_JSMapIterator_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSMapIterator_Object_DirectHandle_Object, UncheckedCast_JSMap_JSAny, UncheckedCast_JSMap_JSObject,
    UncheckedCast_JSMap_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSMessageObject_Object_DirectHandle_Object,
    UncheckedCast_JSModuleNamespace_JSObject, UncheckedCast_JSModuleNamespace_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSModuleNamespace_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSNumberFormat_JSAny,
    UncheckedCast_JSNumberFormat_JSObject, UncheckedCast_JSNumberFormat_Object_DirectHandle_Object,
    UncheckedCast_JSObjectOrUndefined_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSObject_HeapObject_DirectHandle_HeapObject, UncheckedCast_JSObject_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSObject_JSArray_DirectHandle_JSArray, UncheckedCast_JSObject_JSFunction_DirectHandle_JSFunction,
    UncheckedCast_JSObject_JSGlobalObject_DirectHandle_JSGlobalObject,
    UncheckedCast_JSObject_JSObject_DirectHandle_JSObject, UncheckedCast_JSObject_JSPromise,
    UncheckedCast_JSObject_JSPrototype_DirectHandle_JSPrototype,
    UncheckedCast_JSObject_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSObject_Object_DirectHandle_Object,
    UncheckedCast_JSObject_Union_JSObject_JSProxy_DirectHandle_Union_JSObject_JSProxy,
    UncheckedCast_JSObject_Union_JSObject_TheHole, UncheckedCast_JSPluralRules_JSAny,
    UncheckedCast_JSPluralRules_JSObject, UncheckedCast_JSPrimitiveWrapper_JSAny,
    UncheckedCast_JSPrimitiveWrapper_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSPrimitiveWrapper_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSPrimitiveWrapper_Object_DirectHandle_Object,
    UncheckedCast_JSPromise_HeapObject_DirectHandle_HeapObject, UncheckedCast_JSPromise_JSObject,
    UncheckedCast_JSPromise_JSPromise_DirectHandle_JSPromise,
    UncheckedCast_JSPromise_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSPromise_Object_DirectHandle_Object,
    UncheckedCast_JSPrototype_Object_DirectHandle_Object, UncheckedCast_JSPrototype_dbbe, UncheckedCast_JSProxy_JSAny,
    UncheckedCast_JSProxy_JSPrototype, UncheckedCast_JSProxy_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSProxy_Object_DirectHandle_Object, UncheckedCast_JSRawJson_JSAny,
    UncheckedCast_JSRawJson_JSObject_DirectHandle_JSObject, UncheckedCast_JSReceiver_4dd0,
    UncheckedCast_JSReceiver_6d0e, UncheckedCast_JSReceiver_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_JSReceiver_JSAny_DirectHandle_JSAny, UncheckedCast_JSReceiver_JSFunction_DirectHandle_JSFunction,
    UncheckedCast_JSReceiver_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSReceiver_JSPrototype_DirectHandle_JSPrototype, UncheckedCast_JSReceiver_JSProxy,
    UncheckedCast_JSReceiver_JSProxy_DirectHandle_JSProxy, UncheckedCast_JSReceiver_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSReceiver_Object_DirectHandle_Object, UncheckedCast_JSReceiver_String__DirectHandle_String_,
    UncheckedCast_JSReceiver_Symbol_DirectHandle_Symbol, UncheckedCast_JSReceiver_cbc9,
    UncheckedCast_JSRegExpResultIndices_JSObject, UncheckedCast_JSRegExp_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSRelativeTimeFormat_JSAny, UncheckedCast_JSRelativeTimeFormat_JSObject,
    UncheckedCast_JSSegmentDataObject_JSObject, UncheckedCast_JSSegmentIterator_JSAny,
    UncheckedCast_JSSegmentIterator_JSObject_DirectHandle_JSObject, UncheckedCast_JSSegmenter_JSAny,
    UncheckedCast_JSSegmenter_JSObject, UncheckedCast_JSSegments_JSAny,
    UncheckedCast_JSSegments_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSSetIterator_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSSetIterator_Object_DirectHandle_Object, UncheckedCast_JSSet_JSAny, UncheckedCast_JSSet_JSObject,
    UncheckedCast_JSSet_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_JSShadowRealm_JSAny,
    UncheckedCast_JSShadowRealm_JSObject_DirectHandle_JSObject, UncheckedCast_JSStringIterator_JSObject,
    UncheckedCast_JSSyncDisposableStack_JSAny, UncheckedCast_JSSyncDisposableStack_JSObject,
    UncheckedCast_JSTemporalDuration_JSAny, UncheckedCast_JSTemporalDuration_JSObject,
    UncheckedCast_JSTemporalDuration_Object_DirectHandle_Object, UncheckedCast_JSTemporalInstant_JSAny,
    UncheckedCast_JSTemporalInstant_JSObject, UncheckedCast_JSTemporalInstant_Object_DirectHandle_Object,
    UncheckedCast_JSTemporalPlainDateTime_JSAny, UncheckedCast_JSTemporalPlainDateTime_JSObject,
    UncheckedCast_JSTemporalPlainDateTime_Object_DirectHandle_Object, UncheckedCast_JSTemporalPlainDate_JSAny,
    UncheckedCast_JSTemporalPlainDate_JSObject, UncheckedCast_JSTemporalPlainDate_Object_DirectHandle_Object,
    UncheckedCast_JSTemporalPlainMonthDay_JSAny, UncheckedCast_JSTemporalPlainMonthDay_JSObject,
    UncheckedCast_JSTemporalPlainMonthDay_Object_DirectHandle_Object, UncheckedCast_JSTemporalPlainTime_JSAny,
    UncheckedCast_JSTemporalPlainTime_JSObject, UncheckedCast_JSTemporalPlainTime_Object_DirectHandle_Object,
    UncheckedCast_JSTemporalPlainYearMonth_JSAny, UncheckedCast_JSTemporalPlainYearMonth_Object_DirectHandle_Object,
    UncheckedCast_JSTemporalZonedDateTime_JSAny, UncheckedCast_JSTemporalZonedDateTime_JSObject,
    UncheckedCast_JSTemporalZonedDateTime_Object_DirectHandle_Object, UncheckedCast_JSTypedArray_JSAny,
    UncheckedCast_JSTypedArray_JSAny_DirectHandle_JSAny,
    UncheckedCast_JSTypedArray_JSArrayBufferView_DirectHandle_JSArrayBufferView,
    UncheckedCast_JSTypedArray_JSObject_DirectHandle_JSObject,
    UncheckedCast_JSTypedArray_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSTypedArray_Object_DirectHandle_Object, UncheckedCast_JSV8BreakIterator_JSAny,
    UncheckedCast_JSV8BreakIterator_JSObject, UncheckedCast_JSWeakCollection_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSWeakRef_Object_DirectHandle_Object, UncheckedCast_JSWrappedFunction_JSObject,
    UncheckedCast_JSWrappedFunction_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_JSWrappedFunction_Object_DirectHandle_Object, UncheckedCast_Managed_BreakIterator_Object,
    UncheckedCast_Managed_Collator_Object, UncheckedCast_Managed_ListFormatter_Object,
    UncheckedCast_Managed_Locale_Object, UncheckedCast_Managed_SimpleDateFormat_Object,
    UncheckedCast_Map_FieldType_DirectHandle_FieldType, UncheckedCast_Map_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_Map_Union_Map_PropertyCell_DirectHandle_Union_Map_PropertyCell, UncheckedCast_Map_c76c,
    UncheckedCast_Module_SourceTextModule_DirectHandle_SourceTextModule, UncheckedCast_MutableBigInt_9ef7,
    UncheckedCast_NameDictionary_FixedArray, UncheckedCast_NameDictionary_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_NameDictionary_Object_DirectHandle_Object, UncheckedCast_NameToIndexHashTable_FixedArray,
    UncheckedCast_Name_Object_DirectHandle_Object, UncheckedCast_Name_String_,
    UncheckedCast_NativeContext_Context_DirectHandle_Context,
    UncheckedCast_NativeContext_NativeContext_DirectHandle_NativeContext,
    UncheckedCast_NativeContext_Object_DirectHandle_Object,
    UncheckedCast_NormalizedMapCache_Object_DirectHandle_Object, UncheckedCast_NumberDictionary_FixedArray,
    UncheckedCast_NumberDictionary_FixedArrayBase_DirectHandle_FixedArrayBase,
    UncheckedCast_NumberDictionary_FixedArray_DirectHandle_FixedArray, UncheckedCast_Number_JSPrimitiveWrapper,
    UncheckedCast_Number_Object_DirectHandle_Object, UncheckedCast_ObjectHashSet_FixedArray,
    UncheckedCast_ObjectHashTable_FixedArray, UncheckedCast_ObjectHashTable_Object_DirectHandle_Object,
    UncheckedCast_ObjectTemplateInfo_Object_DirectHandle_Object, UncheckedCast_ObjectTwoHashTable_FixedArray,
    UncheckedCast_Object_9920, UncheckedCast_Object_BigInt, UncheckedCast_Object_DescriptorArray,
    UncheckedCast_Object_JSAny, UncheckedCast_Object_JSAny_DirectHandle_JSAny, UncheckedCast_Object_JSPrimitiveWrapper,
    UncheckedCast_Object_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_Object_Null,
    UncheckedCast_Object_Object_DirectHandle_Object, UncheckedCast_Object_PropertyArray, UncheckedCast_Object_String_,
    UncheckedCast_Object_Undefined, UncheckedCast_Object_WasmInstanceObject_DirectHandle_WasmInstanceObject,
    UncheckedCast_Object_WasmModuleObject_DirectHandle_WasmModuleObject, UncheckedCast_Object_WasmNull,
    UncheckedCast_Oddball_Object_DirectHandle_Object, UncheckedCast_OrderedHashMap_FixedArray,
    UncheckedCast_OrderedHashSet_FixedArray, UncheckedCast_OrderedHashSet_Object_DirectHandle_Object,
    UncheckedCast_OrderedHashSet_OrderedHashSet, UncheckedCast_OrderedNameDictionary_FixedArray,
    UncheckedCast_PromiseCapability_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_PromiseReactionJobTask_Microtask_DirectHandle_Microtask,
    UncheckedCast_PromiseReaction_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_PromiseReaction_Object_DirectHandle_Object, UncheckedCast_PropertyCell_42d9,
    UncheckedCast_PropertyCell_5cfc, UncheckedCast_PrototypeInfo_Object_DirectHandle_Object,
    UncheckedCast_RegExpDataWrapper_Object_DirectHandle_Object, UncheckedCast_RegExpData_TrustedObject,
    UncheckedCast_RegExpMatchInfo_Object_DirectHandle_Object, UncheckedCast_RegisteredSymbolTable_FixedArray,
    UncheckedCast_ScopeInfo_5648, UncheckedCast_Script_Object_DirectHandle_Object, UncheckedCast_SeqOneByteString_460e,
    UncheckedCast_SeqOneByteString_SeqString_DirectHandle_SeqString,
    UncheckedCast_SeqOneByteString_String__DirectHandle_String_, UncheckedCast_SeqOneByteString_a446,
    UncheckedCast_SeqString_String__DirectHandle_String_, UncheckedCast_SeqTwoByteString_5116,
    UncheckedCast_SeqTwoByteString_SeqString_DirectHandle_SeqString,
    UncheckedCast_SeqTwoByteString_String__DirectHandle_String_, UncheckedCast_SeqTwoByteString_b3cc,
    UncheckedCast_SharedFunctionInfo_HeapObject_DirectHandle_HeapObject, UncheckedCast_SharedFunctionInfo_JSAny,
    UncheckedCast_SharedFunctionInfo_Object_DirectHandle_Object, UncheckedCast_SimpleNameDictionary_FixedArray,
    UncheckedCast_SlicedString_String__DirectHandle_String_, UncheckedCast_SmiStringCache_FixedArray,
    UncheckedCast_Smi_Object_DirectHandle_Object, UncheckedCast_SourceTextModule_2492,
    UncheckedCast_SourceTextModule_Module_DirectHandle_Module, UncheckedCast_StackTraceInfo_Object_DirectHandle_Object,
    UncheckedCast_StoreHandler_Object_DirectHandle_Object, UncheckedCast_StringSet_FixedArray,
    UncheckedCast_String__HeapObject_DirectHandle_HeapObject, UncheckedCast_String__JSAny_DirectHandle_JSAny,
    UncheckedCast_String__JSPrimitiveWrapper, UncheckedCast_String__Name_DirectHandle_Name,
    UncheckedCast_String__Object_DirectHandle_Object,
    UncheckedCast_String__PrimitiveHeapObject_DirectHandle_PrimitiveHeapObject,
    UncheckedCast_String__SeqOneByteString_DirectHandle_SeqOneByteString,
    UncheckedCast_String__SeqTwoByteString_DirectHandle_SeqTwoByteString,
    UncheckedCast_String__String__DirectHandle_String_, UncheckedCast_Symbol_Name_DirectHandle_Name,
    UncheckedCast_Symbol_Object_DirectHandle_Object, UncheckedCast_SyntheticModule_Module_DirectHandle_Module,
    UncheckedCast_TemplateObjectDescription_Object, UncheckedCast_ThinString_String__DirectHandle_String_,
    UncheckedCast_TransitionArray_WeakFixedArray, UncheckedCast_TrustedByteArray_5af3,
    UncheckedCast_Tuple2_Object_DirectHandle_Object, UncheckedCast_Uint8JSTypedArray_JSAny,
    UncheckedCast_Union_JSObject_JSProxy_JSAny_DirectHandle_JSAny,
    UncheckedCast_Union_Smi_JSFunction_Object_DirectHandle_Object, UncheckedCast_WasmArray_Object_DirectHandle_Object,
    UncheckedCast_WasmCapiFunction_JSFunction_DirectHandle_JSFunction,
    UncheckedCast_WasmCapiFunction_JSReceiver_DirectHandle_JSReceiver, UncheckedCast_WasmCustomMapWrapper_JSObject,
    UncheckedCast_WasmCustomMapWrapper_Object_DirectHandle_Object, UncheckedCast_WasmCustomMap_Map_DirectHandle_Map,
    UncheckedCast_WasmCustomMap_Object_DirectHandle_Object,
    UncheckedCast_WasmExceptionPackage_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmExceptionPackage_Object_DirectHandle_Object,
    UncheckedCast_WasmExportedFunction_JSFunction_DirectHandle_JSFunction,
    UncheckedCast_WasmFuncRef_Object_DirectHandle_Object,
    UncheckedCast_WasmGlobalObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmGlobalObject_Object_DirectHandle_Object,
    UncheckedCast_WasmInstanceObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmInstanceObject_Object_DirectHandle_Object,
    UncheckedCast_WasmMemoryObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmMemoryObject_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_WasmMemoryObject_Object_DirectHandle_Object,
    UncheckedCast_WasmModuleObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmModuleObject_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_WasmModuleObject_Object_DirectHandle_Object, UncheckedCast_WasmObject_Object_DirectHandle_Object,
    UncheckedCast_WasmStruct_Object_DirectHandle_Object,
    UncheckedCast_WasmSuspendingObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmTableObject_JSObject_DirectHandle_JSObject,
    UncheckedCast_WasmTableObject_Object_DirectHandle_Object,
    UncheckedCast_WasmTagObject_JSObject_DirectHandle_JSObject, UncheckedCast_WasmTagObject_Object_DirectHandle_Object,
    UncheckedCast_WasmValueObject_JSObject, UncheckedCast_WasmValueObject_JSReceiver_DirectHandle_JSReceiver,
    UncheckedCast_WeakFixedArray_HeapObject_DirectHandle_HeapObject,
    UncheckedCast_WeakFixedArray_Object_DirectHandle_Object, UncheckedCast_WeakFixedArray_WeakFixedArray,
    UncheckedCast_a0d9, UncheckedCast_a50d, UncheckedCast_a83a, UncheckedCast_a940, UncheckedCast_abd0,
    UncheckedCast_abea, UncheckedCast_b450, UncheckedCast_b6ff, UncheckedCast_b78e, UncheckedCast_c701,
    UncheckedCast_c829, UncheckedCast_cc47, UncheckedCast_cc90, UncheckedCast_cdf7, UncheckedCast_d1fc,
    UncheckedCast_d2a7, UncheckedCast_d933, UncheckedCast_dec3, UncheckedCast_e05c, UncheckedCast_e50d,
    UncheckedCast_f190, UncheckedCast_f5c7, UncheckedCast_f697, UncheckedCast_f70a, UncheckedCast_f713,
    UncheckedCast_fa69, UncheckedCast_fb1e, UncheckedCast_fdcf,
};
use crate::src::handles::maybe_handles::{
    MaybeHandle_JSAny, MaybeHandle_JSDate, MaybeHandle_JSMap, MaybeHandle_JSObject, MaybeHandle_JSReceiver,
    MaybeHandle_JSSet, MaybeHandle_Map, MaybeHandle_Object, MaybeHandle_String_, UncheckedCast_JSDate_JSObject,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::{CastTraits_LargePage, LargePage};
use crate::src::heap::mutable_page::{CastTraits_MutablePage, MutablePage};
use crate::src::heap::normal_page::{CastTraits_NormalPage, NormalPage};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::dictionary::{
    Dictionary_0d07, Dictionary_GlobalDictionary_84a6, Dictionary_NameDictionary_67b6,
    Dictionary_NumberDictionary_34b2, Dictionary_ffec,
};
use crate::src::objects::fixed_array::{TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::{
    CastTraits_AccessorPair, CastTraits_ArrayBoilerplateDescription, CastTraits_ExternalOneByteString,
    CastTraits_ExternalString, CastTraits_FixedArray, CastTraits_FreeSpace, CastTraits_HeapNumber,
    CastTraits_InternalizedString, CastTraits_JSProxy, CastTraits_Map, CastTraits_Name, CastTraits_PrototypeInfo,
    CastTraits_PrototypeSharedClosureInfo, CastTraits_RegExpDataWrapper, CastTraits_ScopeInfo, CastTraits_Script,
    CastTraits_SeqOneByteString, CastTraits_SlicedString, CastTraits_String_, CastTraits_Symbol, CastTraits_ThinString,
    CastTraits_Tuple2, HeapObject,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::map::{CastTraits_ExtendedMap, Map};
use crate::src::objects::module::{
    CastTraits_48ef, CastTraits_InState_SourceTextModule_1, CastTraits_InState_SourceTextModule_1_2,
    CastTraits_InState_SourceTextModule_3, CastTraits_bae5, CastTraits_d760, Module,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraits_3d06, CastTraits_4a19, CastTraits_587c, CastTraits_744c, CastTraits_AtomRegExpData, CastTraits_BigInt,
    CastTraits_Boolean, CastTraits_BytecodeArray, CastTraits_Code, CastTraits_ContextCell, CastTraits_CppGCManagedBase,
    CastTraits_DataHandler, CastTraits_Hole, CastTraits_InstructionStream, CastTraits_InterpreterData,
    CastTraits_IrRegExpData, CastTraits_JSArgumentsObject, CastTraits_JSArray, CastTraits_JSArrayBuffer,
    CastTraits_JSArrayIterator, CastTraits_JSAsyncFunctionObject, CastTraits_JSBoundFunction, CastTraits_JSDate,
    CastTraits_JSFunction, CastTraits_JSGeneratorObject, CastTraits_JSGlobalObject, CastTraits_JSGlobalProxy,
    CastTraits_JSMap, CastTraits_JSMapIterator, CastTraits_JSObject, CastTraits_JSPrimitiveWrapper,
    CastTraits_JSPromise, CastTraits_JSReceiver, CastTraits_JSRegExp, CastTraits_JSSet, CastTraits_JSSetIterator,
    CastTraits_JSTypedArray, CastTraits_JSWeakMap, CastTraits_JSWeakSet, CastTraits_JSWrappedFunction,
    CastTraits_Module, CastTraits_NativeContext, CastTraits_ObjectBoilerplateDescription, CastTraits_OptimizedOut,
    CastTraits_RegExpData, CastTraits_SharedFunctionInfo, CastTraits_SourceTextModule, CastTraits_SyntheticModule,
    CastTraits_TemplateInfo, CastTraits_TheHole, CastTraits_TrustedByteArray, CastTraits_TrustedFixedArray,
    CastTraits_TrustedObject, CastTraits_UncompiledData, CastTraits_UncompiledDataWithPreparseData,
    CastTraits_WasmDispatchTable, CastTraits_WasmExportedFunctionData, CastTraits_WasmFuncRef,
    CastTraits_WasmFunctionData, CastTraits_WasmImportData, CastTraits_WasmInstanceObject, CastTraits_WasmModuleObject,
    CastTraits_WasmNull, CastTraits_WasmObject, CastTraits_WasmTrustedInstanceData,
};
use crate::src::objects::oddball::{
    CastTraits_False, CastTraits_Null, CastTraits_Oddball, CastTraits_True, CastTraits_Undefined,
};
use crate::src::objects::string::{ConsString, SeqString, String_};
use crate::src::objects::tagged::{
    Tagged_0862, Tagged_0e25, Tagged_0ec5, Tagged_1340, Tagged_137b, Tagged_19df, Tagged_1cd4, Tagged_1f9b,
    Tagged_211f, Tagged_24bc, Tagged_2a73, Tagged_2e84, Tagged_2f4e, Tagged_318a, Tagged_3308, Tagged_466b,
    Tagged_487e, Tagged_4e56, Tagged_531d, Tagged_5761, Tagged_5b87, Tagged_5e7b, Tagged_69f1, Tagged_7ba8,
    Tagged_803d, Tagged_8a87, Tagged_8d14, Tagged_8d97, Tagged_99a5, Tagged_99ae, Tagged_9a5c, Tagged_9b98,
    Tagged_9f24, Tagged_AbstractCode, Tagged_AccessCheckInfo, Tagged_AccessorInfo, Tagged_AccessorPair,
    Tagged_AliasedArgumentsEntry, Tagged_AllocationSite, Tagged_ArrayBoilerplateDescription, Tagged_ArrayList,
    Tagged_AsyncGeneratorRequest, Tagged_AsyncResumeTask, Tagged_AtomRegExpData, Tagged_BigInt, Tagged_BigIntBase,
    Tagged_Boolean, Tagged_BreakPoint, Tagged_BreakPointInfo, Tagged_ByteArray, Tagged_BytecodeArray,
    Tagged_BytecodeWrapper, Tagged_CallSiteInfo, Tagged_CallableTask, Tagged_CallbackTask, Tagged_Cell,
    Tagged_ClassBoilerplate, Tagged_ClassPositions, Tagged_ClosureFeedbackCellArray, Tagged_Code, Tagged_CodeWrapper,
    Tagged_CompilationCacheTable, Tagged_ConsString, Tagged_Context, Tagged_ContextCell, Tagged_CoverageInfo,
    Tagged_CppGCManagedBase, Tagged_CppGCManaged_BackingStore, Tagged_CppGCManaged_CodeCacheForTesting,
    Tagged_CppGCManaged_Duration, Tagged_CppGCManaged_Instant, Tagged_CppGCManaged_NativeModule,
    Tagged_CppGCManaged_PlainDate, Tagged_CppGCManaged_PlainDateTime, Tagged_CppGCManaged_PlainMonthDay,
    Tagged_CppGCManaged_PlainTime, Tagged_CppGCManaged_PlainYearMonth, Tagged_CppGCManaged_PluralRulesInternal,
    Tagged_CppGCManaged_WasmStreaming, Tagged_CppGCManaged_ZonedDateTime, Tagged_CppHeapExternalObject,
    Tagged_DataHandler, Tagged_DebugInfo, Tagged_DebugScriptScopeInfo, Tagged_DeoptimizationData,
    Tagged_DeoptimizationFrameTranslation, Tagged_DeoptimizationLiteralArray, Tagged_DependentCode,
    Tagged_DescriptorArray, Tagged_DictionaryTemplateInfo, Tagged_DoubleStringCache, Tagged_EmbedderDataArray,
    Tagged_EnumCache, Tagged_EphemeronHashTable, Tagged_ErrorStackData, Tagged_ExposedTrustedObject,
    Tagged_ExtendedMap, Tagged_ExternalOneByteString, Tagged_ExternalString, Tagged_ExternalTwoByteString,
    Tagged_False, Tagged_FeedbackCell, Tagged_FeedbackMetadata, Tagged_FeedbackVector, Tagged_FieldType,
    Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_FixedArrayExact, Tagged_FixedDoubleArray, Tagged_FixedInt32Array,
    Tagged_FixedUInt16Array, Tagged_FixedUInt32Array, Tagged_ForInEnumeratorHolder, Tagged_Foreign, Tagged_FreeSpace,
    Tagged_FreshlyAllocatedBigInt, Tagged_FunctionTemplateInfo, Tagged_FunctionTemplateRareData, Tagged_GcSafeCode,
    Tagged_GlobalDictionary, Tagged_HashSeedWrapper, Tagged_HeapNumber, Tagged_HeapObject, Tagged_HeapObjectReference,
    Tagged_Hole, Tagged_InState_Module_1, Tagged_InState_Module_1_2, Tagged_InState_Module_3, Tagged_InstructionStream,
    Tagged_InterceptorInfo, Tagged_InternalizedString, Tagged_InterpreterData, Tagged_IrRegExpData,
    Tagged_JSAPIObjectWithEmbedderSlots, Tagged_JSAny, Tagged_JSArgumentsObject, Tagged_JSArray, Tagged_JSArrayBuffer,
    Tagged_JSArrayBufferView, Tagged_JSArrayIterator, Tagged_JSAsyncDisposableStack, Tagged_JSAsyncFromSyncIterator,
    Tagged_JSAsyncFunctionObject, Tagged_JSAsyncGeneratorObject, Tagged_JSBoundFunction, Tagged_JSCallable,
    Tagged_JSCollator, Tagged_JSCollection, Tagged_JSCollectionIterator, Tagged_JSCustomElementsObject,
    Tagged_JSDataView, Tagged_JSDataViewOrRabGsabDataView, Tagged_JSDate, Tagged_JSDateTimeFormat,
    Tagged_JSDeferredModuleNamespace, Tagged_JSDetachedTypedArray, Tagged_JSDisplayNames, Tagged_JSDisposableStackBase,
    Tagged_JSDurationFormat, Tagged_JSExternalObject, Tagged_JSFinalizationRegistry, Tagged_JSFunction,
    Tagged_JSFunctionWithPrototype, Tagged_JSFunctionWithoutPrototype, Tagged_JSGeneratorObject, Tagged_JSGlobalObject,
    Tagged_JSGlobalProxy, Tagged_JSInterceptorMap, Tagged_JSIteratorConcatHelper, Tagged_JSIteratorDropHelper,
    Tagged_JSIteratorFilterHelper, Tagged_JSIteratorFlatMapHelper, Tagged_JSIteratorHelper,
    Tagged_JSIteratorHelperSimple, Tagged_JSIteratorMapHelper, Tagged_JSIteratorTakeHelper, Tagged_JSIteratorZipHelper,
    Tagged_JSIteratorZipKeyedHelper, Tagged_JSListFormat, Tagged_JSLocale, Tagged_JSMap, Tagged_JSMapIterator,
    Tagged_JSMessageObject, Tagged_JSModuleNamespace, Tagged_JSNumberFormat, Tagged_JSObject,
    Tagged_JSObjectWithEmbedderSlots, Tagged_JSPluralRules, Tagged_JSPrimitiveWrapper, Tagged_JSPromise,
    Tagged_JSPrototype, Tagged_JSProxy, Tagged_JSRabGsabDataView, Tagged_JSRawJson, Tagged_JSReceiver, Tagged_JSRegExp,
    Tagged_JSRegExpStringIterator, Tagged_JSRelativeTimeFormat, Tagged_JSSegmentDataObject, Tagged_JSSegmentIterator,
    Tagged_JSSegmenter, Tagged_JSSegments, Tagged_JSSet, Tagged_JSSetIterator, Tagged_JSShadowRealm,
    Tagged_JSSpecialObject, Tagged_JSStringIterator, Tagged_JSSyncDisposableStack, Tagged_JSTemporalDuration,
    Tagged_JSTemporalInstant, Tagged_JSTemporalPlainDate, Tagged_JSTemporalPlainDateTime,
    Tagged_JSTemporalPlainMonthDay, Tagged_JSTemporalPlainTime, Tagged_JSTemporalPlainYearMonth,
    Tagged_JSTemporalZonedDateTime, Tagged_JSTypedArray, Tagged_JSV8BreakIterator, Tagged_JSValidIteratorWrapper,
    Tagged_JSWeakCollection, Tagged_JSWeakMap, Tagged_JSWeakRef, Tagged_JSWeakSet, Tagged_JSWrappedFunction,
    Tagged_LoadHandler, Tagged_Managed_BreakIterator, Tagged_Managed_Collator, Tagged_Managed_DateIntervalFormat,
    Tagged_Managed_ListFormatter, Tagged_Managed_Locale, Tagged_Managed_LocalizedNumberFormatter,
    Tagged_Managed_SimpleDateFormat, Tagged_Map, Tagged_MaybeObject, Tagged_MegaDomHandler, Tagged_Microtask,
    Tagged_Module, Tagged_ModuleRequest, Tagged_MutableBigInt, Tagged_Name, Tagged_NameDictionary,
    Tagged_NameToIndexHashTable, Tagged_NativeContext, Tagged_NormalizedMapCache, Tagged_Null, Tagged_Number,
    Tagged_NumberDictionary, Tagged_Object, Tagged_ObjectBoilerplateDescription, Tagged_ObjectHashSet,
    Tagged_ObjectHashTable, Tagged_ObjectTemplateInfo, Tagged_ObjectTwoHashTable, Tagged_Oddball,
    Tagged_OnHeapBasicBlockProfilerData, Tagged_OptimizedOut, Tagged_OrderedHashMap, Tagged_OrderedHashSet,
    Tagged_OrderedNameDictionary, Tagged_PodArray_State, Tagged_PodArray_pair_i32_i32, Tagged_PreparseData,
    Tagged_PrimitiveHeapObject, Tagged_PromiseCapability, Tagged_PromiseFulfillReactionJobTask, Tagged_PromiseReaction,
    Tagged_PromiseReactionJobTask, Tagged_PromiseRejectReactionJobTask, Tagged_PromiseResolveThenableJobTask,
    Tagged_PropertyArray, Tagged_PropertyCell, Tagged_PropertyDescriptorObject, Tagged_ProtectedFixedArray,
    Tagged_ProtectedWeakFixedArray, Tagged_PrototypeInfo, Tagged_PrototypeSharedClosureInfo,
    Tagged_ReadOnly_ArgumentsMarker, Tagged_ReadOnly_ArrayList, Tagged_ReadOnly_ByteArray, Tagged_ReadOnly_Cell,
    Tagged_ReadOnly_ContextCell, Tagged_ReadOnly_DescriptorArray, Tagged_ReadOnly_EnumCache,
    Tagged_ReadOnly_ExceptionHole, Tagged_ReadOnly_False, Tagged_ReadOnly_FeedbackCell,
    Tagged_ReadOnly_FeedbackMetadata, Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_HashSeedWrapper,
    Tagged_ReadOnly_HashTableHole, Tagged_ReadOnly_HeapNumber, Tagged_ReadOnly_InterceptorInfo,
    Tagged_ReadOnly_InternalizedString, Tagged_ReadOnly_Map, Tagged_ReadOnly_NameDictionary, Tagged_ReadOnly_Null,
    Tagged_ReadOnly_NumberDictionary, Tagged_ReadOnly_OptimizedOut, Tagged_ReadOnly_OrderedHashMap,
    Tagged_ReadOnly_OrderedHashSet, Tagged_ReadOnly_OrderedNameDictionary, Tagged_ReadOnly_PromiseHole,
    Tagged_ReadOnly_PropertyArray, Tagged_ReadOnly_PropertyCellHole, Tagged_ReadOnly_RegisteredSymbolTable,
    Tagged_ReadOnly_ScopeInfo, Tagged_ReadOnly_SelfReferenceMarker, Tagged_ReadOnly_StaleRegister,
    Tagged_ReadOnly_String_, Tagged_ReadOnly_SwissNameDictionary, Tagged_ReadOnly_Symbol, Tagged_ReadOnly_TdzHole,
    Tagged_ReadOnly_TerminationException, Tagged_ReadOnly_TheHole, Tagged_ReadOnly_True, Tagged_ReadOnly_Undefined,
    Tagged_ReadOnly_UninitializedHole, Tagged_ReadOnly_WasmNull, Tagged_ReadOnly_WeakArrayList,
    Tagged_ReadOnly_WeakFixedArray, Tagged_RegExpBoilerplateDescription, Tagged_RegExpData, Tagged_RegExpDataWrapper,
    Tagged_RegExpMatchInfo, Tagged_RegisteredSymbolTable, Tagged_ScopeInfo, Tagged_Script, Tagged_ScriptContextTable,
    Tagged_ScriptOrModule, Tagged_SeqOneByteString, Tagged_SeqString, Tagged_SeqTwoByteString,
    Tagged_SharedFunctionInfo, Tagged_SharedFunctionInfoWrapper, Tagged_SimpleNameDictionary,
    Tagged_SimpleNumberDictionary, Tagged_SlicedString, Tagged_SloppyArgumentsElements, Tagged_SmallOrderedHashMap,
    Tagged_SmallOrderedHashSet, Tagged_SmallOrderedNameDictionary, Tagged_Smi, Tagged_SmiStringCache, Tagged_SortState,
    Tagged_SourceTextModule, Tagged_SourceTextModuleInfo, Tagged_SourceTextModuleInfoEntry, Tagged_StackFrameInfo,
    Tagged_StackTraceInfo, Tagged_StoreHandler, Tagged_StringSet, Tagged_String_, Tagged_Struct,
    Tagged_SwissNameDictionary, Tagged_Symbol, Tagged_SyntheticModule, Tagged_TaggedIndex, Tagged_TemplateInfo,
    Tagged_TemplateInfoWithProperties, Tagged_TemplateLiteralObject, Tagged_TemplateObjectDescription, Tagged_TheHole,
    Tagged_ThinString, Tagged_TransitionArray, Tagged_True, Tagged_TrustedByteArray, Tagged_TrustedFixedArray,
    Tagged_TrustedFixedArrayBase, Tagged_TrustedForeign, Tagged_TrustedManaged_BackingStore,
    Tagged_TrustedManaged_NativeModule, Tagged_TrustedObject, Tagged_TrustedPodArray_InliningPosition,
    Tagged_TrustedWeakFixedArray, Tagged_Tuple2, Tagged_TurbofanBitsetType, Tagged_TurbofanHeapConstantType,
    Tagged_TurbofanOtherNumberConstantType, Tagged_TurbofanRangeType, Tagged_TurbofanType, Tagged_TurbofanUnionType,
    Tagged_TurboshaftFloat64RangeType, Tagged_TurboshaftFloat64SetType, Tagged_TurboshaftFloat64Type,
    Tagged_TurboshaftType, Tagged_TurboshaftWord32RangeType, Tagged_TurboshaftWord32SetType,
    Tagged_TurboshaftWord32Type, Tagged_TurboshaftWord64RangeType, Tagged_TurboshaftWord64SetType,
    Tagged_TurboshaftWord64Type, Tagged_UncompiledData, Tagged_UncompiledDataWithPreparseData, Tagged_Undefined,
    Tagged_UninitializedHeapNumber, Tagged_Union_ArrayList_Undefined, Tagged_Union_ByteArray_FixedArray,
    Tagged_Union_Cell_Undefined, Tagged_Union_Code_BytecodeArray, Tagged_Union_CoverageInfo_Undefined,
    Tagged_Union_DependentCode_Map, Tagged_Union_DescriptorArray_WasmStruct, Tagged_Union_ExceptionHole_String_,
    Tagged_Union_JSArrayBuffer_Undefined, Tagged_Union_JSFunction_Smi, Tagged_Union_JSFunction_Undefined,
    Tagged_Union_JSPromise_Undefined, Tagged_Union_JSReceiver_Undefined, Tagged_Union_Name_Smi,
    Tagged_Union_Name_Undefined, Tagged_Union_ScopeInfo_TheHole, Tagged_Union_ScopeInfo_Undefined,
    Tagged_Union_SharedFunctionInfo_Script, Tagged_Union_Smi_AllocationSite, Tagged_Union_Smi_BytecodeArray,
    Tagged_Union_Smi_Code, Tagged_Union_Smi_CppGCManagedBase, Tagged_Union_Smi_FixedArray,
    Tagged_Union_Smi_FixedArray_Undefined, Tagged_Union_Smi_JSObject, Tagged_Union_Smi_LoadHandler,
    Tagged_Union_Smi_PromiseReaction, Tagged_Union_Smi_SharedFunctionInfo, Tagged_Union_Smi_String_,
    Tagged_Union_Smi_String__ScopeInfo, Tagged_Union_Smi_TrustedByteArray, Tagged_Union_Smi_TrustedFixedArray,
    Tagged_Union_Smi_TrustedObject, Tagged_Union_Smi_UncompiledData, Tagged_Union_Smi_Undefined,
    Tagged_Union_Smi_WasmCapiFunctionData, Tagged_Union_Smi_WasmFunctionData, Tagged_Union_Smi_WeakArrayList,
    Tagged_Union_SourceTextModule_TheHole, Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject,
    Tagged_Union_TheHole_StringSet, Tagged_Union_TheHole_WeakFixedArray, Tagged_Union_Undefined_AccessCheckInfo,
    Tagged_Union_Undefined_FixedDoubleArray, Tagged_Union_Undefined_InterceptorInfo, Tagged_Union_Undefined_JSReceiver,
    Tagged_Union_Undefined_WeakCell, Tagged_Union_WeakArrayList_Undefined, Tagged_Union_WeakCell_Undefined,
    Tagged_WasmArray, Tagged_WasmCapiFunction, Tagged_WasmCapiFunctionData, Tagged_WasmContinuationObject,
    Tagged_WasmCustomMap, Tagged_WasmCustomMapWrapper, Tagged_WasmDispatchTable, Tagged_WasmDispatchTableForImports,
    Tagged_WasmExceptionPackage, Tagged_WasmExceptionTag, Tagged_WasmExportedFunction, Tagged_WasmExportedFunctionData,
    Tagged_WasmExternalFunction, Tagged_WasmFastApiCallData, Tagged_WasmFuncRef, Tagged_WasmFunctionData,
    Tagged_WasmGlobalObject, Tagged_WasmImportData, Tagged_WasmInstanceObject, Tagged_WasmInternalFunction,
    Tagged_WasmMemoryObject, Tagged_WasmModuleObject, Tagged_WasmNull, Tagged_WasmObject, Tagged_WasmResumeData,
    Tagged_WasmStackObject, Tagged_WasmStringViewIter, Tagged_WasmStruct, Tagged_WasmSuspenderObject,
    Tagged_WasmSuspendingObject, Tagged_WasmTableObject, Tagged_WasmTagObject, Tagged_WasmTrustedInstanceData,
    Tagged_WasmTypeInfo, Tagged_WasmValueObject, Tagged_WeakArrayList, Tagged_WeakCell, Tagged_WeakFixedArray,
    Tagged_WeakHomomorphicFixedArray, Tagged_a326, Tagged_a4a9, Tagged_a5ac, Tagged_a613, Tagged_a697, Tagged_ac1b,
    Tagged_accb, Tagged_ad52, Tagged_af7b, Tagged_afe1, Tagged_b0e7, Tagged_b477, Tagged_ba1b, Tagged_bf90,
    Tagged_c912, Tagged_ca7e, Tagged_cc7d, Tagged_d16a, Tagged_d2ec, Tagged_d38a, Tagged_d7e1, Tagged_d84f,
    Tagged_e0e9, Tagged_e5ba, Tagged_e64c, Tagged_e6f4, Tagged_ea67, Tagged_eaed, Tagged_efc8,
    internal_Tagged_f805_8f805,
};
use crate::src::sandbox::sandbox::OutsideSandbox;

// CastTraitsImpl<T>::AllowFrom accepts any tagged source and checks membership
// in T, including reference strength. This is what Is<T> and the Cast family
// call. Do not specialize for object types; the primary template forwards to
// CastTraits<T>. Only structural targets (Weak, Union, ClearedWeakValue)
// specialize it.
//
// The static source type is kept as narrow as possible: Tagged<Union<...>> of
// heap objects only derives from Tagged<HeapObject>, so overload resolution
// picks the HeapObject overload of CastTraits<T>::AllowFrom and skips the Smi
// check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_AccessorPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ArrayBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_AtomRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_BigInt {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Boolean {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_BytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Code {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ContextCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_CppGCManaged_NativeModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_DataHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ExtendedMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ExternalOneByteString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ExternalString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_False {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_FreeSpace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_HeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Hole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_InstructionStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_InternalizedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_InterpreterData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_IrRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSArgumentsObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSArrayIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSAsyncFunctionObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSBoundFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSDate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_cd90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSGeneratorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSGlobalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSGlobalProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSMapIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSPrimitiveWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSPromise {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSReceiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSRegExp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSSetIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSTypedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSWeakMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSWeakSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSWrappedFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_InState_SourceTextModule_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_26e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_5f0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_InState_SourceTextModule_1_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_InState_SourceTextModule_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_7b8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_NativeContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Null {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ObjectBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Oddball {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_OptimizedOut {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_PrototypeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_PrototypeSharedClosureInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_RegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_RegExpDataWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Script {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_SeqOneByteString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_SlicedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_SourceTextModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Symbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_SyntheticModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_TemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_TheHole {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ThinString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_True {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_TrustedByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_TrustedFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_TrustedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Tuple2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_UncompiledData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_UncompiledDataWithPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_f8f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_464b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_855c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Undefined {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmDispatchTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmExportedFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmFuncRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmImportData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmInstanceObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmModuleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmNull {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmTrustedInstanceData {
    pub _empty: u8,
}

impl CastTraitsImpl_AccessorPair {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_AccessorPair::AllowFrom(value) }
}

impl CastTraitsImpl_ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_ArrayBoilerplateDescription::AllowFrom(value)
    }
}

impl CastTraitsImpl_AtomRegExpData {
    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_AtomRegExpData::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_BigInt {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_BigInt::AllowFrom(value) }
}

impl CastTraitsImpl_Boolean {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Boolean::AllowFrom(value) }
}

impl CastTraitsImpl_BytecodeArray {
    #[inline]
    pub unsafe fn AllowFrom_ExposedTrustedObject(value: Tagged_ExposedTrustedObject) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_BytecodeArray::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_ee46(value: Tagged_5761) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_9618(value: internal_Tagged_f805_8f805) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Code_BytecodeArray(value: Tagged_Union_Code_BytecodeArray) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_BytecodeArray::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_Code {
    #[inline]
    pub unsafe fn AllowFrom_AbstractCode(value: Tagged_AbstractCode) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_ExposedTrustedObject(value: Tagged_ExposedTrustedObject) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Code::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_015b(value: Tagged_a326) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_c878(value: internal_Tagged_f805_8f805) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_Code(value: Tagged_Union_Smi_Code) -> bool {
        CastTraits_Code::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_Code::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_ContextCell {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_ContextCell::AllowFrom(value) }
}

impl CastTraitsImpl_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_CppGCManagedBase::AllowFrom(value)
    }
}

impl CastTraitsImpl_DataHandler {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_DataHandler::AllowFrom(value) }
}

impl CastTraitsImpl_ExtendedMap {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_ExtendedMap::AllowFrom(value) }
}

impl CastTraitsImpl_ExternalOneByteString {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_ExternalOneByteString::AllowFrom(value)
    }
}

impl CastTraitsImpl_ExternalString {
    #[inline]
    pub unsafe fn AllowFrom_String_(value: Tagged_String_) -> bool { CastTraits_ExternalString::AllowFrom(value.base) }
}

impl CastTraitsImpl_False {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_False::AllowFrom(value) }
}

impl CastTraitsImpl_FixedArray {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_FixedArray::AllowFrom(value) }
}

impl CastTraitsImpl_FreeSpace {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_FreeSpace::AllowFrom(value) }
}

impl CastTraitsImpl_HeapNumber {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_HeapNumber::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_JSAny(value: Tagged_JSAny) -> bool { CastTraits_HeapNumber::AllowFrom(value.base) }
}

impl CastTraitsImpl_HeapObject {
    #[inline]
    pub unsafe fn AllowFrom_AllocationSite(value: Tagged_AllocationSite) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_ArrayBoilerplateDescription(value: Tagged_ArrayBoilerplateDescription) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_BytecodeArray(value: Tagged_BytecodeArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Cell(value: Tagged_Cell) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_ClosureFeedbackCellArray(value: Tagged_ClosureFeedbackCellArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Code(value: Tagged_Code) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Context(value: Tagged_Context) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_DescriptorArray(value: Tagged_DescriptorArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_FeedbackCell(value: Tagged_FeedbackCell) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_FieldType(value: Tagged_FieldType) -> bool { CastTraits_HeapObject::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_FixedArray(value: Tagged_FixedArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_FixedArrayBase(value: Tagged_FixedArrayBase) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_FunctionTemplateInfo(value: Tagged_FunctionTemplateInfo) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_HeapNumber(value: Tagged_HeapNumber) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_InternalizedString(value: Tagged_InternalizedString) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSArray(value: Tagged_JSArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSFunction(value: Tagged_JSFunction) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSGlobalObject(value: Tagged_JSGlobalObject) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSGlobalProxy(value: Tagged_JSGlobalProxy) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSModuleNamespace(value: Tagged_JSModuleNamespace) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSObject(value: Tagged_JSObject) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Map(value: Tagged_Map) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Name(value: Tagged_Name) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_NativeContext(value: Tagged_NativeContext) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_HeapObject::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_ObjectBoilerplateDescription(value: Tagged_ObjectBoilerplateDescription) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_PropertyCell(value: Tagged_PropertyCell) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_PrototypeInfo(value: Tagged_PrototypeInfo) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_RegExpBoilerplateDescription(value: Tagged_RegExpBoilerplateDescription) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_ScopeInfo(value: Tagged_ScopeInfo) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_ScriptContextTable(value: Tagged_ScriptContextTable) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_SeqOneByteString(value: Tagged_SeqOneByteString) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_SeqTwoByteString(value: Tagged_SeqTwoByteString) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_SharedFunctionInfo(value: Tagged_SharedFunctionInfo) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Smi(value: Tagged_Smi) -> bool {
        CastTraits_HeapObject::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }

    #[inline]
    pub unsafe fn AllowFrom_String_(value: Tagged_String_) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_TemplateObjectDescription(value: Tagged_TemplateObjectDescription) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_TrustedByteArray(value: Tagged_TrustedByteArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSCallable(value: Tagged_JSCallable) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_da5b(value: Tagged_5e7b) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSPrototype(value: Tagged_JSPrototype) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_AllocationSite(value: Tagged_Union_Smi_AllocationSite) -> bool {
        CastTraits_HeapObject::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_cebe(value: Tagged_accb) -> bool { CastTraits_HeapObject::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_JSAny(value: Tagged_JSAny) -> bool { CastTraits_HeapObject::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_Number(value: Tagged_Number) -> bool { CastTraits_HeapObject::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_c74f(value: Tagged_b0e7) -> bool { CastTraits_HeapObject::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_79e4(value: Tagged_1f9b) -> bool { CastTraits_HeapObject::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_Union_TheHole_JSObject(value: Tagged_Union_TheHole_JSObject) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_eb2f(value: Tagged_69f1) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_785d(value: Tagged_8a87) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_WasmInternalFunction(value: Tagged_WasmInternalFunction) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_WasmTrustedInstanceData(value: Tagged_WasmTrustedInstanceData) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_WeakHomomorphicFixedArray(value: Tagged_WeakHomomorphicFixedArray) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_Hole {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_Hole::AllowFrom(value) }
}

impl CastTraitsImpl_InstructionStream {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_InstructionStream::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_InstructionStream::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_InternalizedString {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_InternalizedString::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Name(value: Tagged_Name) -> bool {
        CastTraits_InternalizedString::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_InternalizedString::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_String_(value: Tagged_String_) -> bool {
        CastTraits_InternalizedString::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_InterpreterData {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_InterpreterData::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_InterpreterData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_a37b(value: Tagged_5761) -> bool {
        CastTraits_InterpreterData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_InterpreterData::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_IrRegExpData {
    #[inline]
    pub unsafe fn AllowFrom_RegExpData(value: Tagged_RegExpData) -> bool {
        CastTraits_IrRegExpData::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_IrRegExpData::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_JSArgumentsObject {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArgumentsObject::AllowFrom(value)
    }
}

impl CastTraitsImpl_JSArray {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSArray::AllowFrom(value) }
}

impl CastTraitsImpl_JSArrayBuffer {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArrayBuffer::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSArrayBuffer::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_Union_JSArrayBuffer_Undefined(value: Tagged_Union_JSArrayBuffer_Undefined) -> bool {
        CastTraits_JSArrayBuffer::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_JSArrayIterator {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArrayIterator::AllowFrom(value)
    }
}

impl CastTraitsImpl_JSAsyncFunctionObject {
    #[inline]
    pub unsafe fn AllowFrom_694c(value: Tagged_0e25) -> bool { CastTraits_JSAsyncFunctionObject::AllowFrom(value.base) }
}

impl CastTraitsImpl_JSBoundFunction {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSBoundFunction::AllowFrom(value) }
}

impl CastTraitsImpl_JSDate {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSDate::AllowFrom(value) }
}

impl CastTraitsImpl_JSFunction {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSFunction::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSFunction::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_fc72(value: Tagged_0e25) -> bool {
        CastTraits_JSFunction::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSAny(value: Tagged_JSAny) -> bool { CastTraits_JSFunction::AllowFrom(value.base) }
}

impl CastTraitsImpl_cd90 {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_3d06::AllowFrom(value) }
}

impl CastTraitsImpl_JSGeneratorObject {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSGeneratorObject::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSGeneratorObject::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_d0b0(value: Tagged_0e25) -> bool {
        CastTraits_JSGeneratorObject::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_JSGlobalObject {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSGlobalObject::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_JSObject(value: Tagged_JSObject) -> bool {
        CastTraits_JSGlobalObject::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_JSGlobalProxy {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSGlobalProxy::AllowFrom(value) }
}

impl CastTraitsImpl_JSMap {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSMap::AllowFrom(value) }
}

impl CastTraitsImpl_JSMapIterator {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSMapIterator::AllowFrom(value) }
}

impl CastTraitsImpl_JSObject {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSObject::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSObject::AllowFrom(value) }
}

impl CastTraitsImpl_JSPrimitiveWrapper {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSPrimitiveWrapper::AllowFrom(value)
    }
}

impl CastTraitsImpl_JSPromise {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSPromise::AllowFrom(value) }
}

impl CastTraitsImpl_JSProxy {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSProxy::AllowFrom(value) }
}

impl CastTraitsImpl_JSReceiver {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSReceiver::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_JSPrototype(value: Tagged_JSPrototype) -> bool {
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSAny(value: Tagged_JSAny) -> bool { CastTraits_JSReceiver::AllowFrom(value.base) }
}

impl CastTraitsImpl_JSRegExp {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSRegExp::AllowFrom(value) }
}

impl CastTraitsImpl_JSSet {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSSet::AllowFrom(value) }
}

impl CastTraitsImpl_JSSetIterator {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSSetIterator::AllowFrom(value) }
}

impl CastTraitsImpl_JSTypedArray {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_JSTypedArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSTypedArray::AllowFrom(value) }
}

impl CastTraitsImpl_JSWeakMap {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSWeakMap::AllowFrom(value) }
}

impl CastTraitsImpl_JSWeakSet {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_JSWeakSet::AllowFrom(value) }
}

impl CastTraitsImpl_JSWrappedFunction {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_JSWrappedFunction::AllowFrom(value) }
}

impl CastTraitsImpl_Map {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Map::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Map::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_Union_DependentCode_Map(value: Tagged_Union_DependentCode_Map) -> bool {
        CastTraits_Map::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_InState_SourceTextModule_3 {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_3(value: Tagged_InState_Module_3) -> bool {
        CastTraits_InState_SourceTextModule_3::AllowFrom_InState_Module_3(value)
    }
}

impl CastTraitsImpl_26e7 {
    #[inline]
    pub unsafe fn AllowFrom_SourceTextModule(value: Tagged_SourceTextModule) -> bool {
        CastTraits_48ef::AllowFrom_SourceTextModule(value)
    }
}

impl CastTraitsImpl_5f0f {
    #[inline]
    pub unsafe fn AllowFrom_SourceTextModule(value: Tagged_SourceTextModule) -> bool {
        CastTraits_d760::AllowFrom_SourceTextModule(value)
    }
}

impl CastTraitsImpl_InState_SourceTextModule_1_2 {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1_2(value: Tagged_InState_Module_1_2) -> bool {
        CastTraits_InState_SourceTextModule_1_2::AllowFrom_InState_Module_1_2(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_f5f2(value: Tagged_d7e1) -> bool {
        CastTraits_InState_SourceTextModule_1_2::AllowFrom_e0af(value)
    }
}

impl CastTraitsImpl_InState_SourceTextModule_1 {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1(value: Tagged_InState_Module_1) -> bool {
        CastTraits_InState_SourceTextModule_1::AllowFrom_InState_Module_1(value)
    }
}

impl CastTraitsImpl_7b8d {
    #[inline]
    pub unsafe fn AllowFrom_Module(value: Tagged_Module) -> bool { CastTraits_bae5::AllowFrom_Module(value) }
}

impl CastTraitsImpl_Module {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Module::AllowFrom(value) }
}

impl CastTraitsImpl_Name {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_Name::AllowFrom(value) }
}

impl CastTraitsImpl_NativeContext {
    #[inline]
    pub unsafe fn AllowFrom_Context(value: Tagged_Context) -> bool { CastTraits_NativeContext::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_NativeContext::AllowFrom(value) }
}

impl CastTraitsImpl_Null {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Null::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Null::AllowFrom(value) }
}

impl CastTraitsImpl_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_ObjectBoilerplateDescription::AllowFrom(value)
    }
}

impl CastTraitsImpl_Oddball {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_Oddball::AllowFrom(value) }
}

impl CastTraitsImpl_OptimizedOut {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_OptimizedOut::AllowFrom(value) }
}

impl CastTraitsImpl_PrototypeInfo {
    #[inline]
    pub unsafe fn AllowFrom_079e(value: Tagged_b0e7) -> bool { CastTraits_PrototypeInfo::AllowFrom(value.base) }
}

impl CastTraitsImpl_PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool {
        CastTraits_PrototypeSharedClosureInfo::AllowFrom(value)
    }
}

impl CastTraitsImpl_RegExpData {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_RegExpData::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_RegExpData::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_RegExpData::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_RegExpDataWrapper {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_RegExpDataWrapper::AllowFrom(value)
    }
}

impl CastTraitsImpl_ScopeInfo {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_ScopeInfo::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_ScopeInfo::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_b8ec(value: Tagged_487e) -> bool {
        CastTraits_ScopeInfo::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_String__ScopeInfo(value: Tagged_Union_Smi_String__ScopeInfo) -> bool {
        CastTraits_ScopeInfo::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_Script {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Script::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Script::AllowFrom(value) }
}

impl CastTraitsImpl_SeqOneByteString {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_SeqOneByteString::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_String_(value: Tagged_String_) -> bool {
        CastTraits_SeqOneByteString::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_SharedFunctionInfo {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_SharedFunctionInfo::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_SharedFunctionInfo(value: Tagged_SharedFunctionInfo) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_40b7(value: Tagged_0e25) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSAny(value: Tagged_JSAny) -> bool { CastTraits_SharedFunctionInfo::AllowFrom(value.base) }
}

impl CastTraitsImpl_SlicedString {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_SlicedString::AllowFrom(value) }
}

impl CastTraitsImpl_Smi {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Smi::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_MaybeObject(value: Tagged_MaybeObject) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.base.IsSmi()
    }
}

impl CastTraitsImpl_SourceTextModule {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_InState_Module_3(value: Tagged_InState_Module_3) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1_2(value: Tagged_InState_Module_1_2) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1(value: Tagged_InState_Module_1) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Module(value: Tagged_Module) -> bool { CastTraits_SourceTextModule::AllowFrom(value.base) }

    #[inline]
    pub unsafe fn AllowFrom_Union_SourceTextModule_TheHole(value: Tagged_Union_SourceTextModule_TheHole) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_String_ {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_String_::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_String_::AllowFrom(value) }
}

impl CastTraitsImpl_Symbol {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Name(value: Tagged_Name) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Symbol::AllowFrom(value) }
}

impl CastTraitsImpl_SyntheticModule {
    #[inline]
    pub unsafe fn AllowFrom_Module(value: Tagged_Module) -> bool { CastTraits_SyntheticModule::AllowFrom(value.base) }
}

impl CastTraitsImpl_TemplateInfo {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_TemplateInfo::AllowFrom(value) }
}

impl CastTraitsImpl_TheHole {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_TheHole::AllowFrom(value) }
}

impl CastTraitsImpl_ThinString {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_ThinString::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_String_(value: Tagged_String_) -> bool { CastTraits_ThinString::AllowFrom(value.base) }
}

impl CastTraitsImpl_True {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_True::AllowFrom(value) }
}

impl CastTraitsImpl_TrustedByteArray {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_TrustedByteArray::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_TrustedByteArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedByteArray(value: Tagged_Union_Smi_TrustedByteArray) -> bool {
        CastTraits_TrustedByteArray::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_TrustedFixedArray {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_TrustedFixedArray::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedFixedArray(value: Tagged_Union_Smi_TrustedFixedArray) -> bool {
        CastTraits_TrustedFixedArray::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_TrustedObject {
    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_TrustedObject::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_Tuple2 {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Tuple2::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Tuple2::AllowFrom(value) }
}

impl CastTraitsImpl_UncompiledData {
    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_UncompiledData::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_UncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn AllowFrom_UncompiledData(value: Tagged_UncompiledData) -> bool {
        CastTraits_UncompiledDataWithPreparseData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_UncompiledDataWithPreparseData::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_f8f3 {
    #[inline]
    pub unsafe fn AllowFrom_UncompiledData(value: Tagged_UncompiledData) -> bool {
        CastTraits_4a19::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_e5cb(value: Tagged_e5ba) -> bool { CastTraits_4a19::AllowFrom(value.base) }
}

impl CastTraitsImpl_464b {
    #[inline]
    pub unsafe fn AllowFrom_UncompiledData(value: Tagged_UncompiledData) -> bool {
        CastTraits_744c::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_855c {
    #[inline]
    pub unsafe fn AllowFrom_UncompiledData(value: Tagged_UncompiledData) -> bool {
        CastTraits_587c::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_37c1(value: Tagged_e5ba) -> bool { CastTraits_587c::AllowFrom(value.base) }
}

impl CastTraitsImpl_Undefined {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_Undefined::AllowFrom(value) }
}

impl CastTraitsImpl_WasmDispatchTable {
    #[inline]
    pub unsafe fn AllowFrom_WasmDispatchTable(value: Tagged_WasmDispatchTable) -> bool {
        CastTraits_WasmDispatchTable::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_WasmExportedFunctionData {
    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_WasmExportedFunctionData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_WasmExportedFunctionData::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_WasmFunctionData(value: Tagged_WasmFunctionData) -> bool {
        CastTraits_WasmExportedFunctionData::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_WasmFuncRef {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_WasmFuncRef::AllowFrom(value) }
}

impl CastTraitsImpl_WasmFunctionData {
    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_WasmFunctionData::AllowFrom(value.base)
    }
}

impl CastTraitsImpl_WasmImportData {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_WasmImportData::AllowFrom(value) }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_WasmImportData::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl CastTraitsImpl_WasmInstanceObject {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_WasmInstanceObject::AllowFrom(value) }
}

impl CastTraitsImpl_WasmModuleObject {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool { CastTraits_WasmModuleObject::AllowFrom(value) }
}

impl CastTraitsImpl_WasmNull {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_WasmNull::AllowFrom(value) }
}

impl CastTraitsImpl_WasmObject {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool { CastTraits_WasmObject::AllowFrom(value) }
}

impl CastTraitsImpl_WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn AllowFrom_HeapObject(value: Tagged_HeapObject) -> bool {
        CastTraits_WasmTrustedInstanceData::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_TrustedObject(value: Tagged_TrustedObject) -> bool {
        CastTraits_WasmTrustedInstanceData::AllowFrom(value.base)
    }
}

// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn Is_AccessorPair_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_AccessorPair::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_4178(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ArrayBoilerplateDescription::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_AtomRegExpData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_AtomRegExpData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_BigInt_Object(value: Tagged_Object) -> bool { CastTraitsImpl_BigInt::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_Boolean_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Boolean::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_BytecodeArray_6959(value: Tagged_ExposedTrustedObject) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_ExposedTrustedObject(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_6aa7(value: Tagged_5761) -> bool { CastTraitsImpl_BytecodeArray::AllowFrom_ee46(value) }

#[inline]
pub unsafe fn Is_BytecodeArray_f754(value: internal_Tagged_f805_8f805) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_9618(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_6580(value: Tagged_Union_Code_BytecodeArray) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_Union_Code_BytecodeArray(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_5092(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_BytecodeArray::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_Code_AbstractCode(value: Tagged_AbstractCode) -> bool {
    CastTraitsImpl_Code::AllowFrom_AbstractCode(value)
}

#[inline]
pub unsafe fn Is_Code_ExposedTrustedObject(value: Tagged_ExposedTrustedObject) -> bool {
    CastTraitsImpl_Code::AllowFrom_ExposedTrustedObject(value)
}

#[inline]
pub unsafe fn Is_Code_HeapObject(value: Tagged_HeapObject) -> bool { CastTraitsImpl_Code::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_Code_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Code::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_Code_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_Code::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_Code_01f5(value: Tagged_a326) -> bool { CastTraitsImpl_Code::AllowFrom_015b(value) }

#[inline]
pub unsafe fn Is_Code_d6d3(value: internal_Tagged_f805_8f805) -> bool { CastTraitsImpl_Code::AllowFrom_c878(value) }

#[inline]
pub unsafe fn Is_Code_Union_Smi_Code(value: Tagged_Union_Smi_Code) -> bool {
    CastTraitsImpl_Code::AllowFrom_Union_Smi_Code(value)
}

#[inline]
pub unsafe fn Is_Code_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_Code::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_ContextCell_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_ContextCell::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_b868(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_CppGCManaged_NativeModule::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_DataHandler_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_DataHandler::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ExtendedMap_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ExtendedMap::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ExternalOneByteString_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ExternalOneByteString::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ExternalString_String_(value: Tagged_String_) -> bool {
    CastTraitsImpl_ExternalString::AllowFrom_String_(value)
}

#[inline]
pub unsafe fn Is_False_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_False::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_FixedArray_Object(value: Tagged_Object) -> bool { CastTraitsImpl_FixedArray::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_FreeSpace_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_FreeSpace::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_HeapNumber::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_Object(value: Tagged_Object) -> bool { CastTraitsImpl_HeapNumber::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_HeapNumber_JSAny(value: Tagged_JSAny) -> bool { CastTraitsImpl_HeapNumber::AllowFrom_JSAny(value) }

#[inline]
pub unsafe fn Is_HeapObject_AllocationSite(value: Tagged_AllocationSite) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_AllocationSite(value)
}

#[inline]
pub unsafe fn Is_HeapObject_5708(value: Tagged_ArrayBoilerplateDescription) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_ArrayBoilerplateDescription(value)
}

#[inline]
pub unsafe fn Is_HeapObject_BytecodeArray(value: Tagged_BytecodeArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_BytecodeArray(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Cell(value: Tagged_Cell) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Cell(value) }

#[inline]
pub unsafe fn Is_HeapObject_0af2(value: Tagged_ClosureFeedbackCellArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_ClosureFeedbackCellArray(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Code(value: Tagged_Code) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Code(value) }

#[inline]
pub unsafe fn Is_HeapObject_Context(value: Tagged_Context) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_Context(value)
}

#[inline]
pub unsafe fn Is_HeapObject_DescriptorArray(value: Tagged_DescriptorArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_DescriptorArray(value)
}

#[inline]
pub unsafe fn Is_HeapObject_FeedbackCell(value: Tagged_FeedbackCell) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_FeedbackCell(value)
}

#[inline]
pub unsafe fn Is_HeapObject_FieldType(value: Tagged_FieldType) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_FieldType(value)
}

#[inline]
pub unsafe fn Is_HeapObject_FixedArray(value: Tagged_FixedArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_FixedArray(value)
}

#[inline]
pub unsafe fn Is_HeapObject_FixedArrayBase(value: Tagged_FixedArrayBase) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Is_HeapObject_FunctionTemplateInfo(value: Tagged_FunctionTemplateInfo) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_FunctionTemplateInfo(value)
}

#[inline]
pub unsafe fn Is_HeapObject_HeapNumber(value: Tagged_HeapNumber) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_HeapNumber(value)
}

#[inline]
pub unsafe fn Is_HeapObject_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_HeapObject_InternalizedString(value: Tagged_InternalizedString) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_InternalizedString(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSArray(value: Tagged_JSArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSArray(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSFunction(value: Tagged_JSFunction) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSFunction(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSGlobalObject(value: Tagged_JSGlobalObject) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSGlobalObject(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSGlobalProxy(value: Tagged_JSGlobalProxy) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSGlobalProxy(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSModuleNamespace(value: Tagged_JSModuleNamespace) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSModuleNamespace(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSObject(value: Tagged_JSObject) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSObject(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Map(value: Tagged_Map) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Map(value) }

#[inline]
pub unsafe fn Is_HeapObject_Name(value: Tagged_Name) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Name(value) }

#[inline]
pub unsafe fn Is_HeapObject_NativeContext(value: Tagged_NativeContext) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_NativeContext(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Object(value: Tagged_Object) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_HeapObject_41d2(value: Tagged_ObjectBoilerplateDescription) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_ObjectBoilerplateDescription(value)
}

#[inline]
pub unsafe fn Is_HeapObject_PropertyCell(value: Tagged_PropertyCell) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_PropertyCell(value)
}

#[inline]
pub unsafe fn Is_HeapObject_PrototypeInfo(value: Tagged_PrototypeInfo) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_PrototypeInfo(value)
}

#[inline]
pub unsafe fn Is_HeapObject_dc92(value: Tagged_RegExpBoilerplateDescription) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_RegExpBoilerplateDescription(value)
}

#[inline]
pub unsafe fn Is_HeapObject_ScopeInfo(value: Tagged_ScopeInfo) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_ScopeInfo(value)
}

#[inline]
pub unsafe fn Is_HeapObject_ScriptContextTable(value: Tagged_ScriptContextTable) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_ScriptContextTable(value)
}

#[inline]
pub unsafe fn Is_HeapObject_SeqOneByteString(value: Tagged_SeqOneByteString) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_SeqOneByteString(value)
}

#[inline]
pub unsafe fn Is_HeapObject_SeqTwoByteString(value: Tagged_SeqTwoByteString) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_SeqTwoByteString(value)
}

#[inline]
pub unsafe fn Is_HeapObject_SharedFunctionInfo(value: Tagged_SharedFunctionInfo) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_SharedFunctionInfo(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Smi(value: Tagged_Smi) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Smi(value) }

#[inline]
pub unsafe fn Is_HeapObject_String_(value: Tagged_String_) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_String_(value)
}

#[inline]
pub unsafe fn Is_HeapObject_7de9(value: Tagged_TemplateObjectDescription) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_TemplateObjectDescription(value)
}

#[inline]
pub unsafe fn Is_HeapObject_TrustedByteArray(value: Tagged_TrustedByteArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_TrustedByteArray(value)
}

#[inline]
pub unsafe fn Is_HeapObject_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_HeapObject_JSCallable(value: Tagged_JSCallable) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSCallable(value)
}

#[inline]
pub unsafe fn Is_HeapObject_bc42(value: Tagged_5e7b) -> bool { CastTraitsImpl_HeapObject::AllowFrom_da5b(value) }

#[inline]
pub unsafe fn Is_HeapObject_JSPrototype(value: Tagged_JSPrototype) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_JSPrototype(value)
}

#[inline]
pub unsafe fn Is_HeapObject_3bf5(value: Tagged_Union_Smi_AllocationSite) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_Union_Smi_AllocationSite(value)
}

#[inline]
pub unsafe fn Is_HeapObject_3d92(value: Tagged_accb) -> bool { CastTraitsImpl_HeapObject::AllowFrom_cebe(value) }

#[inline]
pub unsafe fn Is_HeapObject_JSAny(value: Tagged_JSAny) -> bool { CastTraitsImpl_HeapObject::AllowFrom_JSAny(value) }

#[inline]
pub unsafe fn Is_HeapObject_Number(value: Tagged_Number) -> bool { CastTraitsImpl_HeapObject::AllowFrom_Number(value) }

#[inline]
pub unsafe fn Is_HeapObject_25e4(value: Tagged_b0e7) -> bool { CastTraitsImpl_HeapObject::AllowFrom_c74f(value) }

#[inline]
pub unsafe fn Is_HeapObject_b3d8(value: Tagged_1f9b) -> bool { CastTraitsImpl_HeapObject::AllowFrom_79e4(value) }

#[inline]
pub unsafe fn Is_HeapObject_cfd7(value: Tagged_Union_TheHole_JSObject) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_Union_TheHole_JSObject(value)
}

#[inline]
pub unsafe fn Is_HeapObject_11d2(value: Tagged_69f1) -> bool { CastTraitsImpl_HeapObject::AllowFrom_eb2f(value) }

#[inline]
pub unsafe fn Is_HeapObject_edfa(value: Tagged_8a87) -> bool { CastTraitsImpl_HeapObject::AllowFrom_785d(value) }

#[inline]
pub unsafe fn Is_HeapObject_WasmInternalFunction(value: Tagged_WasmInternalFunction) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_WasmInternalFunction(value)
}

#[inline]
pub unsafe fn Is_HeapObject_fa92(value: Tagged_WasmTrustedInstanceData) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_WasmTrustedInstanceData(value)
}

#[inline]
pub unsafe fn Is_HeapObject_24e8(value: Tagged_WeakHomomorphicFixedArray) -> bool {
    CastTraitsImpl_HeapObject::AllowFrom_WeakHomomorphicFixedArray(value)
}

#[inline]
pub unsafe fn Is_Hole_HeapObject(value: Tagged_HeapObject) -> bool { CastTraitsImpl_Hole::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_InstructionStream_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_InstructionStream::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_InstructionStream_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_InstructionStream::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_InternalizedString_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_InternalizedString::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_InternalizedString_Name(value: Tagged_Name) -> bool {
    CastTraitsImpl_InternalizedString::AllowFrom_Name(value)
}

#[inline]
pub unsafe fn Is_InternalizedString_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_InternalizedString::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_InternalizedString_String_(value: Tagged_String_) -> bool {
    CastTraitsImpl_InternalizedString::AllowFrom_String_(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_InterpreterData::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_InterpreterData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_3e3c(value: Tagged_5761) -> bool {
    CastTraitsImpl_InterpreterData::AllowFrom_a37b(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_ad4c(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_InterpreterData::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_IrRegExpData_RegExpData(value: Tagged_RegExpData) -> bool {
    CastTraitsImpl_IrRegExpData::AllowFrom_RegExpData(value)
}

#[inline]
pub unsafe fn Is_IrRegExpData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_IrRegExpData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_JSArgumentsObject_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSArgumentsObject::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSArray_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSArray::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSArray_Object(value: Tagged_Object) -> bool { CastTraitsImpl_JSArray::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_JSArrayBuffer_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSArrayBuffer::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSArrayBuffer_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSArrayBuffer::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_JSArrayBuffer_064c(value: Tagged_Union_JSArrayBuffer_Undefined) -> bool {
    CastTraitsImpl_JSArrayBuffer::AllowFrom_Union_JSArrayBuffer_Undefined(value)
}

#[inline]
pub unsafe fn Is_JSArrayIterator_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSArrayIterator::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_3496(value: Tagged_0e25) -> bool { CastTraitsImpl_JSAsyncFunctionObject::AllowFrom_694c(value) }

#[inline]
pub unsafe fn Is_JSBoundFunction_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSBoundFunction::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_JSDate_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSDate::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSFunction_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSFunction::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSFunction_Object(value: Tagged_Object) -> bool { CastTraitsImpl_JSFunction::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_JSFunction_41ff(value: Tagged_0e25) -> bool { CastTraitsImpl_JSFunction::AllowFrom_fc72(value) }

#[inline]
pub unsafe fn Is_JSFunction_JSAny(value: Tagged_JSAny) -> bool { CastTraitsImpl_JSFunction::AllowFrom_JSAny(value) }

#[inline]
pub unsafe fn Is_9aa9(value: Tagged_HeapObject) -> bool { CastTraitsImpl_cd90::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_JSGeneratorObject_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSGeneratorObject::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSGeneratorObject_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSGeneratorObject::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_6849(value: Tagged_0e25) -> bool { CastTraitsImpl_JSGeneratorObject::AllowFrom_d0b0(value) }

#[inline]
pub unsafe fn Is_JSGlobalObject_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSGlobalObject::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSGlobalObject_JSObject(value: Tagged_JSObject) -> bool {
    CastTraitsImpl_JSGlobalObject::AllowFrom_JSObject(value)
}

#[inline]
pub unsafe fn Is_JSGlobalProxy_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSGlobalProxy::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSMap_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSMap::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSMapIterator_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSMapIterator::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSObject_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSObject::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSObject_Object(value: Tagged_Object) -> bool { CastTraitsImpl_JSObject::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_JSPrimitiveWrapper_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSPrimitiveWrapper::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSPromise_Object(value: Tagged_Object) -> bool { CastTraitsImpl_JSPromise::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_JSProxy_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSProxy::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_Object(value: Tagged_Object) -> bool { CastTraitsImpl_JSReceiver::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_JSReceiver_JSPrototype(value: Tagged_JSPrototype) -> bool {
    CastTraitsImpl_JSReceiver::AllowFrom_JSPrototype(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_JSAny(value: Tagged_JSAny) -> bool { CastTraitsImpl_JSReceiver::AllowFrom_JSAny(value) }

#[inline]
pub unsafe fn Is_JSRegExp_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSRegExp::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSSet_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSSet::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSSetIterator_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSSetIterator::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSTypedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSTypedArray::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSTypedArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSTypedArray::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_JSWeakMap_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSWeakMap::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSWeakSet_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_JSWeakSet::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_JSWrappedFunction_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSWrappedFunction::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_Map_HeapObject(value: Tagged_HeapObject) -> bool { CastTraitsImpl_Map::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_Map_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Map::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_Map_Union_DependentCode_Map(value: Tagged_Union_DependentCode_Map) -> bool {
    CastTraitsImpl_Map::AllowFrom_Union_DependentCode_Map(value)
}

#[inline]
pub unsafe fn Is_Module_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Module::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_4125(value: Tagged_InState_Module_3) -> bool {
    CastTraitsImpl_InState_SourceTextModule_3::AllowFrom_InState_Module_3(value)
}

#[inline]
pub unsafe fn Is_4e49(value: Tagged_SourceTextModule) -> bool { CastTraitsImpl_26e7::AllowFrom_SourceTextModule(value) }

#[inline]
pub unsafe fn Is_cfd8(value: Tagged_SourceTextModule) -> bool { CastTraitsImpl_5f0f::AllowFrom_SourceTextModule(value) }

#[inline]
pub unsafe fn Is_fbff(value: Tagged_InState_Module_1_2) -> bool {
    CastTraitsImpl_InState_SourceTextModule_1_2::AllowFrom_InState_Module_1_2(value)
}

#[inline]
pub unsafe fn Is_839f(value: Tagged_d7e1) -> bool { CastTraitsImpl_InState_SourceTextModule_1_2::AllowFrom_f5f2(value) }

#[inline]
pub unsafe fn Is_42da(value: Tagged_InState_Module_1) -> bool {
    CastTraitsImpl_InState_SourceTextModule_1::AllowFrom_InState_Module_1(value)
}

#[inline]
pub unsafe fn Is_5ed9(value: Tagged_Module) -> bool { CastTraitsImpl_7b8d::AllowFrom_Module(value) }

#[inline]
pub unsafe fn Is_Name_HeapObject(value: Tagged_HeapObject) -> bool { CastTraitsImpl_Name::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_NativeContext_Context(value: Tagged_Context) -> bool {
    CastTraitsImpl_NativeContext::AllowFrom_Context(value)
}

#[inline]
pub unsafe fn Is_NativeContext_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_NativeContext::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Null_HeapObject(value: Tagged_HeapObject) -> bool { CastTraitsImpl_Null::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_Null_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Null::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_674a(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ObjectBoilerplateDescription::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Oddball_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Oddball::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_OptimizedOut_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_OptimizedOut::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_PrototypeInfo_161b(value: Tagged_b0e7) -> bool { CastTraitsImpl_PrototypeInfo::AllowFrom_079e(value) }

#[inline]
pub unsafe fn Is_1e39(value: Tagged_Object) -> bool {
    CastTraitsImpl_PrototypeSharedClosureInfo::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_RegExpData_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_RegExpData::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_RegExpData_Object(value: Tagged_Object) -> bool { CastTraitsImpl_RegExpData::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_RegExpData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_RegExpData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_RegExpDataWrapper_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_RegExpDataWrapper::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ScopeInfo_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ScopeInfo::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ScopeInfo_Object(value: Tagged_Object) -> bool { CastTraitsImpl_ScopeInfo::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_ScopeInfo_f053(value: Tagged_487e) -> bool { CastTraitsImpl_ScopeInfo::AllowFrom_b8ec(value) }

#[inline]
pub unsafe fn Is_ScopeInfo_2602(value: Tagged_Union_Smi_String__ScopeInfo) -> bool {
    CastTraitsImpl_ScopeInfo::AllowFrom_Union_Smi_String__ScopeInfo(value)
}

#[inline]
pub unsafe fn Is_Script_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Script::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Script_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Script::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_SeqOneByteString_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_SeqOneByteString::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_SeqOneByteString_String_(value: Tagged_String_) -> bool {
    CastTraitsImpl_SeqOneByteString::AllowFrom_String_(value)
}

#[inline]
pub unsafe fn Is_SharedFunctionInfo_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_SharedFunctionInfo::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_SharedFunctionInfo_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_SharedFunctionInfo::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_1cb5(value: Tagged_SharedFunctionInfo) -> bool {
    CastTraitsImpl_SharedFunctionInfo::AllowFrom_SharedFunctionInfo(value)
}

#[inline]
pub unsafe fn Is_7cd4(value: Tagged_0e25) -> bool { CastTraitsImpl_SharedFunctionInfo::AllowFrom_40b7(value) }

#[inline]
pub unsafe fn Is_SharedFunctionInfo_JSAny(value: Tagged_JSAny) -> bool {
    CastTraitsImpl_SharedFunctionInfo::AllowFrom_JSAny(value)
}

#[inline]
pub unsafe fn Is_SlicedString_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_SlicedString::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_Smi_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Smi::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_Smi_MaybeObject(value: Tagged_MaybeObject) -> bool { CastTraitsImpl_Smi::AllowFrom_MaybeObject(value) }

#[inline]
pub unsafe fn Is_SourceTextModule_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_SourceTextModule::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_70d9(value: Tagged_InState_Module_3) -> bool {
    CastTraitsImpl_SourceTextModule::AllowFrom_InState_Module_3(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_d7d5(value: Tagged_InState_Module_1_2) -> bool {
    CastTraitsImpl_SourceTextModule::AllowFrom_InState_Module_1_2(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_ad1a(value: Tagged_InState_Module_1) -> bool {
    CastTraitsImpl_SourceTextModule::AllowFrom_InState_Module_1(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_Module(value: Tagged_Module) -> bool {
    CastTraitsImpl_SourceTextModule::AllowFrom_Module(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_a29c(value: Tagged_Union_SourceTextModule_TheHole) -> bool {
    CastTraitsImpl_SourceTextModule::AllowFrom_Union_SourceTextModule_TheHole(value)
}

#[inline]
pub unsafe fn Is_String__HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_String_::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_String__Object(value: Tagged_Object) -> bool { CastTraitsImpl_String_::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_Symbol_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Symbol::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Symbol_Name(value: Tagged_Name) -> bool { CastTraitsImpl_Symbol::AllowFrom_Name(value) }

#[inline]
pub unsafe fn Is_Symbol_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Symbol::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_SyntheticModule_Module(value: Tagged_Module) -> bool {
    CastTraitsImpl_SyntheticModule::AllowFrom_Module(value)
}

#[inline]
pub unsafe fn Is_TemplateInfo_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_TemplateInfo::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_TheHole_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_TheHole::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ThinString_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_ThinString::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_ThinString_String_(value: Tagged_String_) -> bool {
    CastTraitsImpl_ThinString::AllowFrom_String_(value)
}

#[inline]
pub unsafe fn Is_True_HeapObject(value: Tagged_HeapObject) -> bool { CastTraitsImpl_True::AllowFrom_HeapObject(value) }

#[inline]
pub unsafe fn Is_TrustedByteArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_TrustedByteArray::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_TrustedByteArray::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_5150(value: Tagged_Union_Smi_TrustedByteArray) -> bool {
    CastTraitsImpl_TrustedByteArray::AllowFrom_Union_Smi_TrustedByteArray(value)
}

#[inline]
pub unsafe fn Is_TrustedFixedArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_TrustedFixedArray::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_5d1e(value: Tagged_Union_Smi_TrustedFixedArray) -> bool {
    CastTraitsImpl_TrustedFixedArray::AllowFrom_Union_Smi_TrustedFixedArray(value)
}

#[inline]
pub unsafe fn Is_TrustedObject_8526(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_TrustedObject::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_Tuple2_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Tuple2::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Tuple2_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Tuple2::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_UncompiledData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_UncompiledData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_68da(value: Tagged_UncompiledData) -> bool {
    CastTraitsImpl_UncompiledDataWithPreparseData::AllowFrom_UncompiledData(value)
}

#[inline]
pub unsafe fn Is_5996(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_UncompiledDataWithPreparseData::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_c2a7(value: Tagged_UncompiledData) -> bool { CastTraitsImpl_f8f3::AllowFrom_UncompiledData(value) }

#[inline]
pub unsafe fn Is_c8c6(value: Tagged_e5ba) -> bool { CastTraitsImpl_f8f3::AllowFrom_e5cb(value) }

#[inline]
pub unsafe fn Is_1487(value: Tagged_UncompiledData) -> bool { CastTraitsImpl_464b::AllowFrom_UncompiledData(value) }

#[inline]
pub unsafe fn Is_b67b(value: Tagged_UncompiledData) -> bool { CastTraitsImpl_855c::AllowFrom_UncompiledData(value) }

#[inline]
pub unsafe fn Is_3051(value: Tagged_e5ba) -> bool { CastTraitsImpl_855c::AllowFrom_37c1(value) }

#[inline]
pub unsafe fn Is_Undefined_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_Undefined::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Undefined_Object(value: Tagged_Object) -> bool { CastTraitsImpl_Undefined::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_0503(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_b370::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_Union_Code_BytecodeArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_Union_Code_BytecodeArray::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_60ef(value: internal_Tagged_f805_8f805) -> bool {
    CastTraitsImpl_Union_Code_BytecodeArray::AllowFrom_83d3(value)
}

#[inline]
pub unsafe fn Is_JSPrototype_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSPrototype::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_JSAny_Object(value: Tagged_Object) -> bool { CastTraitsImpl_JSAny::AllowFrom_Object(value) }

#[inline]
pub unsafe fn Is_cb19(value: Tagged_WasmDispatchTable) -> bool {
    CastTraitsImpl_WasmDispatchTable::AllowFrom_WasmDispatchTable(value)
}

#[inline]
pub unsafe fn Is_ef64(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_WasmExportedFunctionData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_d866(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_WasmExportedFunctionData::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_3789(value: Tagged_WasmFunctionData) -> bool {
    CastTraitsImpl_WasmExportedFunctionData::AllowFrom_WasmFunctionData(value)
}

#[inline]
pub unsafe fn Is_WasmFuncRef_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_WasmFuncRef::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_WasmFunctionData_5f48(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_WasmFunctionData::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_WasmImportData_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_WasmImportData::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_WasmImportData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_WasmImportData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_WasmInstanceObject_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_WasmInstanceObject::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_WasmModuleObject_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_WasmModuleObject::AllowFrom_Object(value)
}

#[inline]
pub unsafe fn Is_WasmNull_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_WasmNull::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_WasmObject_HeapObject(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_WasmObject::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_2fe1(value: Tagged_HeapObject) -> bool {
    CastTraitsImpl_WasmTrustedInstanceData::AllowFrom_HeapObject(value)
}

#[inline]
pub unsafe fn Is_8e48(value: Tagged_TrustedObject) -> bool {
    CastTraitsImpl_WasmTrustedInstanceData::AllowFrom_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_ExtendedMap(obj: *const HeapObject) -> bool {
    Is_ExtendedMap_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_ExternalOneByteString(obj: *const HeapObject) -> bool {
    Is_ExternalOneByteString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_False(obj: *const HeapObject) -> bool {
    Is_False_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_InternalizedString(obj: *const HeapObject) -> bool {
    Is_InternalizedString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArgumentsObject(obj: *const HeapObject) -> bool {
    Is_JSArgumentsObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArray(obj: *const HeapObject) -> bool {
    Is_JSArray_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArrayBuffer(obj: *const HeapObject) -> bool {
    Is_JSArrayBuffer_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArrayIterator(obj: *const HeapObject) -> bool {
    Is_JSArrayIterator_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSDate(obj: *const HeapObject) -> bool {
    Is_JSDate_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_d493(obj: *const HeapObject) -> bool { Is_9aa9(Tagged_HeapObject::new_HeapObject_ptr(obj)) }

#[inline]
pub unsafe fn Is_JSGeneratorObject(obj: *const HeapObject) -> bool {
    Is_JSGeneratorObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSGlobalObject(obj: *const HeapObject) -> bool {
    Is_JSGlobalObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSGlobalProxy(obj: *const HeapObject) -> bool {
    Is_JSGlobalProxy_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSMap(obj: *const HeapObject) -> bool {
    Is_JSMap_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSMapIterator(obj: *const HeapObject) -> bool {
    Is_JSMapIterator_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSObject(obj: *const HeapObject) -> bool {
    Is_JSObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSPrimitiveWrapper(obj: *const HeapObject) -> bool {
    Is_JSPrimitiveWrapper_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSProxy(obj: *const HeapObject) -> bool {
    Is_JSProxy_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSRegExp(obj: *const HeapObject) -> bool {
    Is_JSRegExp_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSSet(obj: *const HeapObject) -> bool {
    Is_JSSet_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSSetIterator(obj: *const HeapObject) -> bool {
    Is_JSSetIterator_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSTypedArray(obj: *const HeapObject) -> bool {
    Is_JSTypedArray_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSWeakMap(obj: *const HeapObject) -> bool {
    Is_JSWeakMap_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSWeakSet(obj: *const HeapObject) -> bool {
    Is_JSWeakSet_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_NativeContext(obj: *const HeapObject) -> bool {
    Is_NativeContext_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_Null(obj: *const HeapObject) -> bool { Is_Null_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj)) }

#[inline]
pub unsafe fn Is_SeqOneByteString(obj: *const HeapObject) -> bool {
    Is_SeqOneByteString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_SourceTextModule(obj: *const HeapObject) -> bool {
    Is_SourceTextModule_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_String_(obj: *const HeapObject) -> bool {
    Is_String__HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_Symbol(obj: *const HeapObject) -> bool {
    Is_Symbol_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_ThinString(obj: *const HeapObject) -> bool {
    Is_ThinString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_True(obj: *const HeapObject) -> bool { Is_True_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj)) }

#[inline]
pub unsafe fn Is_Undefined(obj: *const HeapObject) -> bool {
    Is_Undefined_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_WasmObject(obj: *const HeapObject) -> bool {
    Is_WasmObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

// C++ versions for `Is<T>` that accept pointers and references.
pub unsafe fn Is_const_MutablePage_BasePage(value: *const BasePage) -> bool { CastTraits_MutablePage::AllowFrom(value) }

pub unsafe fn Is_LargePage_BasePage_BasePage_ref_222(value: *const BasePage) -> bool {
    CastTraits_LargePage::AllowFrom(value)
}

pub unsafe fn Is_LargePage_MutablePage(value: *const MutablePage) -> bool {
    CastTraits_LargePage::AllowFrom(value as *const BasePage)
}

pub unsafe fn Is_MutablePage_BasePage_BasePage_ref_222(value: *const BasePage) -> bool {
    CastTraits_MutablePage::AllowFrom(value)
}

pub unsafe fn Is_NormalPage_BasePage(value: *const BasePage) -> bool { CastTraits_NormalPage::AllowFrom(value) }

pub unsafe fn Is_NormalPage_MutablePage(value: *const MutablePage) -> bool {
    CastTraits_NormalPage::AllowFrom(value as *const BasePage)
}

pub unsafe fn Is_LargePage_BasePage_BasePage_ref_227(value: *mut BasePage) -> bool {
    Is_LargePage_BasePage_BasePage_ref_222(value)
}

pub unsafe fn Is_LargePage_MutablePage_227(value: *mut MutablePage) -> bool { Is_LargePage_MutablePage(value) }

pub unsafe fn Is_MutablePage_BasePage_BasePage_ref_227(value: *mut BasePage) -> bool {
    Is_MutablePage_BasePage_BasePage_ref_222(value)
}

pub unsafe fn Is_NormalPage_BasePage_227(value: *mut BasePage) -> bool { Is_NormalPage_BasePage(value) }

pub unsafe fn Is_NormalPage_MutablePage_227(value: *mut MutablePage) -> bool { Is_NormalPage_MutablePage(value) }

pub unsafe fn Is_LargePage_BasePage(value: *mut BasePage) -> bool {
    !value.is_null() && Is_LargePage_BasePage_BasePage_ref_222(value)
}

pub unsafe fn Is_MutablePage_BasePage(value: *mut BasePage) -> bool {
    !value.is_null() && Is_MutablePage_BasePage_BasePage_ref_222(value)
}

// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_AbstractCode_AbstractCode(value: Tagged_AbstractCode) -> Tagged_AbstractCode {
    Tagged_AbstractCode::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AbstractCode_BytecodeArray(value: Tagged_BytecodeArray) -> Tagged_AbstractCode {
    Tagged_AbstractCode::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AbstractCode_Code(value: Tagged_Code) -> Tagged_AbstractCode {
    Tagged_AbstractCode::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AbstractCode_HeapObject(value: Tagged_HeapObject) -> Tagged_AbstractCode {
    Tagged_AbstractCode::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AbstractCode_Object(value: Tagged_Object) -> Tagged_AbstractCode {
    Tagged_AbstractCode::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessCheckInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_AccessCheckInfo {
    Tagged_AccessCheckInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessCheckInfo_Object(value: Tagged_Object) -> Tagged_AccessCheckInfo {
    Tagged_AccessCheckInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessCheckInfo_a117(
    value: Tagged_Union_Undefined_AccessCheckInfo,
) -> Tagged_AccessCheckInfo {
    Tagged_AccessCheckInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessorInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_AccessorInfo {
    Tagged_AccessorInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessorInfo_Object(value: Tagged_Object) -> Tagged_AccessorInfo {
    Tagged_AccessorInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessorPair_HeapObject(value: Tagged_HeapObject) -> Tagged_AccessorPair {
    Tagged_AccessorPair::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AccessorPair_Object(value: Tagged_Object) -> Tagged_AccessorPair {
    Tagged_AccessorPair::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AliasedArgumentsEntry_HeapObject(value: Tagged_HeapObject) -> Tagged_AliasedArgumentsEntry {
    Tagged_AliasedArgumentsEntry::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AliasedArgumentsEntry_Object(value: Tagged_Object) -> Tagged_AliasedArgumentsEntry {
    Tagged_AliasedArgumentsEntry::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AllocationSite_HeapObject(value: Tagged_HeapObject) -> Tagged_AllocationSite {
    Tagged_AllocationSite::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AllocationSite_Object(value: Tagged_Object) -> Tagged_AllocationSite {
    Tagged_AllocationSite::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AllocationSite_a794(value: Tagged_211f) -> Tagged_AllocationSite {
    Tagged_AllocationSite::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9795(value: Tagged_HeapObject) -> Tagged_ArrayBoilerplateDescription {
    Tagged_ArrayBoilerplateDescription::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ArrayList_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_ArrayList {
    Tagged_ArrayList::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ArrayList_Object(value: Tagged_Object) -> Tagged_ArrayList {
    Tagged_ArrayList::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ArrayList_9353(value: Tagged_137b) -> Tagged_ArrayList {
    Tagged_ArrayList::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ArrayList_b246(value: Tagged_Union_ArrayList_Undefined) -> Tagged_ArrayList {
    Tagged_ArrayList::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AsyncGeneratorRequest_HeapObject(value: Tagged_HeapObject) -> Tagged_AsyncGeneratorRequest {
    Tagged_AsyncGeneratorRequest::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AsyncGeneratorRequest_Object(value: Tagged_Object) -> Tagged_AsyncGeneratorRequest {
    Tagged_AsyncGeneratorRequest::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_fd54(value: Tagged_531d) -> Tagged_AsyncGeneratorRequest {
    Tagged_AsyncGeneratorRequest::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AsyncResumeTask_HeapObject(value: Tagged_HeapObject) -> Tagged_AsyncResumeTask {
    Tagged_AsyncResumeTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AsyncResumeTask_Microtask(value: Tagged_Microtask) -> Tagged_AsyncResumeTask {
    Tagged_AsyncResumeTask::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AtomRegExpData_HeapObject(value: Tagged_HeapObject) -> Tagged_AtomRegExpData {
    Tagged_AtomRegExpData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AtomRegExpData_Object(value: Tagged_Object) -> Tagged_AtomRegExpData {
    Tagged_AtomRegExpData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_AtomRegExpData_TrustedObject(value: Tagged_TrustedObject) -> Tagged_AtomRegExpData {
    Tagged_AtomRegExpData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BigInt_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_BigInt {
    Tagged_BigInt::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BigInt_Object(value: Tagged_Object) -> Tagged_BigInt {
    Tagged_BigInt::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BigInt_JSAny(value: Tagged_JSAny) -> Tagged_BigInt {
    Tagged_BigInt::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BigInt_d3a6(value: Tagged_8d97) -> Tagged_BigInt {
    Tagged_BigInt::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BigIntBase_Object(value: Tagged_Object) -> Tagged_BigIntBase {
    Tagged_BigIntBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Boolean_Object(value: Tagged_Object) -> Tagged_Boolean {
    Tagged_Boolean::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BreakPoint_HeapObject(value: Tagged_HeapObject) -> Tagged_BreakPoint {
    Tagged_BreakPoint::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BreakPoint_Object(value: Tagged_Object) -> Tagged_BreakPoint {
    Tagged_BreakPoint::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BreakPoint_4dab(value: Tagged_bf90) -> Tagged_BreakPoint {
    Tagged_BreakPoint::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BreakPointInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_BreakPointInfo {
    Tagged_BreakPointInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BreakPointInfo_Object(value: Tagged_Object) -> Tagged_BreakPointInfo {
    Tagged_BreakPointInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ByteArray_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_ByteArray {
    Tagged_ByteArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ByteArray_Object(value: Tagged_Object) -> Tagged_ByteArray {
    Tagged_ByteArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_Object(value: Tagged_Object) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_TrustedObject(value: Tagged_TrustedObject) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_c7ef(value: Tagged_5761) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_1a45(value: Tagged_Union_Code_BytecodeArray) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_b5d2(value: Tagged_Union_Smi_BytecodeArray) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_f6b3(value: Tagged_Union_Smi_TrustedObject) -> Tagged_BytecodeArray {
    Tagged_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeWrapper_HeapObject(value: Tagged_HeapObject) -> Tagged_BytecodeWrapper {
    Tagged_BytecodeWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeWrapper_Object(value: Tagged_Object) -> Tagged_BytecodeWrapper {
    Tagged_BytecodeWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CallSiteInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_CallSiteInfo {
    Tagged_CallSiteInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CallSiteInfo_Object(value: Tagged_Object) -> Tagged_CallSiteInfo {
    Tagged_CallSiteInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CallableTask_HeapObject(value: Tagged_HeapObject) -> Tagged_CallableTask {
    Tagged_CallableTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CallableTask_Microtask(value: Tagged_Microtask) -> Tagged_CallableTask {
    Tagged_CallableTask::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CallbackTask_HeapObject(value: Tagged_HeapObject) -> Tagged_CallbackTask {
    Tagged_CallbackTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Cell_HeapObject(value: Tagged_HeapObject) -> Tagged_Cell {
    Tagged_Cell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Cell_Object(value: Tagged_Object) -> Tagged_Cell { Tagged_Cell::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Cell_Union_Cell_Undefined(value: Tagged_Union_Cell_Undefined) -> Tagged_Cell {
    Tagged_Cell::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClassBoilerplate_HeapObject(value: Tagged_HeapObject) -> Tagged_ClassBoilerplate {
    Tagged_ClassBoilerplate::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClassPositions_HeapObject(value: Tagged_HeapObject) -> Tagged_ClassPositions {
    Tagged_ClassPositions::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClassPositions_Object(value: Tagged_Object) -> Tagged_ClassPositions {
    Tagged_ClassPositions::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_67ec(value: Tagged_HeapObject) -> Tagged_ClosureFeedbackCellArray {
    Tagged_ClosureFeedbackCellArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ClosureFeedbackCellArray_Object(value: Tagged_Object) -> Tagged_ClosureFeedbackCellArray {
    Tagged_ClosureFeedbackCellArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3c8c(value: Tagged_69f1) -> Tagged_ClosureFeedbackCellArray {
    Tagged_ClosureFeedbackCellArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_AbstractCode(value: Tagged_AbstractCode) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_Code(value: Tagged_Code) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_ExposedTrustedObject(value: Tagged_ExposedTrustedObject) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_GcSafeCode(value: Tagged_GcSafeCode) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_HeapObject(value: Tagged_HeapObject) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_Object(value: Tagged_Object) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_TrustedObject(value: Tagged_TrustedObject) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_b767(value: Tagged_a326) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_Union_Smi_Code(value: Tagged_Union_Smi_Code) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Code_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> Tagged_Code {
    Tagged_Code::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CodeWrapper_HeapObject(value: Tagged_HeapObject) -> Tagged_CodeWrapper {
    Tagged_CodeWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CodeWrapper_Object(value: Tagged_Object) -> Tagged_CodeWrapper {
    Tagged_CodeWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CompilationCacheTable_Object(value: Tagged_Object) -> Tagged_CompilationCacheTable {
    Tagged_CompilationCacheTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_ConsString(value: Tagged_ConsString) -> Tagged_ConsString {
    Tagged_ConsString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_ExternalString(value: Tagged_ExternalString) -> Tagged_ConsString {
    Tagged_ConsString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_HeapObject(value: Tagged_HeapObject) -> Tagged_ConsString {
    Tagged_ConsString::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_Object(value: Tagged_Object) -> Tagged_ConsString {
    Tagged_ConsString::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_SlicedString(value: Tagged_SlicedString) -> Tagged_ConsString {
    Tagged_ConsString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_String_(value: Tagged_String_) -> Tagged_ConsString {
    Tagged_ConsString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Context_Context(value: Tagged_Context) -> Tagged_Context {
    Tagged_Context::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Context_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_Context {
    Tagged_Context::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Context_Object(value: Tagged_Object) -> Tagged_Context {
    Tagged_Context::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ContextCell_HeapObject(value: Tagged_HeapObject) -> Tagged_ContextCell {
    Tagged_ContextCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ContextCell_Object(value: Tagged_Object) -> Tagged_ContextCell {
    Tagged_ContextCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ContextCell_2f64(value: Tagged_211f) -> Tagged_ContextCell {
    Tagged_ContextCell::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CoverageInfo_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_CoverageInfo {
    Tagged_CoverageInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CoverageInfo_Object(value: Tagged_Object) -> Tagged_CoverageInfo {
    Tagged_CoverageInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CoverageInfo_6511(value: Tagged_Union_CoverageInfo_Undefined) -> Tagged_CoverageInfo {
    Tagged_CoverageInfo::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5250(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_Duration {
    Tagged_CppGCManaged_Duration::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_871a(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_Instant {
    Tagged_CppGCManaged_Instant::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_392e(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_PlainDate {
    Tagged_CppGCManaged_PlainDate::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5106(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_PlainDateTime {
    Tagged_CppGCManaged_PlainDateTime::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_826f(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_PlainMonthDay {
    Tagged_CppGCManaged_PlainMonthDay::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ec21(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_PlainTime {
    Tagged_CppGCManaged_PlainTime::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_2a13(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_PlainYearMonth {
    Tagged_CppGCManaged_PlainYearMonth::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a01d(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_ZonedDateTime {
    Tagged_CppGCManaged_ZonedDateTime::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4548(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_WasmStreaming {
    Tagged_CppGCManaged_WasmStreaming::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9557(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_CodeCacheForTesting {
    Tagged_CppGCManaged_CodeCacheForTesting::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0e2e(value: Tagged_Object) -> Tagged_CppGCManaged_CodeCacheForTesting {
    Tagged_CppGCManaged_CodeCacheForTesting::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9f5c(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_BackingStore {
    Tagged_CppGCManaged_BackingStore::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9c27(value: Tagged_d84f) -> Tagged_d84f { Tagged_d84f::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_760c(value: Tagged_CppGCManagedBase) -> Tagged_d84f {
    Tagged_d84f::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_c1aa(value: Tagged_99ae) -> Tagged_99ae { Tagged_99ae::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_5107(value: Tagged_CppGCManagedBase) -> Tagged_99ae {
    Tagged_99ae::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7fca(
    value: Tagged_CppGCManaged_PluralRulesInternal,
) -> Tagged_CppGCManaged_PluralRulesInternal {
    Tagged_CppGCManaged_PluralRulesInternal::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ed2f(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_PluralRulesInternal {
    Tagged_CppGCManaged_PluralRulesInternal::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_c616(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_NativeModule {
    Tagged_CppGCManaged_NativeModule::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f183(value: Tagged_HeapObject) -> Tagged_CppGCManaged_NativeModule {
    Tagged_CppGCManaged_NativeModule::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManaged_NativeModule_Object(value: Tagged_Object) -> Tagged_CppGCManaged_NativeModule {
    Tagged_CppGCManaged_NativeModule::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManagedBase_HeapObject(value: Tagged_HeapObject) -> Tagged_CppGCManagedBase {
    Tagged_CppGCManagedBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManagedBase_Object(value: Tagged_Object) -> Tagged_CppGCManagedBase {
    Tagged_CppGCManagedBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManagedBase_2768(value: Tagged_ea67) -> Tagged_CppGCManagedBase {
    Tagged_CppGCManagedBase::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppHeapExternalObject_HeapObject(value: Tagged_HeapObject) -> Tagged_CppHeapExternalObject {
    Tagged_CppHeapExternalObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppHeapExternalObject_Object(value: Tagged_Object) -> Tagged_CppHeapExternalObject {
    Tagged_CppHeapExternalObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3ed2(value: Tagged_ea67) -> Tagged_CppHeapExternalObject {
    Tagged_CppHeapExternalObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DataHandler_HeapObject(value: Tagged_HeapObject) -> Tagged_DataHandler {
    Tagged_DataHandler::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DataHandler_Object(value: Tagged_Object) -> Tagged_DataHandler {
    Tagged_DataHandler::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DebugInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_DebugInfo {
    Tagged_DebugInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DebugInfo_Object(value: Tagged_Object) -> Tagged_DebugInfo {
    Tagged_DebugInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DebugScriptScopeInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_DebugScriptScopeInfo {
    Tagged_DebugScriptScopeInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DebugScriptScopeInfo_Object(value: Tagged_Object) -> Tagged_DebugScriptScopeInfo {
    Tagged_DebugScriptScopeInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DeoptimizationData_Object(value: Tagged_Object) -> Tagged_DeoptimizationData {
    Tagged_DeoptimizationData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_92a8(value: Tagged_ProtectedFixedArray) -> Tagged_DeoptimizationData {
    Tagged_DeoptimizationData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DeoptimizationData_TrustedObject(value: Tagged_TrustedObject) -> Tagged_DeoptimizationData {
    Tagged_DeoptimizationData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9278(value: Tagged_Union_Smi_TrustedObject) -> Tagged_DeoptimizationFrameTranslation {
    Tagged_DeoptimizationFrameTranslation::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b7cb(value: Tagged_Union_Smi_TrustedObject) -> Tagged_DeoptimizationLiteralArray {
    Tagged_DeoptimizationLiteralArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DependentCode_Object(value: Tagged_Object) -> Tagged_DependentCode {
    Tagged_DependentCode::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DependentCode_1ff2(value: Tagged_ReadOnly_WeakArrayList) -> Tagged_DependentCode {
    Tagged_DependentCode::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DescriptorArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_DescriptorArray {
    Tagged_DescriptorArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DescriptorArray_Object(value: Tagged_Object) -> Tagged_DescriptorArray {
    Tagged_DescriptorArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DescriptorArray_56c0(
    value: Tagged_Union_DescriptorArray_WasmStruct,
) -> Tagged_DescriptorArray {
    Tagged_DescriptorArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3866(value: Tagged_HeapObject) -> Tagged_DictionaryTemplateInfo {
    Tagged_DictionaryTemplateInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DictionaryTemplateInfo_Object(value: Tagged_Object) -> Tagged_DictionaryTemplateInfo {
    Tagged_DictionaryTemplateInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DoubleStringCache_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_DoubleStringCache {
    Tagged_DoubleStringCache::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_DoubleStringCache_Object(value: Tagged_Object) -> Tagged_DoubleStringCache {
    Tagged_DoubleStringCache::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_EmbedderDataArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_EmbedderDataArray {
    Tagged_EmbedderDataArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_EmbedderDataArray_Object(value: Tagged_Object) -> Tagged_EmbedderDataArray {
    Tagged_EmbedderDataArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_EnumCache_HeapObject(value: Tagged_HeapObject) -> Tagged_EnumCache {
    Tagged_EnumCache::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_EphemeronHashTable_HeapObject(value: Tagged_HeapObject) -> Tagged_EphemeronHashTable {
    Tagged_EphemeronHashTable::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_EphemeronHashTable_Object(value: Tagged_Object) -> Tagged_EphemeronHashTable {
    Tagged_EphemeronHashTable::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ErrorStackData_HeapObject(value: Tagged_HeapObject) -> Tagged_ErrorStackData {
    Tagged_ErrorStackData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b237(value: Tagged_BytecodeArray) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExposedTrustedObject_Code(value: Tagged_Code) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7abd(value: Tagged_ExposedTrustedObject) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExposedTrustedObject_HeapObject(value: Tagged_HeapObject) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExposedTrustedObject_Object(value: Tagged_Object) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExposedTrustedObject_RegExpData(value: Tagged_RegExpData) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a699(value: Tagged_TrustedObject) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9236(value: Tagged_Union_Code_BytecodeArray) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4c34(value: Tagged_Union_Smi_TrustedObject) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4b4e(value: Tagged_WasmDispatchTable) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f4ca(value: Tagged_WasmInternalFunction) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_11b4(value: Tagged_WasmSuspenderObject) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0d0b(value: Tagged_WasmTrustedInstanceData) -> Tagged_ExposedTrustedObject {
    Tagged_ExposedTrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExtendedMap_HeapObject(value: Tagged_HeapObject) -> Tagged_ExtendedMap {
    Tagged_ExtendedMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExtendedMap_Map_Tagged_Map(value: Tagged_Map) -> Tagged_ExtendedMap {
    Tagged_ExtendedMap::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_48f3(value: Tagged_ExternalString) -> Tagged_ExternalOneByteString {
    Tagged_ExternalOneByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalOneByteString_HeapObject(value: Tagged_HeapObject) -> Tagged_ExternalOneByteString {
    Tagged_ExternalOneByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalOneByteString_Object(value: Tagged_Object) -> Tagged_ExternalOneByteString {
    Tagged_ExternalOneByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalOneByteString_String_(value: Tagged_String_) -> Tagged_ExternalOneByteString {
    Tagged_ExternalOneByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_ConsString(value: Tagged_ConsString) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_ExternalString(value: Tagged_ExternalString) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_HeapObject(value: Tagged_HeapObject) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_Object(value: Tagged_Object) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_SlicedString(value: Tagged_SlicedString) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_String_(value: Tagged_String_) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_1978(value: Tagged_ea67) -> Tagged_ExternalString {
    Tagged_ExternalString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_27d9(value: Tagged_ExternalString) -> Tagged_ExternalTwoByteString {
    Tagged_ExternalTwoByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalTwoByteString_HeapObject(value: Tagged_HeapObject) -> Tagged_ExternalTwoByteString {
    Tagged_ExternalTwoByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalTwoByteString_Object(value: Tagged_Object) -> Tagged_ExternalTwoByteString {
    Tagged_ExternalTwoByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalTwoByteString_String_(value: Tagged_String_) -> Tagged_ExternalTwoByteString {
    Tagged_ExternalTwoByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_False_Object(value: Tagged_Object) -> Tagged_False { Tagged_False::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_FeedbackCell_FeedbackCell(value: Tagged_FeedbackCell) -> Tagged_FeedbackCell {
    Tagged_FeedbackCell::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackCell_HeapObject(value: Tagged_HeapObject) -> Tagged_FeedbackCell {
    Tagged_FeedbackCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackCell_Object(value: Tagged_Object) -> Tagged_FeedbackCell {
    Tagged_FeedbackCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackMetadata_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_FeedbackMetadata {
    Tagged_FeedbackMetadata::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackMetadata_Object(value: Tagged_Object) -> Tagged_FeedbackMetadata {
    Tagged_FeedbackMetadata::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackMetadata_e393(value: Tagged_487e) -> Tagged_FeedbackMetadata {
    Tagged_FeedbackMetadata::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackVector_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_FeedbackVector {
    Tagged_FeedbackVector::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackVector_Object(value: Tagged_Object) -> Tagged_FeedbackVector {
    Tagged_FeedbackVector::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackVector_eaf3(value: Tagged_69f1) -> Tagged_FeedbackVector {
    Tagged_FeedbackVector::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FieldType_HeapObject(value: Tagged_HeapObject) -> Tagged_FieldType {
    Tagged_FieldType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FieldType_Object(value: Tagged_Object) -> Tagged_FieldType {
    Tagged_FieldType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FieldType_MaybeObject(value: Tagged_MaybeObject) -> Tagged_FieldType {
    Tagged_FieldType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_FixedArray(value: Tagged_FixedArray) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_FixedArrayBase(value: Tagged_FixedArrayBase) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_Object(value: Tagged_Object) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_baa1(value: Tagged_d38a) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_b945(value: Tagged_bf90) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_94fa(value: Tagged_803d) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_f6a3(value: Tagged_e64c) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_a675(value: Tagged_4e56) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_bf27(value: Tagged_Union_Smi_FixedArray_Undefined) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> Tagged_FixedArray {
    Tagged_FixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArrayBase_GlobalDictionary(value: Tagged_GlobalDictionary) -> Tagged_FixedArrayBase {
    Tagged_FixedArrayBase::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArrayBase_HeapObject(value: Tagged_HeapObject) -> Tagged_FixedArrayBase {
    Tagged_FixedArrayBase::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArrayBase_Object(value: Tagged_Object) -> Tagged_FixedArrayBase {
    Tagged_FixedArrayBase::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArrayBase_9eb3(value: Tagged_2a73) -> Tagged_FixedArrayBase {
    Tagged_FixedArrayBase::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArrayBase_5b53(value: Tagged_a5ac) -> Tagged_FixedArrayBase {
    Tagged_FixedArrayBase::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedArrayExact_Object(value: Tagged_Object) -> Tagged_FixedArrayExact {
    Tagged_FixedArrayExact::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedDoubleArray_FixedArrayBase(value: Tagged_FixedArrayBase) -> Tagged_FixedDoubleArray {
    Tagged_FixedDoubleArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedDoubleArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_FixedDoubleArray {
    Tagged_FixedDoubleArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedDoubleArray_Object(value: Tagged_Object) -> Tagged_FixedDoubleArray {
    Tagged_FixedDoubleArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedDoubleArray_31b6(
    value: Tagged_Union_Undefined_FixedDoubleArray,
) -> Tagged_FixedDoubleArray {
    Tagged_FixedDoubleArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedInt32Array_ByteArray(value: Tagged_ByteArray) -> Tagged_FixedInt32Array {
    Tagged_FixedInt32Array::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedUInt32Array_ByteArray(value: Tagged_ByteArray) -> Tagged_FixedUInt32Array {
    Tagged_FixedUInt32Array::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FixedUInt16Array_Object(value: Tagged_Object) -> Tagged_FixedUInt16Array {
    Tagged_FixedUInt16Array::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ForInEnumeratorHolder_HeapObject(value: Tagged_HeapObject) -> Tagged_ForInEnumeratorHolder {
    Tagged_ForInEnumeratorHolder::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Foreign_HeapObject(value: Tagged_HeapObject) -> Tagged_Foreign {
    Tagged_Foreign::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Foreign_Object(value: Tagged_Object) -> Tagged_Foreign {
    Tagged_Foreign::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FreeSpace_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_FreeSpace {
    Tagged_FreeSpace::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FreeSpace_Object(value: Tagged_Object) -> Tagged_FreeSpace {
    Tagged_FreeSpace::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a884(value: Tagged_HeapObject) -> Tagged_FreshlyAllocatedBigInt {
    Tagged_FreshlyAllocatedBigInt::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FunctionTemplateInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_FunctionTemplateInfo {
    Tagged_FunctionTemplateInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FunctionTemplateInfo_Object(value: Tagged_Object) -> Tagged_FunctionTemplateInfo {
    Tagged_FunctionTemplateInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_904d(value: Tagged_24bc) -> Tagged_FunctionTemplateInfo {
    Tagged_FunctionTemplateInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f7ad(value: Tagged_cc7d) -> Tagged_FunctionTemplateInfo {
    Tagged_FunctionTemplateInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3ada(value: Tagged_HeapObject) -> Tagged_FunctionTemplateRareData {
    Tagged_FunctionTemplateRareData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GcSafeCode_Code(value: Tagged_Code) -> Tagged_GcSafeCode {
    Tagged_GcSafeCode::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GcSafeCode_GcSafeCode(value: Tagged_GcSafeCode) -> Tagged_GcSafeCode {
    Tagged_GcSafeCode::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GcSafeCode_Object(value: Tagged_Object) -> Tagged_GcSafeCode {
    Tagged_GcSafeCode::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GcSafeCode_Union_Smi_Code(value: Tagged_Union_Smi_Code) -> Tagged_GcSafeCode {
    Tagged_GcSafeCode::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GlobalDictionary_6e46(value: Tagged_99a5) -> Tagged_GlobalDictionary {
    Tagged_GlobalDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GlobalDictionary_HeapObject(value: Tagged_HeapObject) -> Tagged_GlobalDictionary {
    Tagged_GlobalDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GlobalDictionary_Object(value: Tagged_Object) -> Tagged_GlobalDictionary {
    Tagged_GlobalDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GlobalDictionary_777a(value: Tagged_1f9b) -> Tagged_GlobalDictionary {
    Tagged_GlobalDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_GlobalDictionary_06cc(value: Tagged_3308) -> Tagged_GlobalDictionary {
    Tagged_GlobalDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HashSeedWrapper_HeapObject(value: Tagged_HeapObject) -> Tagged_HashSeedWrapper {
    Tagged_HashSeedWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HashSeedWrapper_Object(value: Tagged_Object) -> Tagged_HashSeedWrapper {
    Tagged_HashSeedWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapNumber_HeapObject(value: Tagged_HeapObject) -> Tagged_HeapNumber {
    Tagged_HeapNumber::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapNumber_Object(value: Tagged_Object) -> Tagged_HeapNumber {
    Tagged_HeapNumber::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapNumber_d0e8(value: Tagged_e6f4) -> Tagged_HeapNumber {
    Tagged_HeapNumber::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapNumber_2095(value: Tagged_d16a) -> Tagged_HeapNumber {
    Tagged_HeapNumber::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapNumber_JSAny(value: Tagged_JSAny) -> Tagged_HeapNumber {
    Tagged_HeapNumber::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapNumber_Number(value: Tagged_Number) -> Tagged_HeapNumber {
    Tagged_HeapNumber::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_AllocationSite(value: Tagged_AllocationSite) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_e005(value: Tagged_ArrayBoilerplateDescription) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_BytecodeArray(value: Tagged_BytecodeArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Cell(value: Tagged_Cell) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_66cf(value: Tagged_ClosureFeedbackCellArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Code(value: Tagged_Code) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Context(value: Tagged_Context) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_DescriptorArray(value: Tagged_DescriptorArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_EphemeronHashTable(value: Tagged_EphemeronHashTable) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_FeedbackCell(value: Tagged_FeedbackCell) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_FieldType(value: Tagged_FieldType) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_FixedArray(value: Tagged_FixedArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_FixedArrayBase(value: Tagged_FixedArrayBase) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_FunctionTemplateInfo(value: Tagged_FunctionTemplateInfo) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_HeapNumber(value: Tagged_HeapNumber) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_HeapObject(value: Tagged_HeapObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_InstructionStream(value: Tagged_InstructionStream) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_InternalizedString(value: Tagged_InternalizedString) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSArray(value: Tagged_JSArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_9847(value: Tagged_JSFinalizationRegistry) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSFunction(value: Tagged_JSFunction) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSGlobalObject(value: Tagged_JSGlobalObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSGlobalProxy(value: Tagged_JSGlobalProxy) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSModuleNamespace(value: Tagged_JSModuleNamespace) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSObject(value: Tagged_JSObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSReceiver(value: Tagged_JSReceiver) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Map(value: Tagged_Map) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Name(value: Tagged_Name) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_NativeContext(value: Tagged_NativeContext) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Object(value: Tagged_Object) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_f3a4(value: Tagged_ObjectBoilerplateDescription) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_PropertyCell(value: Tagged_PropertyCell) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_PrototypeInfo(value: Tagged_PrototypeInfo) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_bd3c(value: Tagged_RegExpBoilerplateDescription) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_RegExpData(value: Tagged_RegExpData) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_ScopeInfo(value: Tagged_ScopeInfo) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_ScriptContextTable(value: Tagged_ScriptContextTable) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_SeqOneByteString(value: Tagged_SeqOneByteString) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_SeqTwoByteString(value: Tagged_SeqTwoByteString) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_SharedFunctionInfo(value: Tagged_SharedFunctionInfo) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Smi(value: Tagged_Smi) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_String_(value: Tagged_String_) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_2e08(value: Tagged_TemplateObjectDescription) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_TrustedByteArray(value: Tagged_TrustedByteArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_TrustedObject(value: Tagged_TrustedObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSCallable(value: Tagged_JSCallable) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_4783(value: Tagged_5e7b) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSPrototype(value: Tagged_JSPrototype) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_c33b(value: Tagged_Union_Smi_AllocationSite) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_f6ff(value: Tagged_accb) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_JSAny(value: Tagged_JSAny) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Number(value: Tagged_Number) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_MaybeObject(value: Tagged_MaybeObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_d3a7(value: Tagged_b0e7) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_ea72(value: Tagged_1f9b) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_2c08(value: Tagged_af7b) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_da14(value: Tagged_Union_TheHole_JSObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_1159(value: Tagged_69f1) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_dba1(value: Tagged_8a87) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_WasmInternalFunction(value: Tagged_WasmInternalFunction) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_ee50(value: Tagged_WasmTrustedInstanceData) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_2969(value: Tagged_WeakHomomorphicFixedArray) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Hole_HeapObject(value: Tagged_HeapObject) -> Tagged_Hole {
    Tagged_Hole::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Hole_Object(value: Tagged_Object) -> Tagged_Hole {
    Tagged_Hole::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InstructionStream_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_InstructionStream {
    Tagged_InstructionStream::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InstructionStream_Object(value: Tagged_Object) -> Tagged_InstructionStream {
    Tagged_InstructionStream::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InstructionStream_TrustedObject(value: Tagged_TrustedObject) -> Tagged_InstructionStream {
    Tagged_InstructionStream::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterceptorInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_InterceptorInfo {
    Tagged_InterceptorInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterceptorInfo_Object(value: Tagged_Object) -> Tagged_InterceptorInfo {
    Tagged_InterceptorInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterceptorInfo_a5ca(value: Tagged_a613) -> Tagged_InterceptorInfo {
    Tagged_InterceptorInfo::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterceptorInfo_5553(
    value: Tagged_Union_Undefined_InterceptorInfo,
) -> Tagged_InterceptorInfo {
    Tagged_InterceptorInfo::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_8690(value: Tagged_ExternalOneByteString) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_626f(value: Tagged_ExternalTwoByteString) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InternalizedString_Name(value: Tagged_Name) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InternalizedString_Object(value: Tagged_Object) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InternalizedString_String_(value: Tagged_String_) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_760d(value: Tagged_a697) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterpreterData_HeapObject(value: Tagged_HeapObject) -> Tagged_InterpreterData {
    Tagged_InterpreterData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterpreterData_Object(value: Tagged_Object) -> Tagged_InterpreterData {
    Tagged_InterpreterData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterpreterData_TrustedObject(value: Tagged_TrustedObject) -> Tagged_InterpreterData {
    Tagged_InterpreterData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterpreterData_a81d(value: Tagged_5761) -> Tagged_InterpreterData {
    Tagged_InterpreterData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InterpreterData_15a6(value: Tagged_Union_Smi_TrustedObject) -> Tagged_InterpreterData {
    Tagged_InterpreterData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_IrRegExpData_HeapObject(value: Tagged_HeapObject) -> Tagged_IrRegExpData {
    Tagged_IrRegExpData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_IrRegExpData_Object(value: Tagged_Object) -> Tagged_IrRegExpData {
    Tagged_IrRegExpData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_IrRegExpData_RegExpData_Tagged_RegExpData(value: Tagged_RegExpData) -> Tagged_IrRegExpData {
    Tagged_IrRegExpData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_IrRegExpData_TrustedObject(value: Tagged_TrustedObject) -> Tagged_IrRegExpData {
    Tagged_IrRegExpData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_1b6a(value: Tagged_Object) -> Tagged_JSAPIObjectWithEmbedderSlots {
    Tagged_JSAPIObjectWithEmbedderSlots::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArgumentsObject_Object(value: Tagged_Object) -> Tagged_JSArgumentsObject {
    Tagged_JSArgumentsObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_HeapObject(value: Tagged_HeapObject) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_JSArray(value: Tagged_JSArray) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_JSObject(value: Tagged_JSObject) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_Object(value: Tagged_Object) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_e4e9(value: Tagged_a5ac) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArray_JSAny(value: Tagged_JSAny) -> Tagged_JSArray {
    Tagged_JSArray::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_HeapObject(value: Tagged_HeapObject) -> Tagged_JSArrayBuffer {
    Tagged_JSArrayBuffer::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_JSArrayBuffer(value: Tagged_JSArrayBuffer) -> Tagged_JSArrayBuffer {
    Tagged_JSArrayBuffer::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSArrayBuffer {
    Tagged_JSArrayBuffer::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_Object(value: Tagged_Object) -> Tagged_JSArrayBuffer {
    Tagged_JSArrayBuffer::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_37c2(value: Tagged_Union_JSArrayBuffer_Undefined) -> Tagged_JSArrayBuffer {
    Tagged_JSArrayBuffer::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBufferView_HeapObject(value: Tagged_HeapObject) -> Tagged_JSArrayBufferView {
    Tagged_JSArrayBufferView::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBufferView_JSObject(value: Tagged_JSObject) -> Tagged_JSArrayBufferView {
    Tagged_JSArrayBufferView::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBufferView_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSArrayBufferView {
    Tagged_JSArrayBufferView::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBufferView_Object(value: Tagged_Object) -> Tagged_JSArrayBufferView {
    Tagged_JSArrayBufferView::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayIterator_Object(value: Tagged_Object) -> Tagged_JSArrayIterator {
    Tagged_JSArrayIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSAsyncDisposableStack_Object(value: Tagged_Object) -> Tagged_JSAsyncDisposableStack {
    Tagged_JSAsyncDisposableStack::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSAsyncFromSyncIterator_Object(value: Tagged_Object) -> Tagged_JSAsyncFromSyncIterator {
    Tagged_JSAsyncFromSyncIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4ef3(value: Tagged_JSGeneratorObject) -> Tagged_JSAsyncFunctionObject {
    Tagged_JSAsyncFunctionObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSAsyncFunctionObject_Object(value: Tagged_Object) -> Tagged_JSAsyncFunctionObject {
    Tagged_JSAsyncFunctionObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f1fc(value: Tagged_0e25) -> Tagged_JSAsyncFunctionObject {
    Tagged_JSAsyncFunctionObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_940a(value: Tagged_JSGeneratorObject) -> Tagged_JSAsyncGeneratorObject {
    Tagged_JSAsyncGeneratorObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSAsyncGeneratorObject_Object(value: Tagged_Object) -> Tagged_JSAsyncGeneratorObject {
    Tagged_JSAsyncGeneratorObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSBoundFunction_HeapObject(value: Tagged_HeapObject) -> Tagged_JSBoundFunction {
    Tagged_JSBoundFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSBoundFunction_JSObject(value: Tagged_JSObject) -> Tagged_JSBoundFunction {
    Tagged_JSBoundFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSBoundFunction_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSBoundFunction {
    Tagged_JSBoundFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSBoundFunction_Object(value: Tagged_Object) -> Tagged_JSBoundFunction {
    Tagged_JSBoundFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSBoundFunction_JSCallable(value: Tagged_JSCallable) -> Tagged_JSBoundFunction {
    Tagged_JSBoundFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCollator_Object(value: Tagged_Object) -> Tagged_JSCollator {
    Tagged_JSCollator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCollection_JSObject(value: Tagged_JSObject) -> Tagged_JSCollection {
    Tagged_JSCollection::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCollection_Object(value: Tagged_Object) -> Tagged_JSCollection {
    Tagged_JSCollection::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCollectionIterator_Object(value: Tagged_Object) -> Tagged_JSCollectionIterator {
    Tagged_JSCollectionIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCustomElementsObject_Object(value: Tagged_Object) -> Tagged_JSCustomElementsObject {
    Tagged_JSCustomElementsObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDataView_JSArrayBufferView(value: Tagged_JSArrayBufferView) -> Tagged_JSDataView {
    Tagged_JSDataView::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDataView_Object(value: Tagged_Object) -> Tagged_JSDataView {
    Tagged_JSDataView::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_6d63(value: Tagged_HeapObject) -> Tagged_JSDataViewOrRabGsabDataView {
    Tagged_JSDataViewOrRabGsabDataView::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_162a(value: Tagged_JSArrayBufferView) -> Tagged_JSDataViewOrRabGsabDataView {
    Tagged_JSDataViewOrRabGsabDataView::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_8899(value: Tagged_JSReceiver) -> Tagged_JSDataViewOrRabGsabDataView {
    Tagged_JSDataViewOrRabGsabDataView::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_52b4(value: Tagged_Object) -> Tagged_JSDataViewOrRabGsabDataView {
    Tagged_JSDataViewOrRabGsabDataView::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDate_HeapObject(value: Tagged_HeapObject) -> Tagged_JSDate {
    Tagged_JSDate::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDate_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSDate {
    Tagged_JSDate::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDate_Object(value: Tagged_Object) -> Tagged_JSDate {
    Tagged_JSDate::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDateTimeFormat_Object(value: Tagged_Object) -> Tagged_JSDateTimeFormat {
    Tagged_JSDateTimeFormat::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDeferredModuleNamespace_Object(value: Tagged_Object) -> Tagged_JSDeferredModuleNamespace {
    Tagged_JSDeferredModuleNamespace::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDetachedTypedArray_Object(value: Tagged_Object) -> Tagged_JSDetachedTypedArray {
    Tagged_JSDetachedTypedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDisplayNames_Object(value: Tagged_Object) -> Tagged_JSDisplayNames {
    Tagged_JSDisplayNames::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDisposableStackBase_HeapObject(value: Tagged_HeapObject) -> Tagged_JSDisposableStackBase {
    Tagged_JSDisposableStackBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDisposableStackBase_Object(value: Tagged_Object) -> Tagged_JSDisposableStackBase {
    Tagged_JSDisposableStackBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSDurationFormat_Object(value: Tagged_Object) -> Tagged_JSDurationFormat {
    Tagged_JSDurationFormat::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSExternalObject_HeapObject(value: Tagged_HeapObject) -> Tagged_JSExternalObject {
    Tagged_JSExternalObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSExternalObject_Object(value: Tagged_Object) -> Tagged_JSExternalObject {
    Tagged_JSExternalObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_2981(value: Tagged_HeapObject) -> Tagged_JSFinalizationRegistry {
    Tagged_JSFinalizationRegistry::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0693(value: Tagged_JSFinalizationRegistry) -> Tagged_JSFinalizationRegistry {
    Tagged_JSFinalizationRegistry::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFinalizationRegistry_Object(value: Tagged_Object) -> Tagged_JSFinalizationRegistry {
    Tagged_JSFinalizationRegistry::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_HeapObject(value: Tagged_HeapObject) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_JSFunction(value: Tagged_JSFunction) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_JSObject(value: Tagged_JSObject) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_Object(value: Tagged_Object) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_899e(value: Tagged_2e84) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_JSCallable(value: Tagged_JSCallable) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_Union_JSFunction_Smi(value: Tagged_Union_JSFunction_Smi) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_0c1f(value: Tagged_Union_JSFunction_Undefined) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_2ef7(value: Tagged_0e25) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_da24(value: Tagged_a4a9) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_03e5(value: Tagged_Object) -> Tagged_9a5c { Tagged_9a5c::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_330b(value: Tagged_JSFunction) -> Tagged_JSFunctionWithPrototype {
    Tagged_JSFunctionWithPrototype::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunctionWithPrototype_Object(value: Tagged_Object) -> Tagged_JSFunctionWithPrototype {
    Tagged_JSFunctionWithPrototype::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7a39(value: Tagged_Object) -> Tagged_JSFunctionWithoutPrototype {
    Tagged_JSFunctionWithoutPrototype::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGeneratorObject_HeapObject(value: Tagged_HeapObject) -> Tagged_JSGeneratorObject {
    Tagged_JSGeneratorObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGeneratorObject_Object(value: Tagged_Object) -> Tagged_JSGeneratorObject {
    Tagged_JSGeneratorObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4e45(value: Tagged_0e25) -> Tagged_JSGeneratorObject {
    Tagged_JSGeneratorObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_8886(value: Tagged_a4a9) -> Tagged_JSGeneratorObject {
    Tagged_JSGeneratorObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_HeapObject(value: Tagged_HeapObject) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_JSGlobalObject(value: Tagged_JSGlobalObject) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_JSObject(value: Tagged_JSObject) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_Object(value: Tagged_Object) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_JSAny(value: Tagged_JSAny) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalProxy_HeapObject(value: Tagged_HeapObject) -> Tagged_JSGlobalProxy {
    Tagged_JSGlobalProxy::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalProxy_JSGlobalProxy(value: Tagged_JSGlobalProxy) -> Tagged_JSGlobalProxy {
    Tagged_JSGlobalProxy::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalProxy_JSObject(value: Tagged_JSObject) -> Tagged_JSGlobalProxy {
    Tagged_JSGlobalProxy::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalProxy_Object(value: Tagged_Object) -> Tagged_JSGlobalProxy {
    Tagged_JSGlobalProxy::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalProxy_JSAny(value: Tagged_JSAny) -> Tagged_JSGlobalProxy {
    Tagged_JSGlobalProxy::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSInterceptorMap_ExtendedMap(value: Tagged_ExtendedMap) -> Tagged_JSInterceptorMap {
    Tagged_JSInterceptorMap::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSInterceptorMap_Map(value: Tagged_Map) -> Tagged_JSInterceptorMap {
    Tagged_JSInterceptorMap::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorConcatHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorConcatHelper {
    Tagged_JSIteratorConcatHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorDropHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorDropHelper {
    Tagged_JSIteratorDropHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorFilterHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorFilterHelper {
    Tagged_JSIteratorFilterHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorFlatMapHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorFlatMapHelper {
    Tagged_JSIteratorFlatMapHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorHelper {
    Tagged_JSIteratorHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorHelperSimple_Object(value: Tagged_Object) -> Tagged_JSIteratorHelperSimple {
    Tagged_JSIteratorHelperSimple::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorMapHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorMapHelper {
    Tagged_JSIteratorMapHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorTakeHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorTakeHelper {
    Tagged_JSIteratorTakeHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorZipHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorZipHelper {
    Tagged_JSIteratorZipHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSIteratorZipKeyedHelper_Object(value: Tagged_Object) -> Tagged_JSIteratorZipKeyedHelper {
    Tagged_JSIteratorZipKeyedHelper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSListFormat_Object(value: Tagged_Object) -> Tagged_JSListFormat {
    Tagged_JSListFormat::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSLocale_Object(value: Tagged_Object) -> Tagged_JSLocale {
    Tagged_JSLocale::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSMap_HeapObject(value: Tagged_HeapObject) -> Tagged_JSMap {
    Tagged_JSMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSMap_Object(value: Tagged_Object) -> Tagged_JSMap { Tagged_JSMap::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_JSMapIterator_Object(value: Tagged_Object) -> Tagged_JSMapIterator {
    Tagged_JSMapIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSMessageObject_HeapObject(value: Tagged_HeapObject) -> Tagged_JSMessageObject {
    Tagged_JSMessageObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSMessageObject_Object(value: Tagged_Object) -> Tagged_JSMessageObject {
    Tagged_JSMessageObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSModuleNamespace_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSModuleNamespace {
    Tagged_JSModuleNamespace::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSModuleNamespace_Object(value: Tagged_Object) -> Tagged_JSModuleNamespace {
    Tagged_JSModuleNamespace::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_fd7c(value: Tagged_0862) -> Tagged_JSModuleNamespace {
    Tagged_JSModuleNamespace::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSNumberFormat_Object(value: Tagged_Object) -> Tagged_JSNumberFormat {
    Tagged_JSNumberFormat::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_HeapObject(value: Tagged_HeapObject) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_JSGlobalObject(value: Tagged_JSGlobalObject) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_JSObject(value: Tagged_JSObject) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_Object(value: Tagged_Object) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_a0f5(value: Tagged_ea67) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_JSPrototype(value: Tagged_JSPrototype) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_a92e(value: Tagged_a5ac) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_JSAny(value: Tagged_JSAny) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_Union_Smi_JSObject(value: Tagged_Union_Smi_JSObject) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObjectWithEmbedderSlots_Object(value: Tagged_Object) -> Tagged_JSObjectWithEmbedderSlots {
    Tagged_JSObjectWithEmbedderSlots::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPluralRules_Object(value: Tagged_Object) -> Tagged_JSPluralRules {
    Tagged_JSPluralRules::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPrimitiveWrapper_HeapObject(value: Tagged_HeapObject) -> Tagged_JSPrimitiveWrapper {
    Tagged_JSPrimitiveWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPrimitiveWrapper_JSObject(value: Tagged_JSObject) -> Tagged_JSPrimitiveWrapper {
    Tagged_JSPrimitiveWrapper::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPrimitiveWrapper_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSPrimitiveWrapper {
    Tagged_JSPrimitiveWrapper::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPrimitiveWrapper_Object(value: Tagged_Object) -> Tagged_JSPrimitiveWrapper {
    Tagged_JSPrimitiveWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPromise_HeapObject(value: Tagged_HeapObject) -> Tagged_JSPromise {
    Tagged_JSPromise::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPromise_JSPromise(value: Tagged_JSPromise) -> Tagged_JSPromise {
    Tagged_JSPromise::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPromise_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSPromise {
    Tagged_JSPromise::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPromise_Object(value: Tagged_Object) -> Tagged_JSPromise {
    Tagged_JSPromise::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPromise_8764(value: Tagged_Union_JSPromise_Undefined) -> Tagged_JSPromise {
    Tagged_JSPromise::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPromise_082f(value: Tagged_Union_JSReceiver_Undefined) -> Tagged_JSPromise {
    Tagged_JSPromise::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSProxy_HeapObject(value: Tagged_HeapObject) -> Tagged_JSProxy {
    Tagged_JSProxy::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSProxy_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSProxy {
    Tagged_JSProxy::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSProxy_Object(value: Tagged_Object) -> Tagged_JSProxy {
    Tagged_JSProxy::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0cfe(value: Tagged_JSArrayBufferView) -> Tagged_JSRabGsabDataView {
    Tagged_JSRabGsabDataView::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRabGsabDataView_Object(value: Tagged_Object) -> Tagged_JSRabGsabDataView {
    Tagged_JSRabGsabDataView::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRawJson_Object(value: Tagged_Object) -> Tagged_JSRawJson {
    Tagged_JSRawJson::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_HeapObject(value: Tagged_HeapObject) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_Object(value: Tagged_Object) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_cb26(value: Tagged_2e84) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSPrototype(value: Tagged_JSPrototype) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_0547(value: Tagged_Union_JSReceiver_Undefined) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSAny(value: Tagged_JSAny) -> Tagged_JSReceiver {
    Tagged_JSReceiver::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRegExp_HeapObject(value: Tagged_HeapObject) -> Tagged_JSRegExp {
    Tagged_JSRegExp::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRegExp_JSObject(value: Tagged_JSObject) -> Tagged_JSRegExp {
    Tagged_JSRegExp::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRegExp_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSRegExp {
    Tagged_JSRegExp::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRegExp_Object(value: Tagged_Object) -> Tagged_JSRegExp {
    Tagged_JSRegExp::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRegExpStringIterator_Object(value: Tagged_Object) -> Tagged_JSRegExpStringIterator {
    Tagged_JSRegExpStringIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSRelativeTimeFormat_Object(value: Tagged_Object) -> Tagged_JSRelativeTimeFormat {
    Tagged_JSRelativeTimeFormat::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_6cc3(value: Tagged_JSSegmentDataObject) -> Tagged_JSSegmentDataObject {
    Tagged_JSSegmentDataObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSegmentDataObject_Object(value: Tagged_Object) -> Tagged_JSSegmentDataObject {
    Tagged_JSSegmentDataObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7c56(value: Tagged_JSSegmentDataObject) -> Tagged_e0e9 {
    Tagged_e0e9::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_256a(value: Tagged_Object) -> Tagged_e0e9 { Tagged_e0e9::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_JSSegmentIterator_Object(value: Tagged_Object) -> Tagged_JSSegmentIterator {
    Tagged_JSSegmentIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSegmenter_Object(value: Tagged_Object) -> Tagged_JSSegmenter {
    Tagged_JSSegmenter::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSegments_Object(value: Tagged_Object) -> Tagged_JSSegments {
    Tagged_JSSegments::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSet_HeapObject(value: Tagged_HeapObject) -> Tagged_JSSet {
    Tagged_JSSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSet_Object(value: Tagged_Object) -> Tagged_JSSet { Tagged_JSSet::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_JSSetIterator_Object(value: Tagged_Object) -> Tagged_JSSetIterator {
    Tagged_JSSetIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSShadowRealm_Object(value: Tagged_Object) -> Tagged_JSShadowRealm {
    Tagged_JSShadowRealm::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSpecialObject_Object(value: Tagged_Object) -> Tagged_JSSpecialObject {
    Tagged_JSSpecialObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSpecialObject_JSPrototype(value: Tagged_JSPrototype) -> Tagged_JSSpecialObject {
    Tagged_JSSpecialObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSStringIterator_Object(value: Tagged_Object) -> Tagged_JSStringIterator {
    Tagged_JSStringIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSSyncDisposableStack_Object(value: Tagged_Object) -> Tagged_JSSyncDisposableStack {
    Tagged_JSSyncDisposableStack::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalDuration_Object(value: Tagged_Object) -> Tagged_JSTemporalDuration {
    Tagged_JSTemporalDuration::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalInstant_Object(value: Tagged_Object) -> Tagged_JSTemporalInstant {
    Tagged_JSTemporalInstant::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalPlainDate_HeapObject(value: Tagged_HeapObject) -> Tagged_JSTemporalPlainDate {
    Tagged_JSTemporalPlainDate::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalPlainDate_Object(value: Tagged_Object) -> Tagged_JSTemporalPlainDate {
    Tagged_JSTemporalPlainDate::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5be9(value: Tagged_HeapObject) -> Tagged_JSTemporalPlainDateTime {
    Tagged_JSTemporalPlainDateTime::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalPlainDateTime_Object(value: Tagged_Object) -> Tagged_JSTemporalPlainDateTime {
    Tagged_JSTemporalPlainDateTime::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_559d(value: Tagged_HeapObject) -> Tagged_JSTemporalPlainMonthDay {
    Tagged_JSTemporalPlainMonthDay::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalPlainMonthDay_Object(value: Tagged_Object) -> Tagged_JSTemporalPlainMonthDay {
    Tagged_JSTemporalPlainMonthDay::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalPlainTime_Object(value: Tagged_Object) -> Tagged_JSTemporalPlainTime {
    Tagged_JSTemporalPlainTime::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_98cb(value: Tagged_HeapObject) -> Tagged_JSTemporalPlainYearMonth {
    Tagged_JSTemporalPlainYearMonth::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalPlainYearMonth_Object(value: Tagged_Object) -> Tagged_JSTemporalPlainYearMonth {
    Tagged_JSTemporalPlainYearMonth::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_59cf(value: Tagged_HeapObject) -> Tagged_JSTemporalZonedDateTime {
    Tagged_JSTemporalZonedDateTime::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTemporalZonedDateTime_Object(value: Tagged_Object) -> Tagged_JSTemporalZonedDateTime {
    Tagged_JSTemporalZonedDateTime::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTypedArray_HeapObject(value: Tagged_HeapObject) -> Tagged_JSTypedArray {
    Tagged_JSTypedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTypedArray_JSArrayBufferView(value: Tagged_JSArrayBufferView) -> Tagged_JSTypedArray {
    Tagged_JSTypedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTypedArray_JSObject(value: Tagged_JSObject) -> Tagged_JSTypedArray {
    Tagged_JSTypedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTypedArray_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSTypedArray {
    Tagged_JSTypedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSTypedArray_Object(value: Tagged_Object) -> Tagged_JSTypedArray {
    Tagged_JSTypedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSV8BreakIterator_Object(value: Tagged_Object) -> Tagged_JSV8BreakIterator {
    Tagged_JSV8BreakIterator::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSValidIteratorWrapper_Object(value: Tagged_Object) -> Tagged_JSValidIteratorWrapper {
    Tagged_JSValidIteratorWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakCollection_HeapObject(value: Tagged_HeapObject) -> Tagged_JSWeakCollection {
    Tagged_JSWeakCollection::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakCollection_Object(value: Tagged_Object) -> Tagged_JSWeakCollection {
    Tagged_JSWeakCollection::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakMap_HeapObject(value: Tagged_HeapObject) -> Tagged_JSWeakMap {
    Tagged_JSWeakMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakMap_JSObject(value: Tagged_JSObject) -> Tagged_JSWeakMap {
    Tagged_JSWeakMap::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakMap_Object(value: Tagged_Object) -> Tagged_JSWeakMap {
    Tagged_JSWeakMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakRef_HeapObject(value: Tagged_HeapObject) -> Tagged_JSWeakRef {
    Tagged_JSWeakRef::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakRef_Object(value: Tagged_Object) -> Tagged_JSWeakRef {
    Tagged_JSWeakRef::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakSet_HeapObject(value: Tagged_HeapObject) -> Tagged_JSWeakSet {
    Tagged_JSWeakSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakSet_Object(value: Tagged_Object) -> Tagged_JSWeakSet {
    Tagged_JSWeakSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWrappedFunction_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSWrappedFunction {
    Tagged_JSWrappedFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWrappedFunction_Object(value: Tagged_Object) -> Tagged_JSWrappedFunction {
    Tagged_JSWrappedFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSWrappedFunction_JSCallable(value: Tagged_JSCallable) -> Tagged_JSWrappedFunction {
    Tagged_JSWrappedFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_LoadHandler_HeapObject(value: Tagged_HeapObject) -> Tagged_LoadHandler {
    Tagged_LoadHandler::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_LoadHandler_Object(value: Tagged_Object) -> Tagged_LoadHandler {
    Tagged_LoadHandler::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_LoadHandler_840c(value: Tagged_Union_Smi_LoadHandler) -> Tagged_LoadHandler {
    Tagged_LoadHandler::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Managed_BreakIterator_Foreign(value: Tagged_Foreign) -> Tagged_Managed_BreakIterator {
    Tagged_Managed_BreakIterator::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Managed_Collator_Foreign(value: Tagged_Foreign) -> Tagged_Managed_Collator {
    Tagged_Managed_Collator::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_c2ec(value: Tagged_Foreign) -> Tagged_Managed_DateIntervalFormat {
    Tagged_Managed_DateIntervalFormat::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Managed_ListFormatter_Foreign(value: Tagged_Foreign) -> Tagged_Managed_ListFormatter {
    Tagged_Managed_ListFormatter::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Managed_Locale_Foreign(value: Tagged_Foreign) -> Tagged_Managed_Locale {
    Tagged_Managed_Locale::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_462d(value: Tagged_Foreign) -> Tagged_2f4e { Tagged_2f4e::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Managed_SimpleDateFormat_Foreign(value: Tagged_Foreign) -> Tagged_Managed_SimpleDateFormat {
    Tagged_Managed_SimpleDateFormat::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a596(value: Tagged_Foreign) -> Tagged_Managed_LocalizedNumberFormatter {
    Tagged_Managed_LocalizedNumberFormatter::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3c5b(value: Tagged_HeapObject) -> Tagged_9b98 { Tagged_9b98::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_ae72(value: Tagged_Object) -> Tagged_9b98 { Tagged_9b98::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Map_FieldType(value: Tagged_FieldType) -> Tagged_Map {
    Tagged_Map::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Map_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_Map {
    Tagged_Map::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Map_Map(value: Tagged_Map) -> Tagged_Map { Tagged_Map::new_usize(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Map_Object(value: Tagged_Object) -> Tagged_Map { Tagged_Map::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Map_Union_DependentCode_Map(value: Tagged_Union_DependentCode_Map) -> Tagged_Map {
    Tagged_Map::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Map_44c3(value: Tagged_211f) -> Tagged_Map { Tagged_Map::new_usize(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Map_943d(value: Tagged_9f24) -> Tagged_Map { Tagged_Map::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_MegaDomHandler_HeapObject(value: Tagged_HeapObject) -> Tagged_MegaDomHandler {
    Tagged_MegaDomHandler::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MegaDomHandler_Object(value: Tagged_Object) -> Tagged_MegaDomHandler {
    Tagged_MegaDomHandler::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Microtask_HeapObject(value: Tagged_HeapObject) -> Tagged_Microtask {
    Tagged_Microtask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Microtask_Object(value: Tagged_Object) -> Tagged_Microtask {
    Tagged_Microtask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Module_Object(value: Tagged_Object) -> Tagged_Module {
    Tagged_Module::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ModuleRequest_HeapObject(value: Tagged_HeapObject) -> Tagged_ModuleRequest {
    Tagged_ModuleRequest::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ModuleRequest_Object(value: Tagged_Object) -> Tagged_ModuleRequest {
    Tagged_ModuleRequest::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_MutableBigInt_Object(value: Tagged_Object) -> Tagged_MutableBigInt {
    Tagged_MutableBigInt::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Name_HeapObject(value: Tagged_HeapObject) -> Tagged_Name {
    Tagged_Name::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Name_Name(value: Tagged_Name) -> Tagged_Name {
    Tagged_Name::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Name_Object(value: Tagged_Object) -> Tagged_Name {
    Tagged_Name::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Name_Union_Name_Smi(value: Tagged_Union_Name_Smi) -> Tagged_Name {
    Tagged_Name::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Name_Union_Name_Undefined(value: Tagged_Union_Name_Undefined) -> Tagged_Name {
    Tagged_Name::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameDictionary_1cac(value: Tagged_ca7e) -> Tagged_NameDictionary {
    Tagged_NameDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameDictionary_HeapObject(value: Tagged_HeapObject) -> Tagged_NameDictionary {
    Tagged_NameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameDictionary_Object(value: Tagged_Object) -> Tagged_NameDictionary {
    Tagged_NameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameDictionary_98c5(value: Tagged_1f9b) -> Tagged_NameDictionary {
    Tagged_NameDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameDictionary_fd52(value: Tagged_3308) -> Tagged_NameDictionary {
    Tagged_NameDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameToIndexHashTable_HeapObject(value: Tagged_HeapObject) -> Tagged_NameToIndexHashTable {
    Tagged_NameToIndexHashTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NameToIndexHashTable_Object(value: Tagged_Object) -> Tagged_NameToIndexHashTable {
    Tagged_NameToIndexHashTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NativeContext_Context(value: Tagged_Context) -> Tagged_NativeContext {
    Tagged_NativeContext::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NativeContext_HeapObject(value: Tagged_HeapObject) -> Tagged_NativeContext {
    Tagged_NativeContext::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NativeContext_NativeContext(value: Tagged_NativeContext) -> Tagged_NativeContext {
    Tagged_NativeContext::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NativeContext_Object(value: Tagged_Object) -> Tagged_NativeContext {
    Tagged_NativeContext::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NormalizedMapCache_Object(value: Tagged_Object) -> Tagged_NormalizedMapCache {
    Tagged_NormalizedMapCache::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Null_Object(value: Tagged_Object) -> Tagged_Null { Tagged_Null::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_NumberDictionary_8d8f(value: Tagged_0ec5) -> Tagged_NumberDictionary {
    Tagged_NumberDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NumberDictionary_FixedArrayBase(value: Tagged_FixedArrayBase) -> Tagged_NumberDictionary {
    Tagged_NumberDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NumberDictionary_HeapObject(value: Tagged_HeapObject) -> Tagged_NumberDictionary {
    Tagged_NumberDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NumberDictionary_Object(value: Tagged_Object) -> Tagged_NumberDictionary {
    Tagged_NumberDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NumberDictionary_9849(value: Tagged_803d) -> Tagged_NumberDictionary {
    Tagged_NumberDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_NumberDictionary_5601(value: Tagged_2a73) -> Tagged_NumberDictionary {
    Tagged_NumberDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_FixedArray(value: Tagged_FixedArray) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_Object(value: Tagged_Object) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_501d(value: Tagged_TrustedManaged_BackingStore) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_7859(value: Tagged_7ba8) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_3259(value: Tagged_TrustedManaged_NativeModule) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_MaybeObject(value: Tagged_MaybeObject) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3716(value: Tagged_HeapObject) -> Tagged_ObjectBoilerplateDescription {
    Tagged_ObjectBoilerplateDescription::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5c62(value: Tagged_Object) -> Tagged_ObjectBoilerplateDescription {
    Tagged_ObjectBoilerplateDescription::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ObjectHashSet_Object(value: Tagged_Object) -> Tagged_ObjectHashSet {
    Tagged_ObjectHashSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ObjectHashTable_HeapObject(value: Tagged_HeapObject) -> Tagged_ObjectHashTable {
    Tagged_ObjectHashTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ObjectHashTable_Object(value: Tagged_Object) -> Tagged_ObjectHashTable {
    Tagged_ObjectHashTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ObjectTemplateInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_ObjectTemplateInfo {
    Tagged_ObjectTemplateInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ObjectTemplateInfo_Object(value: Tagged_Object) -> Tagged_ObjectTemplateInfo {
    Tagged_ObjectTemplateInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5f1c(value: Tagged_afe1) -> Tagged_ObjectTemplateInfo {
    Tagged_ObjectTemplateInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ObjectTwoHashTable_Object(value: Tagged_Object) -> Tagged_ObjectTwoHashTable {
    Tagged_ObjectTwoHashTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Oddball_HeapObject(value: Tagged_HeapObject) -> Tagged_Oddball {
    Tagged_Oddball::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Oddball_Object(value: Tagged_Object) -> Tagged_Oddball {
    Tagged_Oddball::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Oddball_JSAny(value: Tagged_JSAny) -> Tagged_Oddball {
    Tagged_Oddball::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3dad(value: Tagged_HeapObject) -> Tagged_OnHeapBasicBlockProfilerData {
    Tagged_OnHeapBasicBlockProfilerData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_066a(value: Tagged_Object) -> Tagged_OnHeapBasicBlockProfilerData {
    Tagged_OnHeapBasicBlockProfilerData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OptimizedOut_HeapObject(value: Tagged_HeapObject) -> Tagged_OptimizedOut {
    Tagged_OptimizedOut::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OrderedHashMap_HeapObject(value: Tagged_HeapObject) -> Tagged_OrderedHashMap {
    Tagged_OrderedHashMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OrderedHashMap_Object(value: Tagged_Object) -> Tagged_OrderedHashMap {
    Tagged_OrderedHashMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OrderedHashSet_HeapObject(value: Tagged_HeapObject) -> Tagged_OrderedHashSet {
    Tagged_OrderedHashSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OrderedHashSet_Object(value: Tagged_Object) -> Tagged_OrderedHashSet {
    Tagged_OrderedHashSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OrderedNameDictionary_HeapObject(value: Tagged_HeapObject) -> Tagged_OrderedNameDictionary {
    Tagged_OrderedNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OrderedNameDictionary_Object(value: Tagged_Object) -> Tagged_OrderedNameDictionary {
    Tagged_OrderedNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PodArray_pair_i32_i32_ByteArray(value: Tagged_ByteArray) -> Tagged_PodArray_pair_i32_i32 {
    Tagged_PodArray_pair_i32_i32::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PodArray_State_ByteArray(value: Tagged_ByteArray) -> Tagged_PodArray_State {
    Tagged_PodArray_State::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PreparseData_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_PreparseData {
    Tagged_PreparseData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PreparseData_Object(value: Tagged_Object) -> Tagged_PreparseData {
    Tagged_PreparseData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PrimitiveHeapObject_Object(value: Tagged_Object) -> Tagged_PrimitiveHeapObject {
    Tagged_PrimitiveHeapObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseCapability_HeapObject(value: Tagged_HeapObject) -> Tagged_PromiseCapability {
    Tagged_PromiseCapability::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseCapability_Object(value: Tagged_Object) -> Tagged_PromiseCapability {
    Tagged_PromiseCapability::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_76c3(value: Tagged_HeapObject) -> Tagged_PromiseFulfillReactionJobTask {
    Tagged_PromiseFulfillReactionJobTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseReaction_HeapObject(value: Tagged_HeapObject) -> Tagged_PromiseReaction {
    Tagged_PromiseReaction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseReaction_Object(value: Tagged_Object) -> Tagged_PromiseReaction {
    Tagged_PromiseReaction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseReaction_5c03(value: Tagged_Union_Smi_PromiseReaction) -> Tagged_PromiseReaction {
    Tagged_PromiseReaction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseReactionJobTask_Microtask(value: Tagged_Microtask) -> Tagged_PromiseReactionJobTask {
    Tagged_PromiseReactionJobTask::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseReactionJobTask_Object(value: Tagged_Object) -> Tagged_PromiseReactionJobTask {
    Tagged_PromiseReactionJobTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_e3cc(value: Tagged_HeapObject) -> Tagged_PromiseRejectReactionJobTask {
    Tagged_PromiseRejectReactionJobTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_10b9(value: Tagged_HeapObject) -> Tagged_PromiseResolveThenableJobTask {
    Tagged_PromiseResolveThenableJobTask::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_PropertyArray {
    Tagged_PropertyArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyArray_Object(value: Tagged_Object) -> Tagged_PropertyArray {
    Tagged_PropertyArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyArray_bbbf(value: Tagged_1f9b) -> Tagged_PropertyArray {
    Tagged_PropertyArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyArray_45b5(value: Tagged_3308) -> Tagged_PropertyArray {
    Tagged_PropertyArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyCell_HeapObject(value: Tagged_HeapObject) -> Tagged_PropertyCell {
    Tagged_PropertyCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyCell_Object(value: Tagged_Object) -> Tagged_PropertyCell {
    Tagged_PropertyCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyCell_71bb(value: Tagged_211f) -> Tagged_PropertyCell {
    Tagged_PropertyCell::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7448(value: Tagged_HeapObject) -> Tagged_PropertyDescriptorObject {
    Tagged_PropertyDescriptorObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ProtectedFixedArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_ProtectedFixedArray {
    Tagged_ProtectedFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ProtectedFixedArray_Object(value: Tagged_Object) -> Tagged_ProtectedFixedArray {
    Tagged_ProtectedFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4e7d(value: Tagged_TrustedObject) -> Tagged_ProtectedFixedArray {
    Tagged_ProtectedFixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_d64d(value: Tagged_Union_Smi_TrustedObject) -> Tagged_ProtectedFixedArray {
    Tagged_ProtectedFixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_1d40(value: Tagged_HeapObject) -> Tagged_ProtectedWeakFixedArray {
    Tagged_ProtectedWeakFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ProtectedWeakFixedArray_Object(value: Tagged_Object) -> Tagged_ProtectedWeakFixedArray {
    Tagged_ProtectedWeakFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PrototypeInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_PrototypeInfo {
    Tagged_PrototypeInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PrototypeInfo_Object(value: Tagged_Object) -> Tagged_PrototypeInfo {
    Tagged_PrototypeInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PrototypeInfo_b255(value: Tagged_b0e7) -> Tagged_PrototypeInfo {
    Tagged_PrototypeInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_fd0f(value: Tagged_HeapObject) -> Tagged_PrototypeSharedClosureInfo {
    Tagged_PrototypeSharedClosureInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7027(value: Tagged_Object) -> Tagged_PrototypeSharedClosureInfo {
    Tagged_PrototypeSharedClosureInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ArgumentsMarker_Object(value: Tagged_Object) -> Tagged_ReadOnly_ArgumentsMarker {
    Tagged_ReadOnly_ArgumentsMarker::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7de3(value: Tagged_Object) -> Tagged_eaed { Tagged_eaed::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ArrayList_Object(value: Tagged_Object) -> Tagged_ReadOnly_ArrayList {
    Tagged_ReadOnly_ArrayList::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3e6b(value: Tagged_Object) -> Tagged_1340 { Tagged_1340::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ByteArray_Object(value: Tagged_Object) -> Tagged_ReadOnly_ByteArray {
    Tagged_ReadOnly_ByteArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_Cell_Object(value: Tagged_Object) -> Tagged_ReadOnly_Cell {
    Tagged_ReadOnly_Cell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_90ad(value: Tagged_Object) -> Tagged_ad52 { Tagged_ad52::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ContextCell_Object(value: Tagged_Object) -> Tagged_ReadOnly_ContextCell {
    Tagged_ReadOnly_ContextCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_DescriptorArray_Object(value: Tagged_Object) -> Tagged_ReadOnly_DescriptorArray {
    Tagged_ReadOnly_DescriptorArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_EnumCache_Object(value: Tagged_Object) -> Tagged_ReadOnly_EnumCache {
    Tagged_ReadOnly_EnumCache::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ExceptionHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_ExceptionHole {
    Tagged_ReadOnly_ExceptionHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_False_Object(value: Tagged_Object) -> Tagged_ReadOnly_False {
    Tagged_ReadOnly_False::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_FeedbackCell_Object(value: Tagged_Object) -> Tagged_ReadOnly_FeedbackCell {
    Tagged_ReadOnly_FeedbackCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_FeedbackMetadata_Object(value: Tagged_Object) -> Tagged_ReadOnly_FeedbackMetadata {
    Tagged_ReadOnly_FeedbackMetadata::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_FixedArray_Object(value: Tagged_Object) -> Tagged_ReadOnly_FixedArray {
    Tagged_ReadOnly_FixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_HashSeedWrapper_Object(value: Tagged_Object) -> Tagged_ReadOnly_HashSeedWrapper {
    Tagged_ReadOnly_HashSeedWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_HashTableHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_HashTableHole {
    Tagged_ReadOnly_HashTableHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_HeapNumber_Object(value: Tagged_Object) -> Tagged_ReadOnly_HeapNumber {
    Tagged_ReadOnly_HeapNumber::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_InterceptorInfo_Object(value: Tagged_Object) -> Tagged_ReadOnly_InterceptorInfo {
    Tagged_ReadOnly_InterceptorInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_2041(value: Tagged_Object) -> Tagged_ReadOnly_InternalizedString {
    Tagged_ReadOnly_InternalizedString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_Map_Object(value: Tagged_Object) -> Tagged_ReadOnly_Map {
    Tagged_ReadOnly_Map::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_NameDictionary_Object(value: Tagged_Object) -> Tagged_ReadOnly_NameDictionary {
    Tagged_ReadOnly_NameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_Null_Object(value: Tagged_Object) -> Tagged_ReadOnly_Null {
    Tagged_ReadOnly_Null::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_NumberDictionary_Object(value: Tagged_Object) -> Tagged_ReadOnly_NumberDictionary {
    Tagged_ReadOnly_NumberDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_2e1a(value: Tagged_Object) -> Tagged_ba1b { Tagged_ba1b::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_OptimizedOut_Object(value: Tagged_Object) -> Tagged_ReadOnly_OptimizedOut {
    Tagged_ReadOnly_OptimizedOut::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_OrderedHashMap_Object(value: Tagged_Object) -> Tagged_ReadOnly_OrderedHashMap {
    Tagged_ReadOnly_OrderedHashMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_OrderedHashSet_Object(value: Tagged_Object) -> Tagged_ReadOnly_OrderedHashSet {
    Tagged_ReadOnly_OrderedHashSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0a86(value: Tagged_Object) -> Tagged_ReadOnly_OrderedNameDictionary {
    Tagged_ReadOnly_OrderedNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_PromiseHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_PromiseHole {
    Tagged_ReadOnly_PromiseHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_PropertyArray_Object(value: Tagged_Object) -> Tagged_ReadOnly_PropertyArray {
    Tagged_ReadOnly_PropertyArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_PropertyCellHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_PropertyCellHole {
    Tagged_ReadOnly_PropertyCellHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_139a(value: Tagged_Object) -> Tagged_ReadOnly_RegisteredSymbolTable {
    Tagged_ReadOnly_RegisteredSymbolTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ScopeInfo_Object(value: Tagged_Object) -> Tagged_ReadOnly_ScopeInfo {
    Tagged_ReadOnly_ScopeInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3f00(value: Tagged_Object) -> Tagged_ReadOnly_SelfReferenceMarker {
    Tagged_ReadOnly_SelfReferenceMarker::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_StaleRegister_Object(value: Tagged_Object) -> Tagged_ReadOnly_StaleRegister {
    Tagged_ReadOnly_StaleRegister::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_String__Object(value: Tagged_Object) -> Tagged_ReadOnly_String_ {
    Tagged_ReadOnly_String_::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_90ac(value: Tagged_Object) -> Tagged_ReadOnly_SwissNameDictionary {
    Tagged_ReadOnly_SwissNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_Symbol_Object(value: Tagged_Object) -> Tagged_ReadOnly_Symbol {
    Tagged_ReadOnly_Symbol::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_TdzHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_TdzHole {
    Tagged_ReadOnly_TdzHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5556(value: Tagged_Object) -> Tagged_ReadOnly_TerminationException {
    Tagged_ReadOnly_TerminationException::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_TheHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_TheHole {
    Tagged_ReadOnly_TheHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_True_Object(value: Tagged_Object) -> Tagged_ReadOnly_True {
    Tagged_ReadOnly_True::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_Undefined_Object(value: Tagged_Object) -> Tagged_ReadOnly_Undefined {
    Tagged_ReadOnly_Undefined::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_90d0(value: Tagged_Object) -> Tagged_ReadOnly_UninitializedHole {
    Tagged_ReadOnly_UninitializedHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_WasmNull_Object(value: Tagged_Object) -> Tagged_ReadOnly_WasmNull {
    Tagged_ReadOnly_WasmNull::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_WeakArrayList_Object(value: Tagged_Object) -> Tagged_ReadOnly_WeakArrayList {
    Tagged_ReadOnly_WeakArrayList::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_WeakFixedArray_Object(value: Tagged_Object) -> Tagged_ReadOnly_WeakFixedArray {
    Tagged_ReadOnly_WeakFixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0809(value: Tagged_HeapObject) -> Tagged_RegExpBoilerplateDescription {
    Tagged_RegExpBoilerplateDescription::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_afac(value: Tagged_Object) -> Tagged_RegExpBoilerplateDescription {
    Tagged_RegExpBoilerplateDescription::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegExpData_HeapObject(value: Tagged_HeapObject) -> Tagged_RegExpData {
    Tagged_RegExpData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegExpData_Object(value: Tagged_Object) -> Tagged_RegExpData {
    Tagged_RegExpData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegExpDataWrapper_HeapObject(value: Tagged_HeapObject) -> Tagged_RegExpDataWrapper {
    Tagged_RegExpDataWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegExpDataWrapper_Object(value: Tagged_Object) -> Tagged_RegExpDataWrapper {
    Tagged_RegExpDataWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegExpMatchInfo_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_RegExpMatchInfo {
    Tagged_RegExpMatchInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegExpMatchInfo_Object(value: Tagged_Object) -> Tagged_RegExpMatchInfo {
    Tagged_RegExpMatchInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegisteredSymbolTable_HeapObject(value: Tagged_HeapObject) -> Tagged_RegisteredSymbolTable {
    Tagged_RegisteredSymbolTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_RegisteredSymbolTable_Object(value: Tagged_Object) -> Tagged_RegisteredSymbolTable {
    Tagged_RegisteredSymbolTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_Object(value: Tagged_Object) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_ScopeInfo(value: Tagged_ScopeInfo) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_b134(value: Tagged_211f) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_23d1(value: Tagged_487e) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_2902(value: Tagged_Union_ScopeInfo_TheHole) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_4d5f(value: Tagged_Union_Smi_String__ScopeInfo) -> Tagged_ScopeInfo {
    Tagged_ScopeInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Script_HeapObject(value: Tagged_HeapObject) -> Tagged_Script {
    Tagged_Script::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Script_Object(value: Tagged_Object) -> Tagged_Script {
    Tagged_Script::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Script_Script(value: Tagged_Script) -> Tagged_Script {
    Tagged_Script::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScriptContextTable_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_ScriptContextTable {
    Tagged_ScriptContextTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScriptContextTable_Object(value: Tagged_Object) -> Tagged_ScriptContextTable {
    Tagged_ScriptContextTable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b4e9(value: Tagged_ScriptContextTable) -> Tagged_ScriptContextTable {
    Tagged_ScriptContextTable::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ScriptOrModule_HeapObject(value: Tagged_HeapObject) -> Tagged_ScriptOrModule {
    Tagged_ScriptOrModule::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_Object(value: Tagged_Object) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_37d0(
    value: Tagged_ReadOnly_InternalizedString,
) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_645d(value: Tagged_SeqOneByteString) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_SeqString(value: Tagged_SeqString) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_String_(value: Tagged_String_) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqString_HeapObject(value: Tagged_HeapObject) -> Tagged_SeqString {
    Tagged_SeqString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqString_Object(value: Tagged_Object) -> Tagged_SeqString {
    Tagged_SeqString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqTwoByteString_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_SeqTwoByteString {
    Tagged_SeqTwoByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqTwoByteString_Object(value: Tagged_Object) -> Tagged_SeqTwoByteString {
    Tagged_SeqTwoByteString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqTwoByteString_SeqString(value: Tagged_SeqString) -> Tagged_SeqTwoByteString {
    Tagged_SeqTwoByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqTwoByteString_String_(value: Tagged_String_) -> Tagged_SeqTwoByteString {
    Tagged_SeqTwoByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SharedFunctionInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_SharedFunctionInfo {
    Tagged_SharedFunctionInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SharedFunctionInfo_Object(value: Tagged_Object) -> Tagged_SharedFunctionInfo {
    Tagged_SharedFunctionInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0539(value: Tagged_SharedFunctionInfo) -> Tagged_SharedFunctionInfo {
    Tagged_SharedFunctionInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_45eb(value: Tagged_e64c) -> Tagged_SharedFunctionInfo {
    Tagged_SharedFunctionInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7a88(value: Tagged_0e25) -> Tagged_SharedFunctionInfo {
    Tagged_SharedFunctionInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_312a(value: Tagged_Union_SharedFunctionInfo_Script) -> Tagged_SharedFunctionInfo {
    Tagged_SharedFunctionInfo::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a1df(value: Tagged_HeapObject) -> Tagged_SharedFunctionInfoWrapper {
    Tagged_SharedFunctionInfoWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SharedFunctionInfoWrapper_Object(value: Tagged_Object) -> Tagged_SharedFunctionInfoWrapper {
    Tagged_SharedFunctionInfoWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_82af(value: Tagged_d2ec) -> Tagged_SharedFunctionInfoWrapper {
    Tagged_SharedFunctionInfoWrapper::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b702(value: Tagged_19df) -> Tagged_SimpleNameDictionary {
    Tagged_SimpleNameDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SimpleNameDictionary_HeapObject(value: Tagged_HeapObject) -> Tagged_SimpleNameDictionary {
    Tagged_SimpleNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SimpleNameDictionary_Object(value: Tagged_Object) -> Tagged_SimpleNameDictionary {
    Tagged_SimpleNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_263c(value: Tagged_318a) -> Tagged_SimpleNumberDictionary {
    Tagged_SimpleNumberDictionary::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a2eb(value: Tagged_HeapObject) -> Tagged_SimpleNumberDictionary {
    Tagged_SimpleNumberDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SimpleNumberDictionary_Object(value: Tagged_Object) -> Tagged_SimpleNumberDictionary {
    Tagged_SimpleNumberDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SlicedString_ConsString(value: Tagged_ConsString) -> Tagged_SlicedString {
    Tagged_SlicedString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SlicedString_ExternalString(value: Tagged_ExternalString) -> Tagged_SlicedString {
    Tagged_SlicedString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SlicedString_HeapObject(value: Tagged_HeapObject) -> Tagged_SlicedString {
    Tagged_SlicedString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SlicedString_Object(value: Tagged_Object) -> Tagged_SlicedString {
    Tagged_SlicedString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SlicedString_SlicedString(value: Tagged_SlicedString) -> Tagged_SlicedString {
    Tagged_SlicedString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SlicedString_String_(value: Tagged_String_) -> Tagged_SlicedString {
    Tagged_SlicedString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f9c9(value: Tagged_FixedArrayBase) -> Tagged_SloppyArgumentsElements {
    Tagged_SloppyArgumentsElements::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_1f1d(value: Tagged_HeapObject) -> Tagged_SloppyArgumentsElements {
    Tagged_SloppyArgumentsElements::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SloppyArgumentsElements_Object(value: Tagged_Object) -> Tagged_SloppyArgumentsElements {
    Tagged_SloppyArgumentsElements::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SmallOrderedHashMap_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_SmallOrderedHashMap {
    Tagged_SmallOrderedHashMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SmallOrderedHashMap_Object(value: Tagged_Object) -> Tagged_SmallOrderedHashMap {
    Tagged_SmallOrderedHashMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SmallOrderedHashSet_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_SmallOrderedHashSet {
    Tagged_SmallOrderedHashSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SmallOrderedHashSet_Object(value: Tagged_Object) -> Tagged_SmallOrderedHashSet {
    Tagged_SmallOrderedHashSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f532(value: Tagged_HeapObject) -> Tagged_SmallOrderedNameDictionary {
    Tagged_SmallOrderedNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3bad(value: Tagged_Object) -> Tagged_SmallOrderedNameDictionary {
    Tagged_SmallOrderedNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Object(value: Tagged_Object) -> Tagged_Smi { Tagged_Smi::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Smi_Smi(value: Tagged_Smi) -> Tagged_Smi { Tagged_Smi::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Smi_Union_JSFunction_Smi(value: Tagged_Union_JSFunction_Smi) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Union_Smi_Code(value: Tagged_Union_Smi_Code) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Union_Smi_CppGCManagedBase(value: Tagged_Union_Smi_CppGCManagedBase) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_becb(value: Tagged_d16a) -> Tagged_Smi { Tagged_Smi::new_usize(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Smi_JSAny(value: Tagged_JSAny) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Number(value: Tagged_Number) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_MaybeObject(value: Tagged_MaybeObject) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Union_Smi_JSObject(value: Tagged_Union_Smi_JSObject) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_3893(value: Tagged_8d14) -> Tagged_Smi { Tagged_Smi::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Smi_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Union_Smi_Undefined(value: Tagged_Union_Smi_Undefined) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SmiStringCache_Object(value: Tagged_Object) -> Tagged_SmiStringCache {
    Tagged_SmiStringCache::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SortState_HeapObject(value: Tagged_HeapObject) -> Tagged_SortState {
    Tagged_SortState::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SortState_Object(value: Tagged_Object) -> Tagged_SortState {
    Tagged_SortState::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModule_HeapObject(value: Tagged_HeapObject) -> Tagged_SourceTextModule {
    Tagged_SourceTextModule::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModule_Module(value: Tagged_Module) -> Tagged_SourceTextModule {
    Tagged_SourceTextModule::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModule_Object(value: Tagged_Object) -> Tagged_SourceTextModule {
    Tagged_SourceTextModule::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModule_cda7(
    value: Tagged_Union_SourceTextModule_TheHole,
) -> Tagged_SourceTextModule {
    Tagged_SourceTextModule::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModuleInfo_FixedArray(value: Tagged_FixedArray) -> Tagged_SourceTextModuleInfo {
    Tagged_SourceTextModuleInfo::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModuleInfo_Object(value: Tagged_Object) -> Tagged_SourceTextModuleInfo {
    Tagged_SourceTextModuleInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9e3b(value: Tagged_HeapObject) -> Tagged_SourceTextModuleInfoEntry {
    Tagged_SourceTextModuleInfoEntry::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SourceTextModuleInfoEntry_Object(value: Tagged_Object) -> Tagged_SourceTextModuleInfoEntry {
    Tagged_SourceTextModuleInfoEntry::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StackFrameInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_StackFrameInfo {
    Tagged_StackFrameInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StackFrameInfo_Object(value: Tagged_Object) -> Tagged_StackFrameInfo {
    Tagged_StackFrameInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StackTraceInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_StackTraceInfo {
    Tagged_StackTraceInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StoreHandler_HeapObject(value: Tagged_HeapObject) -> Tagged_StoreHandler {
    Tagged_StoreHandler::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StoreHandler_Object(value: Tagged_Object) -> Tagged_StoreHandler {
    Tagged_StoreHandler::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__ConsString(value: Tagged_ConsString) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__HeapObject(value: Tagged_HeapObject) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__Name(value: Tagged_Name) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__Object(value: Tagged_Object) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__String_(value: Tagged_String_) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__8459(value: Tagged_Union_ExceptionHole_String_) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__7d6c(value: Tagged_a5ac) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__JSAny(value: Tagged_JSAny) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__Union_Smi_String_(value: Tagged_Union_Smi_String_) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_String__Union_String__Undefined(value: Tagged_Union_String__Undefined) -> Tagged_String_ {
    Tagged_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StringSet_Object(value: Tagged_Object) -> Tagged_StringSet {
    Tagged_StringSet::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StringSet_264a(value: Tagged_Union_TheHole_StringSet) -> Tagged_StringSet {
    Tagged_StringSet::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Struct_Object(value: Tagged_Object) -> Tagged_Struct {
    Tagged_Struct::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SwissNameDictionary_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_SwissNameDictionary {
    Tagged_SwissNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SwissNameDictionary_Object(value: Tagged_Object) -> Tagged_SwissNameDictionary {
    Tagged_SwissNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Symbol_HeapObject(value: Tagged_HeapObject) -> Tagged_Symbol {
    Tagged_Symbol::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Symbol_Name(value: Tagged_Name) -> Tagged_Symbol {
    Tagged_Symbol::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Symbol_Object(value: Tagged_Object) -> Tagged_Symbol {
    Tagged_Symbol::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Symbol_Symbol(value: Tagged_Symbol) -> Tagged_Symbol {
    Tagged_Symbol::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Symbol_JSAny(value: Tagged_JSAny) -> Tagged_Symbol {
    Tagged_Symbol::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SyntheticModule_HeapObject(value: Tagged_HeapObject) -> Tagged_SyntheticModule {
    Tagged_SyntheticModule::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SyntheticModule_f493(value: Tagged_InState_Module_1_2) -> Tagged_SyntheticModule {
    Tagged_SyntheticModule::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SyntheticModule_Object(value: Tagged_Object) -> Tagged_SyntheticModule {
    Tagged_SyntheticModule::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TaggedIndex_Object(value: Tagged_Object) -> Tagged_TaggedIndex {
    Tagged_TaggedIndex::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TemplateInfo_HeapObject(value: Tagged_HeapObject) -> Tagged_TemplateInfo {
    Tagged_TemplateInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TemplateInfo_Object(value: Tagged_Object) -> Tagged_TemplateInfo {
    Tagged_TemplateInfo::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_84a0(value: Tagged_Object) -> Tagged_TemplateInfoWithProperties {
    Tagged_TemplateInfoWithProperties::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TemplateLiteralObject_JSArray(value: Tagged_JSArray) -> Tagged_TemplateLiteralObject {
    Tagged_TemplateLiteralObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TemplateLiteralObject_Object(value: Tagged_Object) -> Tagged_TemplateLiteralObject {
    Tagged_TemplateLiteralObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4f26(value: Tagged_HeapObject) -> Tagged_TemplateObjectDescription {
    Tagged_TemplateObjectDescription::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TheHole_HeapObject(value: Tagged_HeapObject) -> Tagged_TheHole {
    Tagged_TheHole::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TheHole_Object(value: Tagged_Object) -> Tagged_TheHole {
    Tagged_TheHole::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ThinString_ConsString(value: Tagged_ConsString) -> Tagged_ThinString {
    Tagged_ThinString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ThinString_ExternalString(value: Tagged_ExternalString) -> Tagged_ThinString {
    Tagged_ThinString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ThinString_HeapObject(value: Tagged_HeapObject) -> Tagged_ThinString {
    Tagged_ThinString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ThinString_Object(value: Tagged_Object) -> Tagged_ThinString {
    Tagged_ThinString::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ThinString_SlicedString(value: Tagged_SlicedString) -> Tagged_ThinString {
    Tagged_ThinString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ThinString_String_(value: Tagged_String_) -> Tagged_ThinString {
    Tagged_ThinString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TransitionArray_HeapObject(value: Tagged_HeapObject) -> Tagged_TransitionArray {
    Tagged_TransitionArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TransitionArray_Object(value: Tagged_Object) -> Tagged_TransitionArray {
    Tagged_TransitionArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_True_Object(value: Tagged_Object) -> Tagged_True { Tagged_True::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_TrustedByteArray {
    Tagged_TrustedByteArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_Object(value: Tagged_Object) -> Tagged_TrustedByteArray {
    Tagged_TrustedByteArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_TrustedObject(value: Tagged_TrustedObject) -> Tagged_TrustedByteArray {
    Tagged_TrustedByteArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_0c39(value: Tagged_Union_Smi_TrustedByteArray) -> Tagged_TrustedByteArray {
    Tagged_TrustedByteArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedFixedArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_TrustedFixedArray {
    Tagged_TrustedFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedFixedArray_Object(value: Tagged_Object) -> Tagged_TrustedFixedArray {
    Tagged_TrustedFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_2a05(value: Tagged_Union_Smi_TrustedFixedArray) -> Tagged_TrustedFixedArray {
    Tagged_TrustedFixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedFixedArrayBase_Object(value: Tagged_Object) -> Tagged_TrustedFixedArrayBase {
    Tagged_TrustedFixedArrayBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedForeign_HeapObject(value: Tagged_HeapObject) -> Tagged_TrustedForeign {
    Tagged_TrustedForeign::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedForeign_Object(value: Tagged_Object) -> Tagged_TrustedForeign {
    Tagged_TrustedForeign::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_fe64(value: Tagged_Object) -> Tagged_TrustedManaged_BackingStore {
    Tagged_TrustedManaged_BackingStore::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedObject_AbstractCode(value: Tagged_AbstractCode) -> Tagged_TrustedObject {
    Tagged_TrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedObject_HeapObject(value: Tagged_HeapObject) -> Tagged_TrustedObject {
    Tagged_TrustedObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedObject_Object(value: Tagged_Object) -> Tagged_TrustedObject {
    Tagged_TrustedObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedObject_07eb(value: Tagged_Union_Smi_TrustedObject) -> Tagged_TrustedObject {
    Tagged_TrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedObject_WasmImportData(value: Tagged_WasmImportData) -> Tagged_TrustedObject {
    Tagged_TrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedObject_0b8d(value: Tagged_WasmTrustedInstanceData) -> Tagged_TrustedObject {
    Tagged_TrustedObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_1338(value: Tagged_Union_Smi_TrustedObject) -> Tagged_TrustedPodArray_InliningPosition {
    Tagged_TrustedPodArray_InliningPosition::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedWeakFixedArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_TrustedWeakFixedArray {
    Tagged_TrustedWeakFixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedWeakFixedArray_Object(value: Tagged_Object) -> Tagged_TrustedWeakFixedArray {
    Tagged_TrustedWeakFixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Tuple2_HeapObject(value: Tagged_HeapObject) -> Tagged_Tuple2 {
    Tagged_Tuple2::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Tuple2_Object(value: Tagged_Object) -> Tagged_Tuple2 {
    Tagged_Tuple2::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanBitsetType_HeapObject(value: Tagged_HeapObject) -> Tagged_TurbofanBitsetType {
    Tagged_TurbofanBitsetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanBitsetType_Object(value: Tagged_Object) -> Tagged_TurbofanBitsetType {
    Tagged_TurbofanBitsetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a525(value: Tagged_HeapObject) -> Tagged_TurbofanHeapConstantType {
    Tagged_TurbofanHeapConstantType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanHeapConstantType_Object(value: Tagged_Object) -> Tagged_TurbofanHeapConstantType {
    Tagged_TurbofanHeapConstantType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4fc4(value: Tagged_HeapObject) -> Tagged_TurbofanOtherNumberConstantType {
    Tagged_TurbofanOtherNumberConstantType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_c518(value: Tagged_Object) -> Tagged_TurbofanOtherNumberConstantType {
    Tagged_TurbofanOtherNumberConstantType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanRangeType_HeapObject(value: Tagged_HeapObject) -> Tagged_TurbofanRangeType {
    Tagged_TurbofanRangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanRangeType_Object(value: Tagged_Object) -> Tagged_TurbofanRangeType {
    Tagged_TurbofanRangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanType_Object(value: Tagged_Object) -> Tagged_TurbofanType {
    Tagged_TurbofanType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanUnionType_HeapObject(value: Tagged_HeapObject) -> Tagged_TurbofanUnionType {
    Tagged_TurbofanUnionType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurbofanUnionType_Object(value: Tagged_Object) -> Tagged_TurbofanUnionType {
    Tagged_TurbofanUnionType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_051e(value: Tagged_HeapObject) -> Tagged_TurboshaftFloat64RangeType {
    Tagged_TurboshaftFloat64RangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_3963(value: Tagged_Object) -> Tagged_TurboshaftFloat64RangeType {
    Tagged_TurboshaftFloat64RangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a3c9(value: Tagged_HeapObject) -> Tagged_TurboshaftFloat64SetType {
    Tagged_TurboshaftFloat64SetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftFloat64SetType_Object(value: Tagged_Object) -> Tagged_TurboshaftFloat64SetType {
    Tagged_TurboshaftFloat64SetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftFloat64Type_Object(value: Tagged_Object) -> Tagged_TurboshaftFloat64Type {
    Tagged_TurboshaftFloat64Type::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftType_Object(value: Tagged_Object) -> Tagged_TurboshaftType {
    Tagged_TurboshaftType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_c523(value: Tagged_HeapObject) -> Tagged_TurboshaftWord32RangeType {
    Tagged_TurboshaftWord32RangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftWord32RangeType_Object(value: Tagged_Object) -> Tagged_TurboshaftWord32RangeType {
    Tagged_TurboshaftWord32RangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f23e(value: Tagged_HeapObject) -> Tagged_TurboshaftWord32SetType {
    Tagged_TurboshaftWord32SetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftWord32SetType_Object(value: Tagged_Object) -> Tagged_TurboshaftWord32SetType {
    Tagged_TurboshaftWord32SetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftWord32Type_Object(value: Tagged_Object) -> Tagged_TurboshaftWord32Type {
    Tagged_TurboshaftWord32Type::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_68d7(value: Tagged_HeapObject) -> Tagged_TurboshaftWord64RangeType {
    Tagged_TurboshaftWord64RangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftWord64RangeType_Object(value: Tagged_Object) -> Tagged_TurboshaftWord64RangeType {
    Tagged_TurboshaftWord64RangeType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_bde5(value: Tagged_HeapObject) -> Tagged_TurboshaftWord64SetType {
    Tagged_TurboshaftWord64SetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftWord64SetType_Object(value: Tagged_Object) -> Tagged_TurboshaftWord64SetType {
    Tagged_TurboshaftWord64SetType::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TurboshaftWord64Type_Object(value: Tagged_Object) -> Tagged_TurboshaftWord64Type {
    Tagged_TurboshaftWord64Type::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_UncompiledData_HeapObject(value: Tagged_HeapObject) -> Tagged_UncompiledData {
    Tagged_UncompiledData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_UncompiledData_Object(value: Tagged_Object) -> Tagged_UncompiledData {
    Tagged_UncompiledData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_UncompiledData_TrustedObject(value: Tagged_TrustedObject) -> Tagged_UncompiledData {
    Tagged_UncompiledData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_UncompiledData_UncompiledData(value: Tagged_UncompiledData) -> Tagged_UncompiledData {
    Tagged_UncompiledData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_36e7(value: Tagged_HeapObject) -> Tagged_UncompiledDataWithPreparseData {
    Tagged_UncompiledDataWithPreparseData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_64ad(value: Tagged_Object) -> Tagged_UncompiledDataWithPreparseData {
    Tagged_UncompiledDataWithPreparseData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_74fe(value: Tagged_UncompiledData) -> Tagged_UncompiledDataWithPreparseData {
    Tagged_UncompiledDataWithPreparseData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_e72f(value: Tagged_HeapObject) -> Tagged_466b { Tagged_466b::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_70cf(value: Tagged_Object) -> Tagged_466b { Tagged_466b::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_f81f(value: Tagged_UncompiledData) -> Tagged_466b {
    Tagged_466b::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_e3ad(value: Tagged_e5ba) -> Tagged_466b { Tagged_466b::new_usize(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_35be(value: Tagged_HeapObject) -> Tagged_b477 { Tagged_b477::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_d8a9(value: Tagged_Object) -> Tagged_b477 { Tagged_b477::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_b96c(value: Tagged_UncompiledData) -> Tagged_b477 {
    Tagged_b477::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_741b(value: Tagged_HeapObject) -> Tagged_c912 { Tagged_c912::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_b2da(value: Tagged_Object) -> Tagged_c912 { Tagged_c912::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_67f5(value: Tagged_UncompiledData) -> Tagged_c912 {
    Tagged_c912::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_e1fc(value: Tagged_e5ba) -> Tagged_c912 { Tagged_c912::new_usize(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Undefined_Object(value: Tagged_Object) -> Tagged_Undefined {
    Tagged_Undefined::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b681(value: Tagged_HeapObject) -> Tagged_UninitializedHeapNumber {
    Tagged_UninitializedHeapNumber::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_UninitializedHeapNumber_Object(value: Tagged_Object) -> Tagged_UninitializedHeapNumber {
    Tagged_UninitializedHeapNumber::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b99e(value: Tagged_e6f4) -> Tagged_UninitializedHeapNumber {
    Tagged_UninitializedHeapNumber::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_dd07(value: Tagged_Object) -> Tagged_Union_ByteArray_FixedArray {
    Tagged_Union_ByteArray_FixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a45a(value: Tagged_Union_Smi_TrustedObject) -> Tagged_a326 {
    Tagged_a326::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9fc2(value: Tagged_TrustedObject) -> Tagged_5761 { Tagged_5761::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_4286(value: Tagged_AbstractCode) -> Tagged_Union_Code_BytecodeArray {
    Tagged_Union_Code_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_Code_BytecodeArray_Object(value: Tagged_Object) -> Tagged_Union_Code_BytecodeArray {
    Tagged_Union_Code_BytecodeArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_77a5(value: internal_Tagged_f805_8f805) -> Tagged_Union_Code_BytecodeArray {
    Tagged_Union_Code_BytecodeArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_078e(value: Tagged_JSAny) -> Tagged_e6f4 { Tagged_e6f4::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_HeapObjectReference_Object(value: Tagged_Object) -> Tagged_HeapObjectReference {
    Tagged_HeapObjectReference::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObjectReference_MaybeObject(value: Tagged_MaybeObject) -> Tagged_HeapObjectReference {
    Tagged_HeapObjectReference::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCallable_JSReceiver(value: Tagged_JSReceiver) -> Tagged_JSCallable {
    Tagged_JSCallable::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSCallable_Object(value: Tagged_Object) -> Tagged_JSCallable {
    Tagged_JSCallable::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_8f5e(value: Tagged_HeapObject) -> Tagged_ea67 { Tagged_ea67::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_02a0(value: Tagged_5e7b) -> Tagged_5e7b { Tagged_5e7b::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_JSPrototype_HeapObject(value: Tagged_HeapObject) -> Tagged_JSPrototype {
    Tagged_JSPrototype::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPrototype_Object(value: Tagged_Object) -> Tagged_JSPrototype {
    Tagged_JSPrototype::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSPrototype_JSPrototype(value: Tagged_JSPrototype) -> Tagged_JSPrototype {
    Tagged_JSPrototype::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_Name_Smi_Object(value: Tagged_Object) -> Tagged_Union_Name_Smi {
    Tagged_Union_Name_Smi::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_84d1(value: Tagged_487e) -> Tagged_Union_ScopeInfo_TheHole {
    Tagged_Union_ScopeInfo_TheHole::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_ScopeInfo_Undefined_Object(value: Tagged_Object) -> Tagged_Union_ScopeInfo_Undefined {
    Tagged_Union_ScopeInfo_Undefined::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5fb7(value: Tagged_MaybeObject) -> Tagged_ac1b { Tagged_ac1b::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Union_Smi_Code_Object(value: Tagged_Object) -> Tagged_Union_Smi_Code {
    Tagged_Union_Smi_Code::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_01eb(value: Tagged_Object) -> Tagged_Union_Smi_CppGCManagedBase {
    Tagged_Union_Smi_CppGCManagedBase::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_d3db(value: Tagged_MaybeObject) -> Tagged_5b87 { Tagged_5b87::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_JSAny_Object(value: Tagged_Object) -> Tagged_JSAny {
    Tagged_JSAny::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSAny_a5ef(value: Tagged_4e56) -> Tagged_JSAny {
    Tagged_JSAny::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSAny_0050(value: Tagged_a5ac) -> Tagged_JSAny {
    Tagged_JSAny::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Number_HeapNumber(value: Tagged_HeapNumber) -> Tagged_Number {
    Tagged_Number::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Number_Object(value: Tagged_Object) -> Tagged_Number {
    Tagged_Number::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Number_Smi(value: Tagged_Smi) -> Tagged_Number { Tagged_Number::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Number_JSAny(value: Tagged_JSAny) -> Tagged_Number {
    Tagged_Number::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_0306(value: Tagged_Object) -> Tagged_a697 { Tagged_a697::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_Union_Smi_PromiseReaction_Object(value: Tagged_Object) -> Tagged_Union_Smi_PromiseReaction {
    Tagged_Union_Smi_PromiseReaction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_396a(value: Tagged_9f24) -> Tagged_b0e7 { Tagged_b0e7::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_7b52(value: Tagged_Object) -> Tagged_Union_Smi_SharedFunctionInfo {
    Tagged_Union_Smi_SharedFunctionInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ac18(value: Tagged_Union_Smi_TrustedObject) -> Tagged_d2ec {
    Tagged_d2ec::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_Smi_String__Object(value: Tagged_Object) -> Tagged_Union_Smi_String_ {
    Tagged_Union_Smi_String_::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_850e(value: Tagged_Union_Smi_String__ScopeInfo) -> Tagged_Union_Smi_String_ {
    Tagged_Union_Smi_String_::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b790(value: Tagged_HeapObject) -> Tagged_1f9b { Tagged_1f9b::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_487d(value: Tagged_Object) -> Tagged_1f9b { Tagged_1f9b::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_5019(value: Tagged_PropertyArray) -> Tagged_1f9b { Tagged_1f9b::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_065e(value: Tagged_1f9b) -> Tagged_1f9b { Tagged_1f9b::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_325a(value: Tagged_Object) -> Tagged_Union_Smi_TrustedByteArray {
    Tagged_Union_Smi_TrustedByteArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_d95d(value: Tagged_Object) -> Tagged_Union_Smi_TrustedFixedArray {
    Tagged_Union_Smi_TrustedFixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_Smi_TrustedObject_Object(value: Tagged_Object) -> Tagged_Union_Smi_TrustedObject {
    Tagged_Union_Smi_TrustedObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_Smi_UncompiledData_Object(value: Tagged_Object) -> Tagged_Union_Smi_UncompiledData {
    Tagged_Union_Smi_UncompiledData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_Smi_Undefined_Object(value: Tagged_Object) -> Tagged_Union_Smi_Undefined {
    Tagged_Union_Smi_Undefined::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a559(value: Tagged_Object) -> Tagged_Union_Smi_WasmCapiFunctionData {
    Tagged_Union_Smi_WasmCapiFunctionData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_af1d(value: Tagged_Object) -> Tagged_1cd4 { Tagged_1cd4::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_c75b(value: Tagged_Object) -> Tagged_Union_Smi_WasmFunctionData {
    Tagged_Union_Smi_WasmFunctionData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Union_String__Undefined_Object(value: Tagged_Object) -> Tagged_Union_String__Undefined {
    Tagged_Union_String__Undefined::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_00dd(value: Tagged_1f9b) -> Tagged_3308 { Tagged_3308::new(value.base.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_5285(value: Tagged_Object) -> Tagged_Union_TheHole_WeakFixedArray {
    Tagged_Union_TheHole_WeakFixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_82fe(value: Tagged_Object) -> Tagged_Union_Undefined_FixedDoubleArray {
    Tagged_Union_Undefined_FixedDoubleArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_b5b4(value: Tagged_HeapObject) -> Tagged_Union_Undefined_JSReceiver {
    Tagged_Union_Undefined_JSReceiver::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmArray_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmArray {
    Tagged_WasmArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmArray_Object(value: Tagged_Object) -> Tagged_WasmArray {
    Tagged_WasmArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCapiFunction_Object(value: Tagged_Object) -> Tagged_WasmCapiFunction {
    Tagged_WasmCapiFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCapiFunction_ffd8(value: Tagged_Union_JSFunction_Undefined) -> Tagged_WasmCapiFunction {
    Tagged_WasmCapiFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCapiFunctionData_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmCapiFunctionData {
    Tagged_WasmCapiFunctionData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCapiFunctionData_Object(value: Tagged_Object) -> Tagged_WasmCapiFunctionData {
    Tagged_WasmCapiFunctionData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_f599(value: Tagged_WasmCapiFunctionData) -> Tagged_WasmCapiFunctionData {
    Tagged_WasmCapiFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_9bbd(value: Tagged_HeapObject) -> Tagged_WasmContinuationObject {
    Tagged_WasmContinuationObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmContinuationObject_Object(value: Tagged_Object) -> Tagged_WasmContinuationObject {
    Tagged_WasmContinuationObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCustomMap_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmCustomMap {
    Tagged_WasmCustomMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCustomMap_Map(value: Tagged_Map) -> Tagged_WasmCustomMap {
    Tagged_WasmCustomMap::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCustomMap_Object(value: Tagged_Object) -> Tagged_WasmCustomMap {
    Tagged_WasmCustomMap::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCustomMapWrapper_Object(value: Tagged_Object) -> Tagged_WasmCustomMapWrapper {
    Tagged_WasmCustomMapWrapper::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmDispatchTable_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_WasmDispatchTable {
    Tagged_WasmDispatchTable::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmDispatchTable_Object(value: Tagged_Object) -> Tagged_WasmDispatchTable {
    Tagged_WasmDispatchTable::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7f57(value: Tagged_Union_Smi_TrustedObject) -> Tagged_WasmDispatchTable {
    Tagged_WasmDispatchTable::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_aff6(value: Tagged_WasmDispatchTable) -> Tagged_WasmDispatchTable {
    Tagged_WasmDispatchTable::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_61b5(value: Tagged_HeapObject) -> Tagged_WasmDispatchTableForImports {
    Tagged_WasmDispatchTableForImports::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a183(value: Tagged_Object) -> Tagged_WasmDispatchTableForImports {
    Tagged_WasmDispatchTableForImports::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExceptionPackage_Object(value: Tagged_Object) -> Tagged_WasmExceptionPackage {
    Tagged_WasmExceptionPackage::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExceptionTag_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmExceptionTag {
    Tagged_WasmExceptionTag::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExceptionTag_Object(value: Tagged_Object) -> Tagged_WasmExceptionTag {
    Tagged_WasmExceptionTag::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExportedFunction_JSReceiver(value: Tagged_JSReceiver) -> Tagged_WasmExportedFunction {
    Tagged_WasmExportedFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExportedFunction_Object(value: Tagged_Object) -> Tagged_WasmExportedFunction {
    Tagged_WasmExportedFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_10b2(value: Tagged_HeapObject) -> Tagged_WasmExportedFunctionData {
    Tagged_WasmExportedFunctionData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExportedFunctionData_Object(value: Tagged_Object) -> Tagged_WasmExportedFunctionData {
    Tagged_WasmExportedFunctionData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_1140(value: Tagged_TrustedObject) -> Tagged_WasmExportedFunctionData {
    Tagged_WasmExportedFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7970(value: Tagged_Union_Smi_TrustedObject) -> Tagged_WasmExportedFunctionData {
    Tagged_WasmExportedFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7695(value: Tagged_WasmExportedFunctionData) -> Tagged_WasmExportedFunctionData {
    Tagged_WasmExportedFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_63b4(value: Tagged_WasmFunctionData) -> Tagged_WasmExportedFunctionData {
    Tagged_WasmExportedFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExternalFunction_Object(value: Tagged_Object) -> Tagged_WasmExternalFunction {
    Tagged_WasmExternalFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFastApiCallData_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmFastApiCallData {
    Tagged_WasmFastApiCallData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFastApiCallData_Object(value: Tagged_Object) -> Tagged_WasmFastApiCallData {
    Tagged_WasmFastApiCallData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFuncRef_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmFuncRef {
    Tagged_WasmFuncRef::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFuncRef_Object(value: Tagged_Object) -> Tagged_WasmFuncRef {
    Tagged_WasmFuncRef::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFunctionData_Object(value: Tagged_Object) -> Tagged_WasmFunctionData {
    Tagged_WasmFunctionData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFunctionData_8143(value: Tagged_Union_Smi_TrustedObject) -> Tagged_WasmFunctionData {
    Tagged_WasmFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmFunctionData_7b75(value: Tagged_WasmFunctionData) -> Tagged_WasmFunctionData {
    Tagged_WasmFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmGlobalObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmGlobalObject {
    Tagged_WasmGlobalObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmGlobalObject_Object(value: Tagged_Object) -> Tagged_WasmGlobalObject {
    Tagged_WasmGlobalObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmImportData_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmImportData {
    Tagged_WasmImportData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmImportData_Object(value: Tagged_Object) -> Tagged_WasmImportData {
    Tagged_WasmImportData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmImportData_TrustedObject(value: Tagged_TrustedObject) -> Tagged_WasmImportData {
    Tagged_WasmImportData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmImportData_00fb(value: Tagged_8a87) -> Tagged_WasmImportData {
    Tagged_WasmImportData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInstanceObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmInstanceObject {
    Tagged_WasmInstanceObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInstanceObject_JSObject(value: Tagged_JSObject) -> Tagged_WasmInstanceObject {
    Tagged_WasmInstanceObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInstanceObject_Object(value: Tagged_Object) -> Tagged_WasmInstanceObject {
    Tagged_WasmInstanceObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInstanceObject_JSAny(value: Tagged_JSAny) -> Tagged_WasmInstanceObject {
    Tagged_WasmInstanceObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInternalFunction_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmInternalFunction {
    Tagged_WasmInternalFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInternalFunction_Object(value: Tagged_Object) -> Tagged_WasmInternalFunction {
    Tagged_WasmInternalFunction::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmMemoryObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmMemoryObject {
    Tagged_WasmMemoryObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmMemoryObject_Object(value: Tagged_Object) -> Tagged_WasmMemoryObject {
    Tagged_WasmMemoryObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmModuleObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmModuleObject {
    Tagged_WasmModuleObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmModuleObject_JSObject(value: Tagged_JSObject) -> Tagged_WasmModuleObject {
    Tagged_WasmModuleObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmModuleObject_Object(value: Tagged_Object) -> Tagged_WasmModuleObject {
    Tagged_WasmModuleObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmNull_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmNull {
    Tagged_WasmNull::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmNull_Object(value: Tagged_Object) -> Tagged_WasmNull {
    Tagged_WasmNull::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmObject_Object(value: Tagged_Object) -> Tagged_WasmObject {
    Tagged_WasmObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmResumeData_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmResumeData {
    Tagged_WasmResumeData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmResumeData_Object(value: Tagged_Object) -> Tagged_WasmResumeData {
    Tagged_WasmResumeData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmStackObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmStackObject {
    Tagged_WasmStackObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmStackObject_Object(value: Tagged_Object) -> Tagged_WasmStackObject {
    Tagged_WasmStackObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmStringViewIter_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmStringViewIter {
    Tagged_WasmStringViewIter::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmStringViewIter_Object(value: Tagged_Object) -> Tagged_WasmStringViewIter {
    Tagged_WasmStringViewIter::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmStruct_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmStruct {
    Tagged_WasmStruct::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmStruct_Object(value: Tagged_Object) -> Tagged_WasmStruct {
    Tagged_WasmStruct::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmSuspenderObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmSuspenderObject {
    Tagged_WasmSuspenderObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmSuspenderObject_Object(value: Tagged_Object) -> Tagged_WasmSuspenderObject {
    Tagged_WasmSuspenderObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_e330(value: Tagged_WasmSuspenderObject) -> Tagged_WasmSuspenderObject {
    Tagged_WasmSuspenderObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmSuspendingObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmSuspendingObject {
    Tagged_WasmSuspendingObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmSuspendingObject_JSReceiver(value: Tagged_JSReceiver) -> Tagged_WasmSuspendingObject {
    Tagged_WasmSuspendingObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmSuspendingObject_Object(value: Tagged_Object) -> Tagged_WasmSuspendingObject {
    Tagged_WasmSuspendingObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTableObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmTableObject {
    Tagged_WasmTableObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTableObject_Object(value: Tagged_Object) -> Tagged_WasmTableObject {
    Tagged_WasmTableObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTagObject_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmTagObject {
    Tagged_WasmTagObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTagObject_JSObject(value: Tagged_JSObject) -> Tagged_WasmTagObject {
    Tagged_WasmTagObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTagObject_Object(value: Tagged_Object) -> Tagged_WasmTagObject {
    Tagged_WasmTagObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_5f2f(value: Tagged_HeapObject) -> Tagged_WasmTrustedInstanceData {
    Tagged_WasmTrustedInstanceData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTrustedInstanceData_Object(value: Tagged_Object) -> Tagged_WasmTrustedInstanceData {
    Tagged_WasmTrustedInstanceData::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7f16(value: Tagged_TrustedObject) -> Tagged_WasmTrustedInstanceData {
    Tagged_WasmTrustedInstanceData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTypeInfo_HeapObject_Tagged_HeapObject(value: Tagged_HeapObject) -> Tagged_WasmTypeInfo {
    Tagged_WasmTypeInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTypeInfo_Object(value: Tagged_Object) -> Tagged_WasmTypeInfo {
    Tagged_WasmTypeInfo::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmValueObject_Object(value: Tagged_Object) -> Tagged_WasmValueObject {
    Tagged_WasmValueObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_WeakArrayList {
    Tagged_WeakArrayList::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_Object(value: Tagged_Object) -> Tagged_WeakArrayList {
    Tagged_WeakArrayList::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_7966(value: Tagged_Union_Smi_WeakArrayList) -> Tagged_WeakArrayList {
    Tagged_WeakArrayList::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_3dff(value: Tagged_Union_WeakArrayList_Undefined) -> Tagged_WeakArrayList {
    Tagged_WeakArrayList::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_0a68(value: Tagged_efc8) -> Tagged_WeakArrayList {
    Tagged_WeakArrayList::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_WeakArrayList(value: Tagged_WeakArrayList) -> Tagged_WeakArrayList {
    Tagged_WeakArrayList::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakCell_HeapObject(value: Tagged_HeapObject) -> Tagged_WeakCell {
    Tagged_WeakCell::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakCell_Object(value: Tagged_Object) -> Tagged_WeakCell {
    Tagged_WeakCell::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakCell_2137(value: Tagged_Union_Undefined_WeakCell) -> Tagged_WeakCell {
    Tagged_WeakCell::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakCell_cb46(value: Tagged_Union_WeakCell_Undefined) -> Tagged_WeakCell {
    Tagged_WeakCell::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakFixedArray_HeapObject_Tagged_HeapObject(
    value: Tagged_HeapObject,
) -> Tagged_WeakFixedArray {
    Tagged_WeakFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakFixedArray_Object(value: Tagged_Object) -> Tagged_WeakFixedArray {
    Tagged_WeakFixedArray::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakFixedArray_9cb8(value: Tagged_Union_TheHole_WeakFixedArray) -> Tagged_WeakFixedArray {
    Tagged_WeakFixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakFixedArray_2fc3(value: Tagged_efc8) -> Tagged_WeakFixedArray {
    Tagged_WeakFixedArray::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_8110(value: Tagged_HeapObject) -> Tagged_WeakHomomorphicFixedArray {
    Tagged_WeakHomomorphicFixedArray::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WeakHomomorphicFixedArray_Object(value: Tagged_Object) -> Tagged_WeakHomomorphicFixedArray {
    Tagged_WeakHomomorphicFixedArray::new(value.base.ptr())
}

// `TryCast<T>(value, &out)` casts `value` to a tagged object of type `T` and
// writes the value to `out`, returning true if the cast succeeded and false if
// it failed.
#[inline]
pub unsafe fn TryCast_AccessorPair_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_AccessorPair,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_AccessorPair_Object(value) {
        return false;
    }
    *out = UncheckedCast_AccessorPair_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_AccessorPair_Object_Tagged(value: Tagged_Object, out: *mut Tagged_AccessorPair) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_AccessorPair_Object(value) {
        return false;
    }
    *out = UncheckedCast_AccessorPair_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_55aa(value: DirectHandle_HeapObject, out: *mut DirectHandle_ArrayBoilerplateDescription) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_41c8(value) {
        return false;
    }
    *out = UncheckedCast_fa69(value);
    true
}

#[inline]
pub unsafe fn TryCast_0db3(value: Handle_HeapObject, out: *mut Handle_ArrayBoilerplateDescription) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c587(value) {
        return false;
    }
    *out = UncheckedCast_0171(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_b73f(value: Tagged_TrustedObject, out: *mut Tagged_BytecodeArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_TrustedObject(value) {
        return false;
    }
    *out = UncheckedCast_BytecodeArray_TrustedObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_b8d9(value: Tagged_5761, out: *mut Tagged_BytecodeArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_6aa7(value) {
        return false;
    }
    *out = UncheckedCast_BytecodeArray_c7ef(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_6141(value: DirectHandle_1ba2, out: *mut DirectHandle_BytecodeArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_e801(value) {
        return false;
    }
    *out = UncheckedCast_BytecodeArray_b6b2(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_1b36(
    value: Tagged_Union_Code_BytecodeArray,
    out: *mut Tagged_BytecodeArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_6580(value) {
        return false;
    }
    *out = UncheckedCast_BytecodeArray_1a45(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_732f(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut Tagged_BytecodeArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_5092(value) {
        return false;
    }
    *out = UncheckedCast_BytecodeArray_f6b3(value);
    true
}

#[inline]
pub unsafe fn TryCast_Code_TrustedObject_Tagged(value: Tagged_TrustedObject, out: *mut Tagged_Code) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Code_TrustedObject(value) {
        return false;
    }
    *out = UncheckedCast_Code_TrustedObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Code_30ca(value: DirectHandle_1ba2, out: *mut DirectHandle_Code) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Code_fc7b(value) {
        return false;
    }
    *out = UncheckedCast_Code_f6f8(value);
    true
}

#[inline]
pub unsafe fn TryCast_Code_Union_Smi_Code_Tagged(value: Tagged_Union_Smi_Code, out: *mut Tagged_Code) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Code_Union_Smi_Code(value) {
        return false;
    }
    *out = UncheckedCast_Code_Union_Smi_Code(value);
    true
}

#[inline]
pub unsafe fn TryCast_Code_ac7f(value: Tagged_Union_Smi_TrustedObject, out: *mut Tagged_Code) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Code_Union_Smi_TrustedObject(value) {
        return false;
    }
    *out = UncheckedCast_Code_Union_Smi_TrustedObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_DataHandler_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_DataHandler) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_DataHandler_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_DataHandler_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_ExternalString_String__Tagged(value: Tagged_String_, out: *mut Tagged_ExternalString) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ExternalString_String_(value) {
        return false;
    }
    *out = UncheckedCast_ExternalString_String_(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_Object_Handle(value: Handle_Object, out: *mut Handle_FixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_FixedArray_Object(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_FixedArray_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_FreeSpace_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_FreeSpace) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FreeSpace_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_FreeSpace_HeapObject_Tagged_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapNumber_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_HeapNumber) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapNumber_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapNumber_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_AllocationSite_Tagged(
    value: Tagged_AllocationSite,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_AllocationSite(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_AllocationSite(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_bf00(value: Tagged_ArrayBoilerplateDescription, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_5708(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_e005(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_BytecodeArray_Tagged(
    value: Tagged_BytecodeArray,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_BytecodeArray(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_BytecodeArray(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Cell_Tagged(value: Tagged_Cell, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Cell(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Cell(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_437e(value: Tagged_ClosureFeedbackCellArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_0af2(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_66cf(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Code_Tagged(value: Tagged_Code, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Code(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Code(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Context_Tagged(value: Tagged_Context, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Context(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Context(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_206a(value: Tagged_DescriptorArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_DescriptorArray(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_DescriptorArray(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_FeedbackCell_Tagged(value: Tagged_FeedbackCell, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_FeedbackCell(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_FeedbackCell(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_FieldType_Tagged(value: Tagged_FieldType, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_FieldType(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_FieldType(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_FixedArray_Tagged(value: Tagged_FixedArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_FixedArray(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_FixedArray(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_FixedArrayBase_Tagged(
    value: Tagged_FixedArrayBase,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_FixedArrayBase(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_FixedArrayBase(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_8e60(value: Tagged_FunctionTemplateInfo, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_FunctionTemplateInfo(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_FunctionTemplateInfo(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_HeapNumber_Tagged(value: Tagged_HeapNumber, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_HeapNumber(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_HeapNumber(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_d00d(value: Tagged_InternalizedString, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_InternalizedString(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_InternalizedString(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSArray_Tagged(value: Tagged_JSArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSArray(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSArray(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSFunction_Tagged(value: Tagged_JSFunction, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSFunction(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSFunction(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSGlobalObject_Tagged(
    value: Tagged_JSGlobalObject,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSGlobalObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSGlobalObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSGlobalProxy_Tagged(
    value: Tagged_JSGlobalProxy,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSGlobalProxy(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSGlobalProxy(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_d0bc(value: Tagged_JSModuleNamespace, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSModuleNamespace(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSModuleNamespace(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSObject_Tagged(value: Tagged_JSObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Map_Tagged(value: Tagged_Map, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Map(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Map(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Name_Tagged(value: Tagged_Name, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Name(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Name(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_NativeContext_Tagged(
    value: Tagged_NativeContext,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_NativeContext(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_NativeContext(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Object_DirectHandle_Object(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Object_Handle(value: Handle_Object, out: *mut Handle_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_HeapObject_Object(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_HeapObject_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Object_Tagged(value: Tagged_Object, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_3fe9(value: Tagged_ObjectBoilerplateDescription, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_41d2(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_f3a4(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_PropertyCell_Tagged(value: Tagged_PropertyCell, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_PropertyCell(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_PropertyCell(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_PrototypeInfo_Tagged(
    value: Tagged_PrototypeInfo,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_PrototypeInfo(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_PrototypeInfo(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_a945(value: Tagged_RegExpBoilerplateDescription, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_dc92(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_bd3c(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_ScopeInfo_Tagged(value: Tagged_ScopeInfo, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_ScopeInfo(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_ScopeInfo(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_8556(value: Tagged_ScriptContextTable, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_ScriptContextTable(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_ScriptContextTable(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_73d7(value: Tagged_SeqOneByteString, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_SeqOneByteString(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_SeqOneByteString(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_ad8b(value: Tagged_SeqTwoByteString, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_SeqTwoByteString(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_SeqTwoByteString(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_d5fd(value: Tagged_SharedFunctionInfo, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_SharedFunctionInfo(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_SharedFunctionInfo(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Smi(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Smi(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_String__Tagged(value: Tagged_String_, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_String_(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_String_(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_1f36(value: Tagged_TemplateObjectDescription, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_7de9(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_2e08(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_e780(value: Tagged_TrustedByteArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_TrustedByteArray(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_TrustedByteArray(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_TrustedObject_Tagged(
    value: Tagged_TrustedObject,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_TrustedObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_TrustedObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSCallable_Tagged(value: Tagged_JSCallable, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSCallable(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSCallable(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_18bc(value: Tagged_5e7b, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_bc42(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_4783(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSPrototype_Tagged(value: Tagged_JSPrototype, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSPrototype(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSPrototype(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_8221(value: Tagged_Union_Smi_AllocationSite, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_3bf5(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_c33b(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_afb9(value: Tagged_accb, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_3d92(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_f6ff(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_JSAny_Tagged(value: Tagged_JSAny, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_JSAny(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_JSAny(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Number_Tagged(value: Tagged_Number, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Number(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Number(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_bf1b(value: Tagged_b0e7, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_25e4(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_d3a7(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_7740(value: Tagged_1f9b, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_b3d8(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_ea72(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_eb4c(value: Tagged_Union_TheHole_JSObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_cfd7(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_da14(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_e99d(value: Tagged_69f1, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_11d2(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_1159(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_ec4f(value: Tagged_8a87, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_edfa(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_dba1(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_1d60(value: Tagged_WasmInternalFunction, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_WasmInternalFunction(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_WasmInternalFunction(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_7ace(value: Tagged_WasmTrustedInstanceData, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_fa92(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_ee50(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_75b6(value: Tagged_WeakHomomorphicFixedArray, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_24e8(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_2969(value);
    true
}

#[inline]
pub unsafe fn TryCast_Hole_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Hole) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Hole_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Hole_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_5b58(value: DirectHandle_String_, out: *mut DirectHandle_InternalizedString) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_InternalizedString_String_(value) {
        return false;
    }
    *out = UncheckedCast_InternalizedString_String__DirectHandle_String_(value);
    true
}

#[inline]
pub unsafe fn TryCast_InterpreterData_3adc(value: Tagged_TrustedObject, out: *mut Tagged_InterpreterData) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_InterpreterData_TrustedObject(value) {
        return false;
    }
    *out = UncheckedCast_InterpreterData_TrustedObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_InterpreterData_8c70(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut Tagged_InterpreterData,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_InterpreterData_ad4c(value) {
        return false;
    }
    *out = UncheckedCast_InterpreterData_15a6(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArray_Object_DirectHandle(value: DirectHandle_Object, out: *mut DirectHandle_JSArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSArray_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSArray_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArrayBuffer_Object_Tagged(value: Tagged_Object, out: *mut Tagged_JSArrayBuffer) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSArrayBuffer_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSArrayBuffer_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArrayBuffer_b885(
    value: DirectHandle_Union_JSArrayBuffer_Undefined,
    out: *mut DirectHandle_JSArrayBuffer,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSArrayBuffer_d726(value) {
        return false;
    }
    *out = UncheckedCast_JSArrayBuffer_5a28(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArrayBuffer_dde0(
    value: Tagged_Union_JSArrayBuffer_Undefined,
    out: *mut Tagged_JSArrayBuffer,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSArrayBuffer_064c(value) {
        return false;
    }
    *out = UncheckedCast_JSArrayBuffer_37c2(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSBoundFunction_ae4a(value: DirectHandle_Object, out: *mut DirectHandle_JSBoundFunction) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSBoundFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSBoundFunction_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_HeapObject_Handle(value: Handle_HeapObject, out: *mut Handle_JSFunction) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSFunction_HeapObject(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_JSFunction_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_JSFunction,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSFunction_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_Object_Tagged(value: Tagged_Object, out: *mut Tagged_JSFunction) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSFunction_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_JSAny_Handle(value: Handle_JSAny, out: *mut Handle_JSFunction) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSFunction_JSAny(value) {
        return false;
    }
    *out = UncheckedCast_JSFunction_JSAny(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSGlobalObject_JSObject_Tagged(value: Tagged_JSObject, out: *mut Tagged_JSGlobalObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSGlobalObject_JSObject(value) {
        return false;
    }
    *out = UncheckedCast_JSGlobalObject_JSObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSObject_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_JSObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSObject_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPromise_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_JSPromise,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSPromise_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSPromise_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_JSReceiver,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSReceiver_Object_DirectHandle_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSReceiver_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_Object_Handle(value: Handle_Object, out: *mut Handle_JSReceiver) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSReceiver_Object(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_JSReceiver_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_JSPrototype_Tagged(value: Tagged_JSPrototype, out: *mut Tagged_JSReceiver) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSReceiver_JSPrototype(value) {
        return false;
    }
    *out = UncheckedCast_JSReceiver_JSPrototype(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    out: *mut DirectHandle_JSReceiver,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSReceiver_JSAny_DirectHandle_JSAny(value) {
        return false;
    }
    *out = UncheckedCast_JSReceiver_JSAny_DirectHandle_JSAny(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSTypedArray_Object_Tagged(value: Tagged_Object, out: *mut Tagged_JSTypedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSTypedArray_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSTypedArray_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_c6af(value: DirectHandle_Object, out: *mut DirectHandle_JSWrappedFunction) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSWrappedFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSWrappedFunction_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_Map_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Map) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Map_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Map_HeapObject_Tagged_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Map_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Map) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Map_Object(value) {
        return false;
    }
    *out = UncheckedCast_Map_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_Module_Object_Handle(value: Handle_Object, out: *mut Handle_Module) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_Module_Object(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_Module_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_3a6c(value: Handle_InState_Module_3, out: *mut Handle_InState_SourceTextModule_3) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9048(value) {
        return false;
    }
    *out = UncheckedCast_2847(value);
    true
}

#[inline]
pub unsafe fn TryCast_cbd9(
    value: DirectHandle_InState_Module_1_2,
    out: *mut DirectHandle_InState_SourceTextModule_1_2,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_92fa(value) {
        return false;
    }
    *out = UncheckedCast_d1fc(value);
    true
}

#[inline]
pub unsafe fn TryCast_ae07(value: DirectHandle_a0a7, out: *mut DirectHandle_InState_SourceTextModule_1_2) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3cd0(value) {
        return false;
    }
    *out = UncheckedCast_293b(value);
    true
}

#[inline]
pub unsafe fn TryCast_2bb9(value: Handle_InState_Module_1, out: *mut Handle_InState_SourceTextModule_1) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d3c8(value) {
        return false;
    }
    *out = UncheckedCast_5344(value);
    true
}

#[inline]
pub unsafe fn TryCast_Name_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Name) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Name_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Name_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_NativeContext_b6a4(value: DirectHandle_Context, out: *mut DirectHandle_NativeContext) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_NativeContext_Context(value) {
        return false;
    }
    *out = UncheckedCast_NativeContext_Context_DirectHandle_Context(value);
    true
}

#[inline]
pub unsafe fn TryCast_148a(
    value: DirectHandle_HeapObject,
    out: *mut DirectHandle_ObjectBoilerplateDescription,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_e3ce(value) {
        return false;
    }
    *out = UncheckedCast_f190(value);
    true
}

#[inline]
pub unsafe fn TryCast_d742(value: Handle_HeapObject, out: *mut Handle_ObjectBoilerplateDescription) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9328(value) {
        return false;
    }
    *out = UncheckedCast_7657(value);
    true
}

#[inline]
pub unsafe fn TryCast_Oddball_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Oddball) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Oddball_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Oddball_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_OptimizedOut_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_OptimizedOut) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_OptimizedOut_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_OptimizedOut_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_PrototypeInfo_7a39(value: Tagged_b0e7, out: *mut Tagged_PrototypeInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_PrototypeInfo_161b(value) {
        return false;
    }
    *out = UncheckedCast_PrototypeInfo_b255(value);
    true
}

#[inline]
pub unsafe fn TryCast_2ccd(value: Tagged_Object, out: *mut Tagged_PrototypeSharedClosureInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_1e39(value) {
        return false;
    }
    *out = UncheckedCast_7027(value);
    true
}

#[inline]
pub unsafe fn TryCast_ScopeInfo_1f02(value: Tagged_487e, out: *mut Tagged_ScopeInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ScopeInfo_f053(value) {
        return false;
    }
    *out = UncheckedCast_ScopeInfo_23d1(value);
    true
}

#[inline]
pub unsafe fn TryCast_ScopeInfo_651f(value: Tagged_Union_Smi_String__ScopeInfo, out: *mut Tagged_ScopeInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ScopeInfo_2602(value) {
        return false;
    }
    *out = UncheckedCast_ScopeInfo_4d5f(value);
    true
}

#[inline]
pub unsafe fn TryCast_Script_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Script) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Script_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Script_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Script_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Script) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Script_Object(value) {
        return false;
    }
    *out = UncheckedCast_Script_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_5d64(value: Tagged_HeapObject, out: *mut Tagged_SharedFunctionInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SharedFunctionInfo_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_SharedFunctionInfo_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_4502(value: DirectHandle_Object, out: *mut DirectHandle_SharedFunctionInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SharedFunctionInfo_Object(value) {
        return false;
    }
    *out = UncheckedCast_SharedFunctionInfo_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_SharedFunctionInfo_Object_Tagged(
    value: Tagged_Object,
    out: *mut Tagged_SharedFunctionInfo,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SharedFunctionInfo_Object(value) {
        return false;
    }
    *out = UncheckedCast_SharedFunctionInfo_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_SharedFunctionInfo_JSAny_Handle(
    value: Handle_JSAny,
    out: *mut Handle_SharedFunctionInfo,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SharedFunctionInfo_JSAny(value) {
        return false;
    }
    *out = UncheckedCast_SharedFunctionInfo_JSAny(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_Object(value) {
        return false;
    }
    *out = UncheckedCast_Smi_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_MaybeObject_Tagged(value: Tagged_MaybeObject, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_MaybeObject(value) {
        return false;
    }
    *out = UncheckedCast_Smi_MaybeObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_SourceTextModule_Module_Handle(value: Handle_Module, out: *mut Handle_SourceTextModule) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SourceTextModule_Module(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_SourceTextModule_Module(value);
    true
}

#[inline]
pub unsafe fn TryCast_SourceTextModule_Module_Tagged(value: Tagged_Module, out: *mut Tagged_SourceTextModule) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SourceTextModule_Module(value) {
        return false;
    }
    *out = UncheckedCast_SourceTextModule_Module(value);
    true
}

#[inline]
pub unsafe fn TryCast_SourceTextModule_61f1(
    value: DirectHandle_InState_Module_1_2,
    out: *mut DirectHandle_SourceTextModule,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SourceTextModule_98ce(value) {
        return false;
    }
    *out = UncheckedCast_SourceTextModule_2492(value);
    true
}

#[inline]
pub unsafe fn TryCast_String__Object_Tagged(value: Tagged_Object, out: *mut Tagged_String_) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_String__Object(value) {
        return false;
    }
    *out = UncheckedCast_String__Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_Symbol_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Symbol) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Symbol_Object(value) {
        return false;
    }
    *out = UncheckedCast_Symbol_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_SyntheticModule_9c16(value: DirectHandle_Module, out: *mut DirectHandle_SyntheticModule) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SyntheticModule_Module(value) {
        return false;
    }
    *out = UncheckedCast_SyntheticModule_Module_DirectHandle_Module(value);
    true
}

#[inline]
pub unsafe fn TryCast_TemplateInfo_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_TemplateInfo) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TemplateInfo_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_TemplateInfo_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_TheHole_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_TheHole) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TheHole_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_TheHole_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_TrustedByteArray_721d(
    value: Tagged_Union_Smi_TrustedByteArray,
    out: *mut Tagged_TrustedByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TrustedByteArray_5150(value) {
        return false;
    }
    *out = UncheckedCast_TrustedByteArray_0c39(value);
    true
}

#[inline]
pub unsafe fn TryCast_3535(value: Tagged_Union_Smi_TrustedFixedArray, out: *mut Tagged_TrustedFixedArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_5d1e(value) {
        return false;
    }
    *out = UncheckedCast_2a05(value);
    true
}

#[inline]
pub unsafe fn TryCast_TrustedObject_f079(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut Tagged_TrustedObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TrustedObject_8526(value) {
        return false;
    }
    *out = UncheckedCast_TrustedObject_07eb(value);
    true
}

#[inline]
pub unsafe fn TryCast_Tuple2_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_Tuple2) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tuple2_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_Tuple2_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_Tuple2_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Tuple2) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tuple2_Object(value) {
        return false;
    }
    *out = UncheckedCast_Tuple2_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_1ceb(value: Tagged_UncompiledData, out: *mut Tagged_UncompiledDataWithPreparseData) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_68da(value) {
        return false;
    }
    *out = UncheckedCast_74fe(value);
    true
}

#[inline]
pub unsafe fn TryCast_f8ee(value: Tagged_UncompiledData, out: *mut Tagged_466b) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c2a7(value) {
        return false;
    }
    *out = UncheckedCast_f81f(value);
    true
}

#[inline]
pub unsafe fn TryCast_e1de(value: Tagged_e5ba, out: *mut Tagged_466b) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c8c6(value) {
        return false;
    }
    *out = UncheckedCast_e3ad(value);
    true
}

#[inline]
pub unsafe fn TryCast_4a85(value: Tagged_UncompiledData, out: *mut Tagged_b477) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_1487(value) {
        return false;
    }
    *out = UncheckedCast_b96c(value);
    true
}

#[inline]
pub unsafe fn TryCast_212a(value: Tagged_UncompiledData, out: *mut Tagged_c912) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_b67b(value) {
        return false;
    }
    *out = UncheckedCast_67f5(value);
    true
}

#[inline]
pub unsafe fn TryCast_2125(value: Tagged_e5ba, out: *mut Tagged_c912) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3051(value) {
        return false;
    }
    *out = UncheckedCast_e1fc(value);
    true
}

#[inline]
pub unsafe fn TryCast_f874(value: Tagged_Union_Smi_TrustedObject, out: *mut Tagged_a326) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_0503(value) {
        return false;
    }
    *out = UncheckedCast_a45a(value);
    true
}

#[inline]
pub unsafe fn TryCast_c22b(value: internal_Tagged_f805_8f805, out: *mut Tagged_Union_Code_BytecodeArray) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_60ef(value) {
        return false;
    }
    *out = UncheckedCast_77a5(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrototype_Object_DirectHandle(
    value: DirectHandle_Object,
    out: *mut DirectHandle_JSPrototype,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSPrototype_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSPrototype_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Object_DirectHandle(value: DirectHandle_Object, out: *mut DirectHandle_JSAny) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Object_DirectHandle_Object(value) {
        return false;
    }
    *out = UncheckedCast_JSAny_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Object_Handle(value: Handle_Object, out: *mut Handle_JSAny) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSAny_Object(value) {
        return false;
    }
    *out = crate::src::handles::handles::UncheckedCast_JSAny_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_affb(value: Tagged_WasmDispatchTable, out: *mut Tagged_WasmDispatchTable) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_cb19(value) {
        return false;
    }
    *out = UncheckedCast_aff6(value);
    true
}

#[inline]
pub unsafe fn TryCast_d8c6(value: Tagged_Union_Smi_TrustedObject, out: *mut Tagged_WasmExportedFunctionData) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d866(value) {
        return false;
    }
    *out = UncheckedCast_7970(value);
    true
}

#[inline]
pub unsafe fn TryCast_3311(value: Tagged_WasmFunctionData, out: *mut Tagged_WasmExportedFunctionData) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3789(value) {
        return false;
    }
    *out = UncheckedCast_63b4(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmFunctionData_8de0(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut Tagged_WasmFunctionData,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_WasmFunctionData_5f48(value) {
        return false;
    }
    *out = UncheckedCast_WasmFunctionData_8143(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmImportData_f5a7(value: Tagged_TrustedObject, out: *mut Tagged_WasmImportData) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_WasmImportData_TrustedObject(value) {
        return false;
    }
    *out = UncheckedCast_WasmImportData_TrustedObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmModuleObject_a2bf(
    value: DirectHandle_Object,
    out: *mut DirectHandle_WasmModuleObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_WasmModuleObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_WasmModuleObject_Object_DirectHandle_Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmNull_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_WasmNull) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_WasmNull_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_WasmNull_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_LargePage_BasePage(value: *mut BasePage, out: *mut *mut LargePage) -> bool {
    if !Is_LargePage_BasePage(value) {
        return false;
    }
    *out = value as *mut LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_MutablePage_BasePage(value: *mut BasePage, out: *mut *mut MutablePage) -> bool {
    if !Is_MutablePage_BasePage(value) {
        return false;
    }
    *out = value as *mut MutablePage;
    true
}

// `GCSafeCast<T>(value)` casts `object` to a tagged object of type `T` and
// should be used when the cast can be called from within a GC. The case all
// includes a debug check that `object` is either a tagged object of type `T`,
// or one of few special cases possible during GC (see GCAwareObjectTypeCheck):
// 1) `object` was already evacuated and the forwarding address refers to a
//     tagged object of type `T`.
// 2) During Scavenger, `object` is a large object.
// 3) During a conservative Scavenger, `object` is a pinned object.
pub unsafe fn GCSafeCast_AccessorInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_AccessorInfo {
    UncheckedCast_AccessorInfo_Object(object)
}

pub unsafe fn GCSafeCast_AllocationSite(object: Tagged_Object, heap: *const Heap) -> Tagged_AllocationSite {
    UncheckedCast_AllocationSite_Object(object)
}

pub unsafe fn GCSafeCast_ArrayList(object: Tagged_Object, heap: *const Heap) -> Tagged_ArrayList {
    UncheckedCast_ArrayList_Object(object)
}

pub unsafe fn GCSafeCast_AtomRegExpData(object: Tagged_Object, heap: *const Heap) -> Tagged_AtomRegExpData {
    UncheckedCast_AtomRegExpData_Object(object)
}

pub unsafe fn GCSafeCast_BigInt(object: Tagged_Object, heap: *const Heap) -> Tagged_BigInt {
    UncheckedCast_BigInt_Object(object)
}

pub unsafe fn GCSafeCast_ByteArray(object: Tagged_Object, heap: *const Heap) -> Tagged_ByteArray {
    UncheckedCast_ByteArray_Object(object)
}

pub unsafe fn GCSafeCast_BytecodeArray(object: Tagged_Object, heap: *const Heap) -> Tagged_BytecodeArray {
    UncheckedCast_BytecodeArray_Object(object)
}

pub unsafe fn GCSafeCast_BytecodeWrapper(object: Tagged_Object, heap: *const Heap) -> Tagged_BytecodeWrapper {
    UncheckedCast_BytecodeWrapper_Object(object)
}

pub unsafe fn GCSafeCast_CallSiteInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_CallSiteInfo {
    UncheckedCast_CallSiteInfo_Object(object)
}

pub unsafe fn GCSafeCast_Cell(object: Tagged_Object, heap: *const Heap) -> Tagged_Cell {
    UncheckedCast_Cell_Object(object)
}

pub unsafe fn GCSafeCast_ClosureFeedbackCellArray(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_ClosureFeedbackCellArray {
    UncheckedCast_ClosureFeedbackCellArray_Object(object)
}

pub unsafe fn GCSafeCast_Code(object: Tagged_Object, heap: *const Heap) -> Tagged_Code {
    UncheckedCast_Code_Object(object)
}

pub unsafe fn GCSafeCast_CodeWrapper(object: Tagged_Object, heap: *const Heap) -> Tagged_CodeWrapper {
    UncheckedCast_CodeWrapper_Object(object)
}

pub unsafe fn GCSafeCast_ConsString(object: Tagged_Object, heap: *const Heap) -> Tagged_ConsString {
    UncheckedCast_ConsString_Object(object)
}

pub unsafe fn GCSafeCast_Context(object: Tagged_Object, heap: *const Heap) -> Tagged_Context {
    UncheckedCast_Context_Object(object)
}

pub unsafe fn GCSafeCast_ContextCell(object: Tagged_Object, heap: *const Heap) -> Tagged_ContextCell {
    UncheckedCast_ContextCell_Object(object)
}

pub unsafe fn GCSafeCast_CoverageInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_CoverageInfo {
    UncheckedCast_CoverageInfo_Object(object)
}

pub unsafe fn GCSafeCast_CppGCManagedBase(object: Tagged_Object, heap: *const Heap) -> Tagged_CppGCManagedBase {
    UncheckedCast_CppGCManagedBase_Object(object)
}

pub unsafe fn GCSafeCast_CppHeapExternalObject(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_CppHeapExternalObject {
    UncheckedCast_CppHeapExternalObject_Object(object)
}

pub unsafe fn GCSafeCast_DataHandler(object: Tagged_Object, heap: *const Heap) -> Tagged_DataHandler {
    UncheckedCast_DataHandler_Object(object)
}

pub unsafe fn GCSafeCast_DebugInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_DebugInfo {
    UncheckedCast_DebugInfo_Object(object)
}

pub unsafe fn GCSafeCast_DescriptorArray(object: Tagged_Object, heap: *const Heap) -> Tagged_DescriptorArray {
    UncheckedCast_DescriptorArray_Object(object)
}

pub unsafe fn GCSafeCast_DoubleStringCache(object: Tagged_Object, heap: *const Heap) -> Tagged_DoubleStringCache {
    UncheckedCast_DoubleStringCache_Object(object)
}

pub unsafe fn GCSafeCast_EmbedderDataArray(object: Tagged_Object, heap: *const Heap) -> Tagged_EmbedderDataArray {
    UncheckedCast_EmbedderDataArray_Object(object)
}

pub unsafe fn GCSafeCast_EphemeronHashTable(object: Tagged_Object, heap: *const Heap) -> Tagged_EphemeronHashTable {
    UncheckedCast_EphemeronHashTable_Object(object)
}

pub unsafe fn GCSafeCast_ExternalString(object: Tagged_Object, heap: *const Heap) -> Tagged_ExternalString {
    UncheckedCast_ExternalString_Object(object)
}

pub unsafe fn GCSafeCast_FeedbackCell(object: Tagged_Object, heap: *const Heap) -> Tagged_FeedbackCell {
    UncheckedCast_FeedbackCell_Object(object)
}

pub unsafe fn GCSafeCast_FeedbackMetadata(object: Tagged_Object, heap: *const Heap) -> Tagged_FeedbackMetadata {
    UncheckedCast_FeedbackMetadata_Object(object)
}

pub unsafe fn GCSafeCast_FeedbackVector(object: Tagged_Object, heap: *const Heap) -> Tagged_FeedbackVector {
    UncheckedCast_FeedbackVector_Object(object)
}

pub unsafe fn GCSafeCast_FixedArray(object: Tagged_Object, heap: *const Heap) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_Object(object)
}

pub unsafe fn GCSafeCast_FixedDoubleArray(object: Tagged_Object, heap: *const Heap) -> Tagged_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_Object(object)
}

pub unsafe fn GCSafeCast_Foreign(object: Tagged_Object, heap: *const Heap) -> Tagged_Foreign {
    UncheckedCast_Foreign_Object(object)
}

pub unsafe fn GCSafeCast_FunctionTemplateInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_FunctionTemplateInfo {
    UncheckedCast_FunctionTemplateInfo_Object(object)
}

pub unsafe fn GCSafeCast_HashSeedWrapper(object: Tagged_Object, heap: *const Heap) -> Tagged_HashSeedWrapper {
    UncheckedCast_HashSeedWrapper_Object(object)
}

pub unsafe fn GCSafeCast_HeapNumber(object: Tagged_Object, heap: *const Heap) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_Object(object)
}

pub unsafe fn GCSafeCast_Hole(object: Tagged_Object, heap: *const Heap) -> Tagged_Hole {
    UncheckedCast_Hole_Object(object)
}

pub unsafe fn GCSafeCast_InstructionStream(object: Tagged_Object, heap: *const Heap) -> Tagged_InstructionStream {
    UncheckedCast_InstructionStream_Object(object)
}

pub unsafe fn GCSafeCast_InterceptorInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_InterceptorInfo {
    UncheckedCast_InterceptorInfo_Object(object)
}

pub unsafe fn GCSafeCast_InterpreterData(object: Tagged_Object, heap: *const Heap) -> Tagged_InterpreterData {
    UncheckedCast_InterpreterData_Object(object)
}

pub unsafe fn GCSafeCast_IrRegExpData(object: Tagged_Object, heap: *const Heap) -> Tagged_IrRegExpData {
    UncheckedCast_IrRegExpData_Object(object)
}

pub unsafe fn GCSafeCast_JSArrayBuffer(object: Tagged_Object, heap: *const Heap) -> Tagged_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_Object(object)
}

pub unsafe fn GCSafeCast_JSDataViewOrRabGsabDataView(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_JSDataViewOrRabGsabDataView {
    UncheckedCast_52b4(object)
}

pub unsafe fn GCSafeCast_JSDate(object: Tagged_Object, heap: *const Heap) -> Tagged_JSDate {
    UncheckedCast_JSDate_Object(object)
}

pub unsafe fn GCSafeCast_JSExternalObject(object: Tagged_Object, heap: *const Heap) -> Tagged_JSExternalObject {
    UncheckedCast_JSExternalObject_Object(object)
}

pub unsafe fn GCSafeCast_JSFinalizationRegistry(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_JSFinalizationRegistry {
    UncheckedCast_JSFinalizationRegistry_Object(object)
}

pub unsafe fn GCSafeCast_JSFunction(object: Tagged_Object, heap: *const Heap) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_Object(object)
}

pub unsafe fn GCSafeCast_JSGlobalProxy(object: Tagged_Object, heap: *const Heap) -> Tagged_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_Object(object)
}

pub unsafe fn GCSafeCast_JSObject(object: Tagged_Object, heap: *const Heap) -> Tagged_JSObject {
    UncheckedCast_JSObject_Object(object)
}

pub unsafe fn GCSafeCast_JSProxy(object: Tagged_Object, heap: *const Heap) -> Tagged_JSProxy {
    UncheckedCast_JSProxy_Object(object)
}

pub unsafe fn GCSafeCast_JSRegExp(object: Tagged_Object, heap: *const Heap) -> Tagged_JSRegExp {
    UncheckedCast_JSRegExp_Object(object)
}

pub unsafe fn GCSafeCast_JSTypedArray(object: Tagged_Object, heap: *const Heap) -> Tagged_JSTypedArray {
    UncheckedCast_JSTypedArray_Object(object)
}

pub unsafe fn GCSafeCast_JSWeakCollection(object: Tagged_Object, heap: *const Heap) -> Tagged_JSWeakCollection {
    UncheckedCast_JSWeakCollection_Object(object)
}

pub unsafe fn GCSafeCast_JSWeakRef(object: Tagged_Object, heap: *const Heap) -> Tagged_JSWeakRef {
    UncheckedCast_JSWeakRef_Object(object)
}

pub unsafe fn GCSafeCast_Map(object: Tagged_Object, heap: *const Heap) -> Tagged_Map {
    UncheckedCast_Map_Object(object)
}

pub unsafe fn GCSafeCast_MegaDomHandler(object: Tagged_Object, heap: *const Heap) -> Tagged_MegaDomHandler {
    UncheckedCast_MegaDomHandler_Object(object)
}

pub unsafe fn GCSafeCast_NativeContext(object: Tagged_Object, heap: *const Heap) -> Tagged_NativeContext {
    UncheckedCast_NativeContext_Object(object)
}

pub unsafe fn GCSafeCast_ObjectBoilerplateDescription(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_ObjectBoilerplateDescription {
    UncheckedCast_5c62(object)
}

pub unsafe fn GCSafeCast_Oddball(object: Tagged_Object, heap: *const Heap) -> Tagged_Oddball {
    UncheckedCast_Oddball_Object(object)
}

pub unsafe fn GCSafeCast_OnHeapBasicBlockProfilerData(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_OnHeapBasicBlockProfilerData {
    UncheckedCast_066a(object)
}

pub unsafe fn GCSafeCast_PreparseData(object: Tagged_Object, heap: *const Heap) -> Tagged_PreparseData {
    UncheckedCast_PreparseData_Object(object)
}

pub unsafe fn GCSafeCast_PropertyArray(object: Tagged_Object, heap: *const Heap) -> Tagged_PropertyArray {
    UncheckedCast_PropertyArray_Object(object)
}

pub unsafe fn GCSafeCast_PropertyCell(object: Tagged_Object, heap: *const Heap) -> Tagged_PropertyCell {
    UncheckedCast_PropertyCell_Object(object)
}

pub unsafe fn GCSafeCast_ProtectedFixedArray(object: Tagged_Object, heap: *const Heap) -> Tagged_ProtectedFixedArray {
    UncheckedCast_ProtectedFixedArray_Object(object)
}

pub unsafe fn GCSafeCast_ProtectedWeakFixedArray(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_ProtectedWeakFixedArray {
    UncheckedCast_ProtectedWeakFixedArray_Object(object)
}

pub unsafe fn GCSafeCast_PrototypeInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_PrototypeInfo {
    UncheckedCast_PrototypeInfo_Object(object)
}

pub unsafe fn GCSafeCast_PrototypeSharedClosureInfo(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_PrototypeSharedClosureInfo {
    UncheckedCast_7027(object)
}

pub unsafe fn GCSafeCast_RegExpBoilerplateDescription(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_RegExpBoilerplateDescription {
    UncheckedCast_afac(object)
}

pub unsafe fn GCSafeCast_RegExpData(object: Tagged_Object, heap: *const Heap) -> Tagged_RegExpData {
    UncheckedCast_RegExpData_Object(object)
}

pub unsafe fn GCSafeCast_RegExpDataWrapper(object: Tagged_Object, heap: *const Heap) -> Tagged_RegExpDataWrapper {
    UncheckedCast_RegExpDataWrapper_Object(object)
}

pub unsafe fn GCSafeCast_RegExpMatchInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_RegExpMatchInfo {
    UncheckedCast_RegExpMatchInfo_Object(object)
}

pub unsafe fn GCSafeCast_ScopeInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_Object(object)
}

pub unsafe fn GCSafeCast_ScriptContextTable(object: Tagged_Object, heap: *const Heap) -> Tagged_ScriptContextTable {
    UncheckedCast_ScriptContextTable_Object(object)
}

pub unsafe fn GCSafeCast_SeqOneByteString(object: Tagged_Object, heap: *const Heap) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_Object(object)
}

pub unsafe fn GCSafeCast_SeqTwoByteString(object: Tagged_Object, heap: *const Heap) -> Tagged_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_Object(object)
}

pub unsafe fn GCSafeCast_SharedFunctionInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_SharedFunctionInfo {
    UncheckedCast_SharedFunctionInfo_Object(object)
}

pub unsafe fn GCSafeCast_SharedFunctionInfoWrapper(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_SharedFunctionInfoWrapper {
    UncheckedCast_SharedFunctionInfoWrapper_Object(object)
}

pub unsafe fn GCSafeCast_SlicedString(object: Tagged_Object, heap: *const Heap) -> Tagged_SlicedString {
    UncheckedCast_SlicedString_Object(object)
}

pub unsafe fn GCSafeCast_SloppyArgumentsElements(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_SloppyArgumentsElements {
    UncheckedCast_SloppyArgumentsElements_Object(object)
}

pub unsafe fn GCSafeCast_SmallOrderedHashMap(object: Tagged_Object, heap: *const Heap) -> Tagged_SmallOrderedHashMap {
    UncheckedCast_SmallOrderedHashMap_Object(object)
}

pub unsafe fn GCSafeCast_SmallOrderedHashSet(object: Tagged_Object, heap: *const Heap) -> Tagged_SmallOrderedHashSet {
    UncheckedCast_SmallOrderedHashSet_Object(object)
}

pub unsafe fn GCSafeCast_SmallOrderedNameDictionary(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_SmallOrderedNameDictionary {
    UncheckedCast_3bad(object)
}

pub unsafe fn GCSafeCast_SortState(object: Tagged_Object, heap: *const Heap) -> Tagged_SortState {
    UncheckedCast_SortState_Object(object)
}

pub unsafe fn GCSafeCast_SourceTextModule(object: Tagged_Object, heap: *const Heap) -> Tagged_SourceTextModule {
    UncheckedCast_SourceTextModule_Object(object)
}

pub unsafe fn GCSafeCast_SwissNameDictionary(object: Tagged_Object, heap: *const Heap) -> Tagged_SwissNameDictionary {
    UncheckedCast_SwissNameDictionary_Object(object)
}

pub unsafe fn GCSafeCast_Symbol(object: Tagged_Object, heap: *const Heap) -> Tagged_Symbol {
    UncheckedCast_Symbol_Object(object)
}

pub unsafe fn GCSafeCast_SyntheticModule(object: Tagged_Object, heap: *const Heap) -> Tagged_SyntheticModule {
    UncheckedCast_SyntheticModule_Object(object)
}

pub unsafe fn GCSafeCast_ThinString(object: Tagged_Object, heap: *const Heap) -> Tagged_ThinString {
    UncheckedCast_ThinString_Object(object)
}

pub unsafe fn GCSafeCast_TransitionArray(object: Tagged_Object, heap: *const Heap) -> Tagged_TransitionArray {
    UncheckedCast_TransitionArray_Object(object)
}

pub unsafe fn GCSafeCast_TrustedByteArray(object: Tagged_Object, heap: *const Heap) -> Tagged_TrustedByteArray {
    UncheckedCast_TrustedByteArray_Object(object)
}

pub unsafe fn GCSafeCast_TrustedFixedArray(object: Tagged_Object, heap: *const Heap) -> Tagged_TrustedFixedArray {
    UncheckedCast_TrustedFixedArray_Object(object)
}

pub unsafe fn GCSafeCast_TrustedForeign(object: Tagged_Object, heap: *const Heap) -> Tagged_TrustedForeign {
    UncheckedCast_TrustedForeign_Object(object)
}

pub unsafe fn GCSafeCast_TrustedWeakFixedArray(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TrustedWeakFixedArray {
    UncheckedCast_TrustedWeakFixedArray_Object(object)
}

pub unsafe fn GCSafeCast_TurbofanBitsetType(object: Tagged_Object, heap: *const Heap) -> Tagged_TurbofanBitsetType {
    UncheckedCast_TurbofanBitsetType_Object(object)
}

pub unsafe fn GCSafeCast_TurbofanHeapConstantType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurbofanHeapConstantType {
    UncheckedCast_TurbofanHeapConstantType_Object(object)
}

pub unsafe fn GCSafeCast_TurbofanOtherNumberConstantType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurbofanOtherNumberConstantType {
    UncheckedCast_c518(object)
}

pub unsafe fn GCSafeCast_TurbofanRangeType(object: Tagged_Object, heap: *const Heap) -> Tagged_TurbofanRangeType {
    UncheckedCast_TurbofanRangeType_Object(object)
}

pub unsafe fn GCSafeCast_TurbofanUnionType(object: Tagged_Object, heap: *const Heap) -> Tagged_TurbofanUnionType {
    UncheckedCast_TurbofanUnionType_Object(object)
}

pub unsafe fn GCSafeCast_TurboshaftFloat64RangeType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurboshaftFloat64RangeType {
    UncheckedCast_3963(object)
}

pub unsafe fn GCSafeCast_TurboshaftFloat64SetType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurboshaftFloat64SetType {
    UncheckedCast_TurboshaftFloat64SetType_Object(object)
}

pub unsafe fn GCSafeCast_TurboshaftWord32RangeType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurboshaftWord32RangeType {
    UncheckedCast_TurboshaftWord32RangeType_Object(object)
}

pub unsafe fn GCSafeCast_TurboshaftWord32SetType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurboshaftWord32SetType {
    UncheckedCast_TurboshaftWord32SetType_Object(object)
}

pub unsafe fn GCSafeCast_TurboshaftWord64RangeType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurboshaftWord64RangeType {
    UncheckedCast_TurboshaftWord64RangeType_Object(object)
}

pub unsafe fn GCSafeCast_TurboshaftWord64SetType(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_TurboshaftWord64SetType {
    UncheckedCast_TurboshaftWord64SetType_Object(object)
}

pub unsafe fn GCSafeCast_UncompiledDataWithPreparseData(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_UncompiledDataWithPreparseData {
    UncheckedCast_64ad(object)
}

pub unsafe fn GCSafeCast_8931(object: Tagged_Object, heap: *const Heap) -> Tagged_466b { UncheckedCast_70cf(object) }

pub unsafe fn GCSafeCast_62f9(object: Tagged_Object, heap: *const Heap) -> Tagged_b477 { UncheckedCast_d8a9(object) }

pub unsafe fn GCSafeCast_185c(object: Tagged_Object, heap: *const Heap) -> Tagged_c912 { UncheckedCast_b2da(object) }

pub unsafe fn GCSafeCast_UninitializedHeapNumber(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_UninitializedHeapNumber {
    UncheckedCast_UninitializedHeapNumber_Object(object)
}

pub unsafe fn GCSafeCast_WasmArray(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmArray {
    UncheckedCast_WasmArray_Object(object)
}

pub unsafe fn GCSafeCast_WasmCapiFunctionData(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmCapiFunctionData {
    UncheckedCast_WasmCapiFunctionData_Object(object)
}

pub unsafe fn GCSafeCast_WasmContinuationObject(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_WasmContinuationObject {
    UncheckedCast_WasmContinuationObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmCustomMap(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmCustomMap {
    UncheckedCast_WasmCustomMap_Object(object)
}

pub unsafe fn GCSafeCast_WasmDispatchTable(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmDispatchTable {
    UncheckedCast_WasmDispatchTable_Object(object)
}

pub unsafe fn GCSafeCast_WasmDispatchTableForImports(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_WasmDispatchTableForImports {
    UncheckedCast_a183(object)
}

pub unsafe fn GCSafeCast_WasmExportedFunctionData(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_WasmExportedFunctionData {
    UncheckedCast_WasmExportedFunctionData_Object(object)
}

pub unsafe fn GCSafeCast_WasmFastApiCallData(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmFastApiCallData {
    UncheckedCast_WasmFastApiCallData_Object(object)
}

pub unsafe fn GCSafeCast_WasmFuncRef(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmFuncRef {
    UncheckedCast_WasmFuncRef_Object(object)
}

pub unsafe fn GCSafeCast_WasmGlobalObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmGlobalObject {
    UncheckedCast_WasmGlobalObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmImportData(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmImportData {
    UncheckedCast_WasmImportData_Object(object)
}

pub unsafe fn GCSafeCast_WasmInstanceObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmInternalFunction(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmInternalFunction {
    UncheckedCast_WasmInternalFunction_Object(object)
}

pub unsafe fn GCSafeCast_WasmMemoryObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmNull(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmNull {
    UncheckedCast_WasmNull_Object(object)
}

pub unsafe fn GCSafeCast_WasmResumeData(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmResumeData {
    UncheckedCast_WasmResumeData_Object(object)
}

pub unsafe fn GCSafeCast_WasmStackObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmStackObject {
    UncheckedCast_WasmStackObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmStringViewIter(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmStringViewIter {
    UncheckedCast_WasmStringViewIter_Object(object)
}

pub unsafe fn GCSafeCast_WasmStruct(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmStruct {
    UncheckedCast_WasmStruct_Object(object)
}

pub unsafe fn GCSafeCast_WasmSuspenderObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmSuspenderObject {
    UncheckedCast_WasmSuspenderObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmSuspendingObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmSuspendingObject {
    UncheckedCast_WasmSuspendingObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmTableObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmTableObject {
    UncheckedCast_WasmTableObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmTagObject(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmTagObject {
    UncheckedCast_WasmTagObject_Object(object)
}

pub unsafe fn GCSafeCast_WasmTrustedInstanceData(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_WasmTrustedInstanceData {
    UncheckedCast_WasmTrustedInstanceData_Object(object)
}

pub unsafe fn GCSafeCast_WasmTypeInfo(object: Tagged_Object, heap: *const Heap) -> Tagged_WasmTypeInfo {
    UncheckedCast_WasmTypeInfo_Object(object)
}

pub unsafe fn GCSafeCast_WeakArrayList(object: Tagged_Object, heap: *const Heap) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_Object(object)
}

pub unsafe fn GCSafeCast_WeakCell(object: Tagged_Object, heap: *const Heap) -> Tagged_WeakCell {
    UncheckedCast_WeakCell_Object(object)
}

pub unsafe fn GCSafeCast_WeakFixedArray(object: Tagged_Object, heap: *const Heap) -> Tagged_WeakFixedArray {
    UncheckedCast_WeakFixedArray_Object(object)
}

pub unsafe fn GCSafeCast_WeakHomomorphicFixedArray(
    object: Tagged_Object,
    heap: *const Heap,
) -> Tagged_WeakHomomorphicFixedArray {
    UncheckedCast_WeakHomomorphicFixedArray_Object(object)
}

// Check if a value holder is null -- used for Cast DCHECKs, so that null
// handles pass the check.
#[inline]
pub unsafe fn NullOrIs_AtomRegExpData_TrustedObject_Tagged_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_AtomRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_BytecodeArray_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_BytecodeArray_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_BytecodeArray_f935(value: Tagged_Union_Smi_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_BytecodeArray_5092(value)
}

#[inline]
pub unsafe fn NullOrIs_Code_AbstractCode(value: Tagged_AbstractCode) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Code_AbstractCode(value)
}

#[inline]
pub unsafe fn NullOrIs_Code_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Code_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_Code_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Code_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_InstructionStream_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InstructionStream_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_InternalizedString_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InternalizedString_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_InternalizedString_String_(value: Tagged_String_) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InternalizedString_String_(value)
}

#[inline]
pub unsafe fn NullOrIs_InterpreterData_2d11(value: Tagged_5761) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InterpreterData_3e3c(value)
}

#[inline]
pub unsafe fn NullOrIs_InterpreterData_7d3b(value: Tagged_Union_Smi_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InterpreterData_ad4c(value)
}

#[inline]
pub unsafe fn NullOrIs_IrRegExpData_RegExpData(value: Tagged_RegExpData) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_IrRegExpData_RegExpData(value)
}

#[inline]
pub unsafe fn NullOrIs_IrRegExpData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_IrRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_9bcb(value: Tagged_0e25) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_3496(value)
}

#[inline]
pub unsafe fn NullOrIs_JSFunction_df3e(value: Tagged_0e25) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSFunction_41ff(value)
}

#[inline]
pub unsafe fn NullOrIs_JSGeneratorObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSGeneratorObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_0e06(value: Tagged_0e25) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_6849(value)
}

#[inline]
pub unsafe fn NullOrIs_Module_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Module_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_RegExpData_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_RegExpData_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_4fb6(value: Tagged_0e25) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_7cd4(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Smi_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_SourceTextModule_2a08(value: Tagged_Union_SourceTextModule_TheHole) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_SourceTextModule_a29c(value)
}

#[inline]
pub unsafe fn NullOrIs_TrustedByteArray_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_TrustedByteArray_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_UncompiledData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_UncompiledData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_9854(value: Tagged_UncompiledData) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_68da(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Code_BytecodeArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Code_BytecodeArray_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_3bb7(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_ef64(value)
}

#[inline]
pub unsafe fn NullOrIs_WasmFuncRef_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_WasmFuncRef_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_WasmImportData_TrustedObject(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_WasmImportData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_WasmInstanceObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_WasmInstanceObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_5794(value: Tagged_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_8e48(value)
}

#[inline]
pub unsafe fn NullOrIs_AtomRegExpData_TrustedObject(value: Handle_TrustedObject) -> bool {
    value.base.is_null() || crate::src::handles::handles::Is_AtomRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_bc4c(value: Handle_SourceTextModule) -> bool { value.base.is_null() || Is_519a(value) }

#[inline]
pub unsafe fn NullOrIs_1b79(value: Handle_SourceTextModule) -> bool { value.base.is_null() || Is_5ab2(value) }

#[inline]
pub unsafe fn NullOrIs_35d4(value: Handle_338b) -> bool { value.base.is_null() || Is_f7f8(value) }

#[inline]
pub unsafe fn NullOrIs_8f83(value: Handle_Module) -> bool { value.base.is_null() || Is_51a4(value) }

#[inline]
pub unsafe fn NullOrIs_RegExpData_TrustedObject(value: Handle_TrustedObject) -> bool {
    value.base.is_null() || crate::src::handles::handles::Is_RegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Code_HeapObject(value: DirectHandle_HeapObject) -> bool {
    value.is_null() || Is_Code_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_IrRegExpData_RegExpData_DirectHandle_RegExpData(value: DirectHandle_RegExpData) -> bool {
    value.is_null() || crate::src::handles::handles::Is_IrRegExpData_RegExpData(value)
}

pub unsafe fn NullOrIs_const_MutablePage_const_BasePage(value: *const BasePage) -> bool {
    value.is_null() || Is_const_MutablePage_BasePage(value)
}

pub unsafe fn NullOrIs_LargePage_BasePage(value: *mut BasePage) -> bool {
    value.is_null() || Is_LargePage_BasePage_BasePage_ref_227(value)
}

pub unsafe fn NullOrIs_LargePage_MutablePage(value: *mut MutablePage) -> bool {
    value.is_null() || Is_LargePage_MutablePage_227(value)
}

pub unsafe fn NullOrIs_MutablePage_BasePage(value: *mut BasePage) -> bool {
    value.is_null() || Is_MutablePage_BasePage_BasePage_ref_227(value)
}

pub unsafe fn NullOrIs_NormalPage_BasePage(value: *mut BasePage) -> bool {
    value.is_null() || Is_NormalPage_BasePage_227(value)
}

pub unsafe fn NullOrIs_NormalPage_MutablePage(value: *mut MutablePage) -> bool {
    value.is_null() || Is_NormalPage_MutablePage_227(value)
}

// `TrustedCast<T>(value)` casts `value` to a tagged object of type `T`, only
// doing a debug check that `value` is a tagged object of type `T`. Down-casts
// to trusted objects are allowed for callers which already ensured their
// correctness. Null-valued holders are allowed.
//
// WARNING: This must NEVER be used on pointers loaded from untrusted/sandbox-
// accessible fields, as an attacker can tamper with them and cause release-time
// type confusion. Use SbxCast<T> or TryCast<T> instead for those cases.
#[inline]
pub unsafe fn TrustedCast_AtomRegExpData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_AtomRegExpData {
    UncheckedCast_AtomRegExpData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_AtomRegExpData_6b83(
    value: DirectHandle_RegExpData,
    loc: SourceLocation,
) -> DirectHandle_AtomRegExpData {
    UncheckedCast_AtomRegExpData_RegExpData_DirectHandle_RegExpData(value)
}

#[inline]
pub unsafe fn TrustedCast_BytecodeArray_223b(
    value: DirectHandle_ExposedTrustedObject,
    loc: SourceLocation,
) -> DirectHandle_BytecodeArray {
    UncheckedCast_BytecodeArray_0911(value)
}

#[inline]
pub unsafe fn TrustedCast_BytecodeArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_BytecodeArray {
    UncheckedCast_BytecodeArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_BytecodeArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_BytecodeArray {
    UncheckedCast_BytecodeArray_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_BytecodeArray_e273(
    value: Tagged_Union_Smi_BytecodeArray,
    loc: SourceLocation,
) -> Tagged_BytecodeArray {
    UncheckedCast_BytecodeArray_b5d2(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_ExposedTrustedObject_Tagged(
    value: Tagged_ExposedTrustedObject,
    loc: SourceLocation,
) -> Tagged_Code {
    UncheckedCast_Code_ExposedTrustedObject(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_GcSafeCode_Tagged(value: Tagged_GcSafeCode, loc: SourceLocation) -> Tagged_Code {
    UncheckedCast_Code_GcSafeCode(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_HeapObject_DirectHandle(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_Code {
    UncheckedCast_Code_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_Code {
    crate::src::handles::handles::UncheckedCast_Code_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Code {
    UncheckedCast_Code_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Code {
    UncheckedCast_Code_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_b054(value: Tagged_a326, loc: SourceLocation) -> Tagged_Code {
    UncheckedCast_Code_b767(value)
}

#[inline]
pub unsafe fn TrustedCast_Code_Union_Smi_Code_Tagged(value: Tagged_Union_Smi_Code, loc: SourceLocation) -> Tagged_Code {
    UncheckedCast_Code_Union_Smi_Code(value)
}

#[inline]
pub unsafe fn TrustedCast_DebugInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_DebugInfo {
    UncheckedCast_DebugInfo_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_DebugInfo_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_DebugInfo {
    crate::src::handles::handles::UncheckedCast_DebugInfo_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_DebugInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_DebugInfo {
    UncheckedCast_DebugInfo_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_609a(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_DeoptimizationData {
    UncheckedCast_DeoptimizationData_TrustedObject(value)
}

#[inline]
pub unsafe fn TrustedCast_07e3(
    value: Handle_TrustedByteArray,
    loc: SourceLocation,
) -> Handle_DeoptimizationFrameTranslation {
    UncheckedCast_1a12(value)
}

#[inline]
pub unsafe fn TrustedCast_69a8(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_DeoptimizationFrameTranslation {
    UncheckedCast_9278(value)
}

#[inline]
pub unsafe fn TrustedCast_7fbf(
    value: Handle_TrustedWeakFixedArray,
    loc: SourceLocation,
) -> Handle_DeoptimizationLiteralArray {
    UncheckedCast_3d88(value)
}

#[inline]
pub unsafe fn TrustedCast_9421(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_DeoptimizationLiteralArray {
    UncheckedCast_b7cb(value)
}

#[inline]
pub unsafe fn TrustedCast_dda6(value: Handle_HeapObject, loc: SourceLocation) -> Handle_ExposedTrustedObject {
    crate::src::handles::handles::UncheckedCast_ExposedTrustedObject_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_cd9e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_ExposedTrustedObject_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_fa59(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_a699(value)
}

#[inline]
pub unsafe fn TrustedCast_9c58(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_ExposedTrustedObject {
    UncheckedCast_4c34(value)
}

#[inline]
pub unsafe fn TrustedCast_c2cb(value: Handle_TrustedByteArray, loc: SourceLocation) -> Handle_3826 {
    UncheckedCast_0b01(value)
}

#[inline]
pub unsafe fn TrustedCast_83af(value: Handle_HeapObject, loc: SourceLocation) -> Handle_InstructionStream {
    crate::src::handles::handles::UncheckedCast_InstructionStream_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_d4f4(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_InstructionStream {
    UncheckedCast_InstructionStream_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_InstructionStream_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_InstructionStream {
    UncheckedCast_InstructionStream_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_InterpreterData_6810(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_InterpreterData {
    UncheckedCast_InterpreterData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_IrRegExpData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_IrRegExpData {
    UncheckedCast_IrRegExpData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_IrRegExpData_2832(
    value: DirectHandle_RegExpData,
    loc: SourceLocation,
) -> DirectHandle_IrRegExpData {
    UncheckedCast_IrRegExpData_RegExpData_DirectHandle_RegExpData(value)
}

#[inline]
pub unsafe fn TrustedCast_IrRegExpData_RegExpData_Tagged(
    value: Tagged_RegExpData,
    loc: SourceLocation,
) -> Tagged_IrRegExpData {
    UncheckedCast_IrRegExpData_RegExpData_Tagged_RegExpData(value)
}

#[inline]
pub unsafe fn TrustedCast_cd3d(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ProtectedFixedArray {
    UncheckedCast_ProtectedFixedArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_1668(value: Handle_ProtectedFixedArray, loc: SourceLocation) -> Handle_ProtectedFixedArray {
    UncheckedCast_b78e(value)
}

#[inline]
pub unsafe fn TrustedCast_142d(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_ProtectedFixedArray {
    UncheckedCast_d64d(value)
}

#[inline]
pub unsafe fn TrustedCast_5572(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ProtectedWeakFixedArray {
    UncheckedCast_1d40(value)
}

#[inline]
pub unsafe fn TrustedCast_9a47(
    value: Handle_ProtectedWeakFixedArray,
    loc: SourceLocation,
) -> Handle_ProtectedWeakFixedArray {
    UncheckedCast_cc90(value)
}

#[inline]
pub unsafe fn TrustedCast_RegExpData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_RegExpData {
    UncheckedCast_RegExpData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_RegExpData_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_RegExpData {
    UncheckedCast_RegExpData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_8b9a(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SharedFunctionInfoWrapper {
    UncheckedCast_a1df(value)
}

#[inline]
pub unsafe fn TrustedCast_f253(value: Tagged_d2ec, loc: SourceLocation) -> Tagged_SharedFunctionInfoWrapper {
    UncheckedCast_82af(value)
}

#[inline]
pub unsafe fn TrustedCast_Smi_61bf(value: Tagged_Union_Smi_TrustedObject, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedByteArray_5ae1(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_TrustedByteArray {
    UncheckedCast_TrustedByteArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedByteArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_TrustedByteArray {
    UncheckedCast_TrustedByteArray_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedByteArray_b727(
    value: Handle_TrustedByteArray,
    loc: SourceLocation,
) -> Handle_TrustedByteArray {
    UncheckedCast_TrustedByteArray_5af3(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedByteArray_903f(
    value: Tagged_Union_Smi_TrustedByteArray,
    loc: SourceLocation,
) -> Tagged_TrustedByteArray {
    UncheckedCast_TrustedByteArray_0c39(value)
}

#[inline]
pub unsafe fn TrustedCast_652b(value: Handle_3826, loc: SourceLocation) -> Handle_TrustedFixedAddressArray {
    UncheckedCast_0c8e(value)
}

#[inline]
pub unsafe fn TrustedCast_b60e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TrustedFixedArray {
    UncheckedCast_TrustedFixedArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedFixedArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_TrustedFixedArray {
    UncheckedCast_TrustedFixedArray_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_361a(value: Handle_TrustedFixedArray, loc: SourceLocation) -> Handle_TrustedFixedArray {
    UncheckedCast_650c(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedForeign_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_TrustedForeign {
    UncheckedCast_TrustedForeign_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_f4ab(value: Tagged_Object, loc: SourceLocation) -> Tagged_TrustedManaged_BackingStore {
    UncheckedCast_fe64(value)
}

#[inline]
pub unsafe fn TrustedCast_5b5f(
    value: Handle_TrustedForeign,
    loc: SourceLocation,
) -> Handle_TrustedManaged_BackingStore {
    UncheckedCast_c701(value)
}

#[inline]
pub unsafe fn TrustedCast_f93c(value: Handle_TrustedForeign, loc: SourceLocation) -> Handle_1815 {
    UncheckedCast_d2a7(value)
}

#[inline]
pub unsafe fn TrustedCast_d49e(
    value: Handle_TrustedForeign,
    loc: SourceLocation,
) -> Handle_TrustedManaged_NativeModule {
    UncheckedCast_8b20(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_8e23(value: Tagged_AbstractCode, loc: SourceLocation) -> Tagged_TrustedObject {
    UncheckedCast_TrustedObject_AbstractCode(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_TrustedObject {
    UncheckedCast_TrustedObject_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_TrustedObject {
    crate::src::handles::handles::UncheckedCast_TrustedObject_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_TrustedObject {
    UncheckedCast_TrustedObject_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_2c66(
    value: Tagged_WasmImportData,
    loc: SourceLocation,
) -> Tagged_TrustedObject {
    UncheckedCast_TrustedObject_WasmImportData(value)
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_369a(
    value: Tagged_WasmTrustedInstanceData,
    loc: SourceLocation,
) -> Tagged_TrustedObject {
    UncheckedCast_TrustedObject_0b8d(value)
}

#[inline]
pub unsafe fn TrustedCast_b97b(
    value: Handle_TrustedByteArray,
    loc: SourceLocation,
) -> Handle_TrustedPodArray_InliningPosition {
    UncheckedCast_2940(value)
}

#[inline]
pub unsafe fn TrustedCast_6351(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_TrustedPodArray_InliningPosition {
    UncheckedCast_1338(value)
}

#[inline]
pub unsafe fn TrustedCast_1974(
    value: Handle_TrustedByteArray,
    loc: SourceLocation,
) -> Handle_TrustedPodArray_WireBytesRef {
    UncheckedCast_a940(value)
}

#[inline]
pub unsafe fn TrustedCast_ffaf(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TrustedWeakFixedArray {
    UncheckedCast_TrustedWeakFixedArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_2521(
    value: Handle_TrustedWeakFixedArray,
    loc: SourceLocation,
) -> Handle_TrustedWeakFixedArray {
    UncheckedCast_0d3f(value)
}

#[inline]
pub unsafe fn TrustedCast_UncompiledData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_UncompiledData {
    UncheckedCast_UncompiledData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_UncompiledData_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_UncompiledData {
    UncheckedCast_UncompiledData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_b4a2(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_UncompiledDataWithPreparseData {
    UncheckedCast_36e7(value)
}

#[inline]
pub unsafe fn TrustedCast_d7da(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_466b {
    UncheckedCast_e72f(value)
}

#[inline]
pub unsafe fn TrustedCast_8258(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_b477 {
    UncheckedCast_35be(value)
}

#[inline]
pub unsafe fn TrustedCast_671c(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_c912 {
    UncheckedCast_741b(value)
}

#[inline]
pub unsafe fn TrustedCast_adc5(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_5761 {
    UncheckedCast_9fc2(value)
}

#[inline]
pub unsafe fn TrustedCast_0076(value: Tagged_AbstractCode, loc: SourceLocation) -> Tagged_Union_Code_BytecodeArray {
    UncheckedCast_4286(value)
}

#[inline]
pub unsafe fn TrustedCast_Union_Smi_Code_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Code {
    UncheckedCast_Union_Smi_Code_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_9b00(value: Tagged_Union_Smi_TrustedObject, loc: SourceLocation) -> Tagged_d2ec {
    UncheckedCast_ac18(value)
}

#[inline]
pub unsafe fn TrustedCast_8f64(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_TrustedByteArray {
    UncheckedCast_325a(value)
}

#[inline]
pub unsafe fn TrustedCast_846c(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_TrustedFixedArray {
    UncheckedCast_d95d(value)
}

#[inline]
pub unsafe fn TrustedCast_8714(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_TrustedObject {
    UncheckedCast_Union_Smi_TrustedObject_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_e2a8(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_UncompiledData {
    UncheckedCast_Union_Smi_UncompiledData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_4f52(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_WasmCapiFunctionData {
    UncheckedCast_a559(value)
}

#[inline]
pub unsafe fn TrustedCast_0b78(value: Tagged_Object, loc: SourceLocation) -> Tagged_1cd4 { UncheckedCast_af1d(value) }

#[inline]
pub unsafe fn TrustedCast_2958(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_WasmFunctionData {
    UncheckedCast_c75b(value)
}

#[inline]
pub unsafe fn TrustedCast_6af8(value: DirectHandle_TrustedObject, loc: SourceLocation) -> DirectHandle_acfd {
    UncheckedCast_16ae(value)
}

#[inline]
pub unsafe fn TrustedCast_0b97(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmCapiFunctionData {
    UncheckedCast_WasmCapiFunctionData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_0b64(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmCapiFunctionData {
    UncheckedCast_WasmCapiFunctionData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_2110(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmDispatchTable {
    UncheckedCast_WasmDispatchTable_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_WasmDispatchTable_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmDispatchTable {
    UncheckedCast_WasmDispatchTable_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_3233(value: Tagged_Union_Smi_TrustedObject, loc: SourceLocation) -> Tagged_WasmDispatchTable {
    UncheckedCast_7f57(value)
}

#[inline]
pub unsafe fn TrustedCast_5059(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmDispatchTableForImports {
    UncheckedCast_61b5(value)
}

#[inline]
pub unsafe fn TrustedCast_1b07(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmExportedFunctionData {
    UncheckedCast_10b2(value)
}

#[inline]
pub unsafe fn TrustedCast_2566(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmExportedFunctionData {
    UncheckedCast_WasmExportedFunctionData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_04f7(
    value: DirectHandle_WasmFunctionData,
    loc: SourceLocation,
) -> DirectHandle_WasmExportedFunctionData {
    UncheckedCast_d933(value)
}

#[inline]
pub unsafe fn TrustedCast_WasmFunctionData_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmFunctionData {
    UncheckedCast_WasmFunctionData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_WasmImportData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WasmImportData {
    UncheckedCast_WasmImportData_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_WasmImportData_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmImportData {
    UncheckedCast_WasmImportData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_WasmImportData_bf6c(
    value: Tagged_TrustedObject,
    loc: SourceLocation,
) -> Tagged_WasmImportData {
    UncheckedCast_WasmImportData_TrustedObject(value)
}

#[inline]
pub unsafe fn TrustedCast_WasmImportData_c2ed(value: Tagged_8a87, loc: SourceLocation) -> Tagged_WasmImportData {
    UncheckedCast_WasmImportData_00fb(value)
}

#[inline]
pub unsafe fn TrustedCast_7925(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmInternalFunction {
    UncheckedCast_WasmInternalFunction_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_66ff(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmInternalFunction {
    UncheckedCast_WasmInternalFunction_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_42fe(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmSuspenderObject {
    UncheckedCast_WasmSuspenderObject_HeapObject(value)
}

#[inline]
pub unsafe fn TrustedCast_eb33(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmSuspenderObject {
    UncheckedCast_WasmSuspenderObject_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_b5fc(value: Tagged_WasmSuspenderObject, loc: SourceLocation) -> Tagged_WasmSuspenderObject {
    UncheckedCast_e330(value)
}

#[inline]
pub unsafe fn TrustedCast_e47e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmTrustedInstanceData {
    UncheckedCast_5f2f(value)
}

#[inline]
pub unsafe fn TrustedCast_94da(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmTrustedInstanceData {
    UncheckedCast_WasmTrustedInstanceData_Object(value)
}

#[inline]
pub unsafe fn TrustedCast_5447(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_WasmTrustedInstanceData {
    UncheckedCast_7f16(value)
}

// `SbxCast<T>(value)` casts `value` to a tagged object of trusted type `T`,
// with a sandbox-only dynamic type check ensuring that `value` is a tagged
// object of type `T`. This is required for security when the object was
// obtained from an untrusted source AND the TPT tag is shared among multiple
// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn SbxCast_AtomRegExpData_6e95(value: Handle_TrustedObject, loc: SourceLocation) -> Handle_AtomRegExpData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_AtomRegExpData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    crate::src::handles::handles::UncheckedCast_AtomRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_AtomRegExpData_e5e5(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_AtomRegExpData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_AtomRegExpData_TrustedObject_Tagged_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_AtomRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_BytecodeArray_3dec(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_BytecodeArray {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_BytecodeArray_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_BytecodeArray_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_BytecodeArray_c460(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_BytecodeArray {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_BytecodeArray_f935(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_BytecodeArray_f6b3(value)
}

#[inline]
pub unsafe fn SbxCast_Code_TrustedObject_Tagged(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_Code {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_Code_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Code_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_71c5(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_InstructionStream {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_InstructionStream_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_InstructionStream_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_InterpreterData_4e13(value: Tagged_5761, loc: SourceLocation) -> Tagged_InterpreterData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_InterpreterData_2d11(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_InterpreterData_a81d(value)
}

#[inline]
pub unsafe fn SbxCast_InterpreterData_ba02(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_InterpreterData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_InterpreterData_7d3b(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_InterpreterData_15a6(value)
}

#[inline]
pub unsafe fn SbxCast_IrRegExpData_3298(
    value: DirectHandle_RegExpData,
    loc: SourceLocation,
) -> DirectHandle_IrRegExpData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_IrRegExpData_RegExpData_DirectHandle_RegExpData(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_IrRegExpData_RegExpData_DirectHandle_RegExpData(value)
}

#[inline]
pub unsafe fn SbxCast_IrRegExpData_RegExpData_Tagged(
    value: Tagged_RegExpData,
    loc: SourceLocation,
) -> Tagged_IrRegExpData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_IrRegExpData_RegExpData(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_IrRegExpData_RegExpData_Tagged_RegExpData(value)
}

#[inline]
pub unsafe fn SbxCast_IrRegExpData_298e(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_IrRegExpData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_IrRegExpData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_IrRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_RegExpData_TrustedObject_Handle(
    value: Handle_TrustedObject,
    loc: SourceLocation,
) -> Handle_RegExpData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_RegExpData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_RegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_TrustedByteArray_7475(
    value: Tagged_TrustedObject,
    loc: SourceLocation,
) -> Tagged_TrustedByteArray {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_TrustedByteArray_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_TrustedByteArray_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_UncompiledData_d888(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_UncompiledData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_UncompiledData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_UncompiledData_TrustedObject(value)
}

#[inline]
pub unsafe fn SbxCast_f1e5(value: Tagged_UncompiledData, loc: SourceLocation) -> Tagged_UncompiledDataWithPreparseData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_9854(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_74fe(value)
}

#[inline]
pub unsafe fn SbxCast_03dc(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_WasmExportedFunctionData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_3bb7(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_1140(value)
}

#[inline]
pub unsafe fn SbxCast_WasmImportData_c8ad(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_WasmImportData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_WasmImportData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_WasmImportData_TrustedObject(value)
}

// `OutsideSandboxCast<T>(value)` casts `value` from an untrusted static type to
// a tagged object of trusted type `T`, with a sandbox-only check that `value`
// lives outside of the sandbox followed by a dynamic type check ensuring that
// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn OutsideSandboxCast_InterpreterData_a42c(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_InterpreterData {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        OutsideSandboxCast_InterpreterData_0f6c(value.op_deref(), loc);
    }
    crate::src::handles::handles::UncheckedCast_InterpreterData_HeapObject(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_InterpreterData_0f6c(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_InterpreterData {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(OutsideSandbox(value.base.ptr()), V8_Fatal, c"OutsideSandbox(value.ptr())");
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(Is_InterpreterData_HeapObject(value), V8_Fatal, c"Is<To>(value)");
    UncheckedCast_InterpreterData_HeapObject(value)
}

#[inline]
pub unsafe fn SbxCast_const_MutablePage_const_BasePage(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_const_MutablePage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn SbxCast_LargePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut LargePage {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_LargePage_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut LargePage
}

#[inline]
pub unsafe fn SbxCast_LargePage_MutablePage(from: *mut MutablePage, loc: SourceLocation) -> *mut LargePage {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_LargePage_MutablePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut LargePage
}

#[inline]
pub unsafe fn SbxCast_MutablePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut MutablePage {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_MutablePage_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut MutablePage
}

#[inline]
pub unsafe fn SbxCast_NormalPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut NormalPage {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_NormalPage_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

#[inline]
pub unsafe fn SbxCast_NormalPage_MutablePage(from: *mut MutablePage, loc: SourceLocation) -> *mut NormalPage {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_NormalPage_MutablePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// with a always-on dynamic type check ensuring that `value` is a tagged object
// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn CheckedCast_Code_AbstractCode_Tagged(value: Tagged_AbstractCode, loc: SourceLocation) -> Tagged_Code {
    rt::check!(NullOrIs_Code_AbstractCode(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Code_AbstractCode(value)
}

#[inline]
pub unsafe fn CheckedCast_Code_HeapObject_DirectHandle(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_Code {
    rt::check!(NullOrIs_Code_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Code_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_Code_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Code {
    rt::check!(NullOrIs_Code_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Code_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_InternalizedString_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_InternalizedString {
    rt::check!(NullOrIs_InternalizedString_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_InternalizedString_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_6cb8(value: Tagged_String_, loc: SourceLocation) -> Tagged_InternalizedString {
    rt::check!(NullOrIs_InternalizedString_String_(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_InternalizedString_String_(value)
}

#[inline]
pub unsafe fn CheckedCast_383a(value: Tagged_0e25, loc: SourceLocation) -> Tagged_JSAsyncFunctionObject {
    rt::check!(NullOrIs_9bcb(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_f1fc(value)
}

#[inline]
pub unsafe fn CheckedCast_JSFunction_398e(value: Tagged_0e25, loc: SourceLocation) -> Tagged_JSFunction {
    rt::check!(NullOrIs_JSFunction_df3e(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_JSFunction_2ef7(value)
}

#[inline]
pub unsafe fn CheckedCast_JSGeneratorObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSGeneratorObject {
    rt::check!(NullOrIs_JSGeneratorObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_JSGeneratorObject_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_c651(value: Tagged_0e25, loc: SourceLocation) -> Tagged_JSGeneratorObject {
    rt::check!(NullOrIs_0e06(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_4e45(value)
}

#[inline]
pub unsafe fn CheckedCast_Module_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Module {
    rt::check!(NullOrIs_Module_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Module_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_299e(value: Handle_SourceTextModule, loc: SourceLocation) -> Handle_8116 {
    rt::check!(NullOrIs_bc4c(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_3325(value)
}

#[inline]
pub unsafe fn CheckedCast_c05c(value: Handle_SourceTextModule, loc: SourceLocation) -> Handle_338b {
    rt::check!(NullOrIs_1b79(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_0315(value)
}

#[inline]
pub unsafe fn CheckedCast_96ac(value: Handle_338b, loc: SourceLocation) -> Handle_InState_SourceTextModule_1_2 {
    rt::check!(NullOrIs_35d4(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_abd0(value)
}

#[inline]
pub unsafe fn CheckedCast_888e(value: Handle_Module, loc: SourceLocation) -> Handle_bc16 {
    rt::check!(NullOrIs_8f83(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_f697(value)
}

#[inline]
pub unsafe fn CheckedCast_RegExpData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_RegExpData {
    rt::check!(NullOrIs_RegExpData_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_RegExpData_HeapObject(value)
}

#[inline]
pub unsafe fn CheckedCast_c281(value: Tagged_0e25, loc: SourceLocation) -> Tagged_SharedFunctionInfo {
    rt::check!(NullOrIs_4fb6(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_7a88(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_SourceTextModule_518b(
    value: Tagged_Union_SourceTextModule_TheHole,
    loc: SourceLocation,
) -> Tagged_SourceTextModule {
    rt::check!(NullOrIs_SourceTextModule_2a08(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_SourceTextModule_cda7(value)
}

#[inline]
pub unsafe fn CheckedCast_b708(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Code_BytecodeArray {
    rt::check!(NullOrIs_Union_Code_BytecodeArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Union_Code_BytecodeArray_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_WasmFuncRef_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmFuncRef {
    rt::check!(NullOrIs_WasmFuncRef_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_WasmFuncRef_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_WasmImportData_a3c9(
    value: Tagged_TrustedObject,
    loc: SourceLocation,
) -> Tagged_WasmImportData {
    rt::check!(NullOrIs_WasmImportData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_WasmImportData_TrustedObject(value)
}

#[inline]
pub unsafe fn CheckedCast_WasmInstanceObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmInstanceObject {
    rt::check!(NullOrIs_WasmInstanceObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_WasmInstanceObject_Object(value)
}

#[inline]
pub unsafe fn CheckedCast_1ea2(value: Tagged_TrustedObject, loc: SourceLocation) -> Tagged_WasmTrustedInstanceData {
    rt::check!(NullOrIs_5794(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_7f16(value)
}

// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
// check that `value` is a tagged object of type `T`. Null-valued holders are
// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_AbstractCode_AbstractCode_Tagged(
    value: Tagged_AbstractCode,
    loc: SourceLocation,
) -> Tagged_AbstractCode {
    UncheckedCast_AbstractCode_AbstractCode(value)
}

#[inline]
pub unsafe fn Cast_AbstractCode_c297(value: Tagged_BytecodeArray, loc: SourceLocation) -> Tagged_AbstractCode {
    UncheckedCast_AbstractCode_BytecodeArray(value)
}

#[inline]
pub unsafe fn Cast_AbstractCode_Code_DirectHandle(
    value: DirectHandle_Code,
    loc: SourceLocation,
) -> DirectHandle_AbstractCode {
    UncheckedCast_AbstractCode_Code_DirectHandle_Code(value)
}

#[inline]
pub unsafe fn Cast_AbstractCode_Code_Handle(value: Handle_Code, loc: SourceLocation) -> Handle_AbstractCode {
    crate::src::handles::handles::UncheckedCast_AbstractCode_Code(value)
}

#[inline]
pub unsafe fn Cast_AbstractCode_Code_Tagged(value: Tagged_Code, loc: SourceLocation) -> Tagged_AbstractCode {
    UncheckedCast_AbstractCode_Code(value)
}

#[inline]
pub unsafe fn Cast_AbstractCode_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_AbstractCode {
    UncheckedCast_AbstractCode_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AbstractCode_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_AbstractCode {
    crate::src::handles::handles::UncheckedCast_AbstractCode_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessCheckInfo_b8ae(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_AccessCheckInfo {
    UncheckedCast_AccessCheckInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AccessCheckInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_AccessCheckInfo {
    UncheckedCast_AccessCheckInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessCheckInfo_6b1e(
    value: Tagged_Union_Undefined_AccessCheckInfo,
    loc: SourceLocation,
) -> Tagged_AccessCheckInfo {
    UncheckedCast_AccessCheckInfo_a117(value)
}

#[inline]
pub unsafe fn Cast_AccessorInfo_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_AccessorInfo {
    crate::src::handles::handles::UncheckedCast_AccessorInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AccessorInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_AccessorInfo {
    UncheckedCast_AccessorInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AccessorInfo_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_AccessorInfo {
    UncheckedCast_AccessorInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessorInfo_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_AccessorInfo {
    crate::src::handles::handles::UncheckedCast_AccessorInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessorInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_AccessorInfo {
    UncheckedCast_AccessorInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessorPair_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_AccessorPair {
    UncheckedCast_AccessorPair_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AccessorPair_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_AccessorPair {
    UncheckedCast_AccessorPair_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessorPair_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_AccessorPair {
    crate::src::handles::handles::UncheckedCast_AccessorPair_Object(value)
}

#[inline]
pub unsafe fn Cast_AccessorPair_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_AccessorPair {
    UncheckedCast_AccessorPair_Object(value)
}

#[inline]
pub unsafe fn Cast_755d(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_AliasedArgumentsEntry {
    UncheckedCast_AliasedArgumentsEntry_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_eade(value: Tagged_Object, loc: SourceLocation) -> Tagged_AliasedArgumentsEntry {
    UncheckedCast_AliasedArgumentsEntry_Object(value)
}

#[inline]
pub unsafe fn Cast_AllocationSite_8896(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_AllocationSite {
    UncheckedCast_AllocationSite_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AllocationSite_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_AllocationSite {
    UncheckedCast_AllocationSite_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AllocationSite_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_AllocationSite {
    crate::src::handles::handles::UncheckedCast_AllocationSite_Object(value)
}

#[inline]
pub unsafe fn Cast_AllocationSite_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_AllocationSite {
    UncheckedCast_AllocationSite_Object(value)
}

#[inline]
pub unsafe fn Cast_AllocationSite_080b(value: DirectHandle_bff9, loc: SourceLocation) -> DirectHandle_AllocationSite {
    UncheckedCast_AllocationSite_09da(value)
}

#[inline]
pub unsafe fn Cast_AllocationSite_997c(value: Tagged_211f, loc: SourceLocation) -> Tagged_AllocationSite {
    UncheckedCast_AllocationSite_a794(value)
}

#[inline]
pub unsafe fn Cast_32c9(value: Handle_HeapObject, loc: SourceLocation) -> Handle_ArrayBoilerplateDescription {
    UncheckedCast_0171(value)
}

#[inline]
pub unsafe fn Cast_068c(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ArrayBoilerplateDescription {
    UncheckedCast_9795(value)
}

#[inline]
pub unsafe fn Cast_b4f5(value: Handle_Object, loc: SourceLocation) -> Handle_ArrayBoilerplateDescription {
    UncheckedCast_6b63(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_ArrayList_Handle(value: Handle_ArrayList, loc: SourceLocation) -> Handle_ArrayList {
    UncheckedCast_ArrayList_ArrayList(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ArrayList {
    UncheckedCast_ArrayList_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_ArrayList {
    UncheckedCast_ArrayList_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_ArrayList {
    crate::src::handles::handles::UncheckedCast_ArrayList_Object(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ArrayList {
    UncheckedCast_ArrayList_Object(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_d651(value: Tagged_137b, loc: SourceLocation) -> Tagged_ArrayList {
    UncheckedCast_ArrayList_9353(value)
}

#[inline]
pub unsafe fn Cast_ArrayList_607a(value: Tagged_Union_ArrayList_Undefined, loc: SourceLocation) -> Tagged_ArrayList {
    UncheckedCast_ArrayList_b246(value)
}

#[inline]
pub unsafe fn Cast_ee4a(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_AsyncGeneratorRequest {
    UncheckedCast_AsyncGeneratorRequest_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_c845(value: Tagged_Object, loc: SourceLocation) -> Tagged_AsyncGeneratorRequest {
    UncheckedCast_AsyncGeneratorRequest_Object(value)
}

#[inline]
pub unsafe fn Cast_2f25(value: Tagged_531d, loc: SourceLocation) -> Tagged_AsyncGeneratorRequest {
    UncheckedCast_fd54(value)
}

#[inline]
pub unsafe fn Cast_AsyncResumeTask_ebbe(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_AsyncResumeTask {
    UncheckedCast_AsyncResumeTask_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_AsyncResumeTask_Microtask_Tagged(
    value: Tagged_Microtask,
    loc: SourceLocation,
) -> Tagged_AsyncResumeTask {
    UncheckedCast_AsyncResumeTask_Microtask(value)
}

#[inline]
pub unsafe fn Cast_AsyncResumeTask_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_AsyncResumeTask {
    UncheckedCast_AsyncResumeTask_Object(value)
}

#[inline]
pub unsafe fn Cast_BigInt_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_BigInt {
    UncheckedCast_BigInt_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_BigInt_MutableBigInt_Handle(value: Handle_MutableBigInt, loc: SourceLocation) -> Handle_BigInt {
    UncheckedCast_BigInt_MutableBigInt(value)
}

#[inline]
pub unsafe fn Cast_BigInt_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_BigInt {
    UncheckedCast_BigInt_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_BigInt_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_BigInt {
    crate::src::handles::handles::UncheckedCast_BigInt_Object(value)
}

#[inline]
pub unsafe fn Cast_BigInt_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_BigInt {
    UncheckedCast_BigInt_Object(value)
}

#[inline]
pub unsafe fn Cast_BigInt_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_BigInt {
    UncheckedCast_BigInt_JSAny(value)
}

#[inline]
pub unsafe fn Cast_BigInt_5bbd(value: Tagged_8d97, loc: SourceLocation) -> Tagged_BigInt {
    UncheckedCast_BigInt_d3a6(value)
}

#[inline]
pub unsafe fn Cast_Boolean_False_Handle(value: Handle_False, loc: SourceLocation) -> Handle_Boolean {
    UncheckedCast_Boolean_False(value)
}

#[inline]
pub unsafe fn Cast_Boolean_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Boolean {
    crate::src::handles::handles::UncheckedCast_Boolean_Object(value)
}

#[inline]
pub unsafe fn Cast_Boolean_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Boolean {
    UncheckedCast_Boolean_Object(value)
}

#[inline]
pub unsafe fn Cast_Boolean_True_Handle(value: Handle_True, loc: SourceLocation) -> Handle_Boolean {
    UncheckedCast_Boolean_True(value)
}

#[inline]
pub unsafe fn Cast_BreakPoint_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_BreakPoint {
    UncheckedCast_BreakPoint_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_BreakPoint_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_BreakPoint {
    UncheckedCast_BreakPoint_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_BreakPoint_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_BreakPoint {
    UncheckedCast_BreakPoint_Object(value)
}

#[inline]
pub unsafe fn Cast_BreakPoint_0da2(value: Tagged_bf90, loc: SourceLocation) -> Tagged_BreakPoint {
    UncheckedCast_BreakPoint_4dab(value)
}

#[inline]
pub unsafe fn Cast_BreakPointInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_BreakPointInfo {
    UncheckedCast_BreakPointInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_BreakPointInfo_f2d7(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_BreakPointInfo {
    UncheckedCast_BreakPointInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_BreakPointInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_BreakPointInfo {
    UncheckedCast_BreakPointInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_ByteArray_ByteArray_Handle(value: Handle_ByteArray, loc: SourceLocation) -> Handle_ByteArray {
    UncheckedCast_ByteArray_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_ByteArray_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ByteArray {
    UncheckedCast_ByteArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ByteArray_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ByteArray {
    UncheckedCast_ByteArray_Object(value)
}

#[inline]
pub unsafe fn Cast_BytecodeWrapper_b4cf(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_BytecodeWrapper {
    UncheckedCast_BytecodeWrapper_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_BytecodeWrapper_e980(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_BytecodeWrapper {
    UncheckedCast_BytecodeWrapper_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_CallSiteInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_CallSiteInfo {
    UncheckedCast_CallSiteInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_CallSiteInfo_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_CallSiteInfo {
    crate::src::handles::handles::UncheckedCast_CallSiteInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_CallSiteInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_CallSiteInfo {
    UncheckedCast_CallSiteInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_CallableTask_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_CallableTask {
    UncheckedCast_CallableTask_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_CallableTask_Microtask_Tagged(value: Tagged_Microtask, loc: SourceLocation) -> Tagged_CallableTask {
    UncheckedCast_CallableTask_Microtask(value)
}

#[inline]
pub unsafe fn Cast_CallbackTask_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_CallbackTask {
    UncheckedCast_CallbackTask_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Cell_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Cell {
    UncheckedCast_Cell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Cell_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Cell {
    UncheckedCast_Cell_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Cell_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Cell {
    crate::src::handles::handles::UncheckedCast_Cell_Object(value)
}

#[inline]
pub unsafe fn Cast_Cell_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Cell {
    UncheckedCast_Cell_Object(value)
}

#[inline]
pub unsafe fn Cast_Cell_Union_Cell_Undefined_Tagged(
    value: Tagged_Union_Cell_Undefined,
    loc: SourceLocation,
) -> Tagged_Cell {
    UncheckedCast_Cell_Union_Cell_Undefined(value)
}

#[inline]
pub unsafe fn Cast_Cell_Union_Smi_Cell_Handle(value: Handle_Union_Smi_Cell, loc: SourceLocation) -> Handle_Cell {
    UncheckedCast_Cell_Union_Smi_Cell(value)
}

#[inline]
pub unsafe fn Cast_ClassBoilerplate_973a(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ClassBoilerplate {
    UncheckedCast_ClassBoilerplate_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ClassBoilerplate_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_ClassBoilerplate {
    UncheckedCast_ClassBoilerplate_Object(value)
}

#[inline]
pub unsafe fn Cast_ClassPositions_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_ClassPositions {
    UncheckedCast_ClassPositions_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ClassPositions_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ClassPositions {
    UncheckedCast_ClassPositions_Object(value)
}

#[inline]
pub unsafe fn Cast_4524(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ClosureFeedbackCellArray {
    UncheckedCast_67ec(value)
}

#[inline]
pub unsafe fn Cast_09a7(value: Handle_Object, loc: SourceLocation) -> Handle_ClosureFeedbackCellArray {
    crate::src::handles::handles::UncheckedCast_ClosureFeedbackCellArray_Object(value)
}

#[inline]
pub unsafe fn Cast_2741(value: Tagged_69f1, loc: SourceLocation) -> Tagged_ClosureFeedbackCellArray {
    UncheckedCast_3c8c(value)
}

#[inline]
pub unsafe fn Cast_Code_Code_Tagged(value: Tagged_Code, loc: SourceLocation) -> Tagged_Code {
    UncheckedCast_Code_Code(value)
}

#[inline]
pub unsafe fn Cast_CodeWrapper_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_CodeWrapper {
    UncheckedCast_CodeWrapper_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_CodeWrapper_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_CodeWrapper {
    UncheckedCast_CodeWrapper_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_CodeWrapper_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_CodeWrapper {
    UncheckedCast_CodeWrapper_Object(value)
}

#[inline]
pub unsafe fn Cast_5a03(value: Handle_FixedArray, loc: SourceLocation) -> Handle_CompilationCacheTable {
    UncheckedCast_CompilationCacheTable_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_3b62(value: Tagged_Object, loc: SourceLocation) -> Tagged_CompilationCacheTable {
    UncheckedCast_CompilationCacheTable_Object(value)
}

#[inline]
pub unsafe fn Cast_ConsString_ConsString_Tagged(value: Tagged_ConsString, loc: SourceLocation) -> Tagged_ConsString {
    UncheckedCast_ConsString_ConsString(value)
}

#[inline]
pub unsafe fn Cast_ConsString_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ConsString {
    UncheckedCast_ConsString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ConsString_String__DirectHandle(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_ConsString {
    UncheckedCast_ConsString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_ConsString_String__Handle(value: Handle_String_, loc: SourceLocation) -> Handle_ConsString {
    crate::src::handles::handles::UncheckedCast_ConsString_String_(value)
}

#[inline]
pub unsafe fn Cast_ConsString_String__Tagged(value: Tagged_String_, loc: SourceLocation) -> Tagged_ConsString {
    UncheckedCast_ConsString_String_(value)
}

#[inline]
pub unsafe fn Cast_Context_Context_Tagged(value: Tagged_Context, loc: SourceLocation) -> Tagged_Context {
    UncheckedCast_Context_Context(value)
}

#[inline]
pub unsafe fn Cast_Context_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Context {
    UncheckedCast_Context_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Context_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_Context {
    UncheckedCast_Context_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Context_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Context {
    crate::src::handles::handles::UncheckedCast_Context_Object(value)
}

#[inline]
pub unsafe fn Cast_Context_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Context {
    UncheckedCast_Context_Object(value)
}

#[inline]
pub unsafe fn Cast_ContextCell_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_ContextCell {
    crate::src::handles::handles::UncheckedCast_ContextCell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ContextCell_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ContextCell {
    UncheckedCast_ContextCell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ContextCell_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_ContextCell {
    UncheckedCast_ContextCell_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_ContextCell_6728(value: DirectHandle_bff9, loc: SourceLocation) -> DirectHandle_ContextCell {
    UncheckedCast_ContextCell_104b(value)
}

#[inline]
pub unsafe fn Cast_ContextCell_9adf(value: Tagged_211f, loc: SourceLocation) -> Tagged_ContextCell {
    UncheckedCast_ContextCell_2f64(value)
}

#[inline]
pub unsafe fn Cast_CoverageInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_CoverageInfo {
    UncheckedCast_CoverageInfo_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_CoverageInfo_8021(
    value: Tagged_Union_CoverageInfo_Undefined,
    loc: SourceLocation,
) -> Tagged_CoverageInfo {
    UncheckedCast_CoverageInfo_6511(value)
}

#[inline]
pub unsafe fn Cast_43e9(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_Duration {
    UncheckedCast_5250(value)
}

#[inline]
pub unsafe fn Cast_db8b(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_Instant {
    UncheckedCast_871a(value)
}

#[inline]
pub unsafe fn Cast_1c1e(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_PlainDate {
    UncheckedCast_392e(value)
}

#[inline]
pub unsafe fn Cast_29e5(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_PlainDateTime {
    UncheckedCast_5106(value)
}

#[inline]
pub unsafe fn Cast_34cb(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_PlainMonthDay {
    UncheckedCast_826f(value)
}

#[inline]
pub unsafe fn Cast_d6bf(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_PlainTime {
    UncheckedCast_ec21(value)
}

#[inline]
pub unsafe fn Cast_909c(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_PlainYearMonth {
    UncheckedCast_2a13(value)
}

#[inline]
pub unsafe fn Cast_6237(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_ZonedDateTime {
    UncheckedCast_a01d(value)
}

#[inline]
pub unsafe fn Cast_36e3(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_WasmStreaming {
    UncheckedCast_4548(value)
}

#[inline]
pub unsafe fn Cast_c71f(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_CppGCManaged_WasmStreaming {
    UncheckedCast_73c1(value)
}

#[inline]
pub unsafe fn Cast_c3bd(
    value: Tagged_CppGCManagedBase,
    loc: SourceLocation,
) -> Tagged_CppGCManaged_CodeCacheForTesting {
    UncheckedCast_9557(value)
}

#[inline]
pub unsafe fn Cast_6751(value: Tagged_Object, loc: SourceLocation) -> Tagged_CppGCManaged_CodeCacheForTesting {
    UncheckedCast_0e2e(value)
}

#[inline]
pub unsafe fn Cast_9bc9(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_BackingStore {
    UncheckedCast_9f5c(value)
}

#[inline]
pub unsafe fn Cast_60b8(value: Tagged_d84f, loc: SourceLocation) -> Tagged_d84f { UncheckedCast_9c27(value) }

#[inline]
pub unsafe fn Cast_97be(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_d84f {
    UncheckedCast_760c(value)
}

#[inline]
pub unsafe fn Cast_882c(value: Tagged_99ae, loc: SourceLocation) -> Tagged_99ae { UncheckedCast_c1aa(value) }

#[inline]
pub unsafe fn Cast_1490(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_99ae {
    UncheckedCast_5107(value)
}

#[inline]
pub unsafe fn Cast_de5a(
    value: Tagged_CppGCManaged_PluralRulesInternal,
    loc: SourceLocation,
) -> Tagged_CppGCManaged_PluralRulesInternal {
    UncheckedCast_7fca(value)
}

#[inline]
pub unsafe fn Cast_070f(
    value: Tagged_CppGCManagedBase,
    loc: SourceLocation,
) -> Tagged_CppGCManaged_PluralRulesInternal {
    UncheckedCast_ed2f(value)
}

#[inline]
pub unsafe fn Cast_38eb(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_NativeModule {
    UncheckedCast_c616(value)
}

#[inline]
pub unsafe fn Cast_3c7b(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_CppGCManaged_NativeModule {
    UncheckedCast_f183(value)
}

#[inline]
pub unsafe fn Cast_245a(value: Tagged_Object, loc: SourceLocation) -> Tagged_CppGCManaged_NativeModule {
    UncheckedCast_CppGCManaged_NativeModule_Object(value)
}

#[inline]
pub unsafe fn Cast_CppGCManagedBase_6f1c(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_CppGCManagedBase {
    UncheckedCast_CppGCManagedBase_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_CppGCManagedBase_3d38(value: Tagged_ea67, loc: SourceLocation) -> Tagged_CppGCManagedBase {
    UncheckedCast_CppGCManagedBase_2768(value)
}

#[inline]
pub unsafe fn Cast_e211(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_CppHeapExternalObject {
    UncheckedCast_CppHeapExternalObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_6cdc(value: Tagged_ea67, loc: SourceLocation) -> Tagged_CppHeapExternalObject {
    UncheckedCast_3ed2(value)
}

#[inline]
pub unsafe fn Cast_DataHandler_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_DataHandler {
    UncheckedCast_DataHandler_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_7fee(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_DebugScriptScopeInfo {
    UncheckedCast_DebugScriptScopeInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_7465(value: Tagged_Object, loc: SourceLocation) -> Tagged_DebugScriptScopeInfo {
    UncheckedCast_DebugScriptScopeInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_DependentCode_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_DependentCode {
    UncheckedCast_DependentCode_Object(value)
}

#[inline]
pub unsafe fn Cast_DependentCode_365a(
    value: Tagged_ReadOnly_WeakArrayList,
    loc: SourceLocation,
) -> Tagged_DependentCode {
    UncheckedCast_DependentCode_1ff2(value)
}

#[inline]
pub unsafe fn Cast_DependentCode_2500(value: Handle_WeakArrayList, loc: SourceLocation) -> Handle_DependentCode {
    UncheckedCast_DependentCode_WeakArrayList(value)
}

#[inline]
pub unsafe fn Cast_DescriptorArray_69b7(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_DescriptorArray {
    UncheckedCast_DescriptorArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_DescriptorArray_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_DescriptorArray {
    crate::src::handles::handles::UncheckedCast_DescriptorArray_Object(value)
}

#[inline]
pub unsafe fn Cast_DescriptorArray_3c5d(
    value: Tagged_Union_DescriptorArray_WasmStruct,
    loc: SourceLocation,
) -> Tagged_DescriptorArray {
    UncheckedCast_DescriptorArray_56c0(value)
}

#[inline]
pub unsafe fn Cast_3233(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_DictionaryTemplateInfo {
    UncheckedCast_3866(value)
}

#[inline]
pub unsafe fn Cast_165a(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_DoubleStringCache {
    UncheckedCast_DoubleStringCache_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_43f1(value: Handle_HeapObject, loc: SourceLocation) -> Handle_EmbedderDataArray {
    crate::src::handles::handles::UncheckedCast_EmbedderDataArray_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_9cb8(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_EmbedderDataArray {
    UncheckedCast_EmbedderDataArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_EnumCache_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_EnumCache {
    UncheckedCast_EnumCache_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_d258(
    value: DirectHandle_EphemeronHashTable,
    loc: SourceLocation,
) -> DirectHandle_EphemeronHashTable {
    UncheckedCast_256d(value)
}

#[inline]
pub unsafe fn Cast_a5cc(value: Handle_EphemeronHashTable, loc: SourceLocation) -> Handle_EphemeronHashTable {
    UncheckedCast_3e84(value)
}

#[inline]
pub unsafe fn Cast_6cb6(value: Handle_FixedArray, loc: SourceLocation) -> Handle_EphemeronHashTable {
    UncheckedCast_EphemeronHashTable_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_605f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_EphemeronHashTable {
    UncheckedCast_EphemeronHashTable_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_EphemeronHashTable_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_EphemeronHashTable {
    crate::src::handles::handles::UncheckedCast_EphemeronHashTable_Object(value)
}

#[inline]
pub unsafe fn Cast_EphemeronHashTable_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_EphemeronHashTable {
    UncheckedCast_EphemeronHashTable_Object(value)
}

#[inline]
pub unsafe fn Cast_ErrorStackData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_ErrorStackData {
    UncheckedCast_ErrorStackData_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ErrorStackData_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_ErrorStackData {
    UncheckedCast_ErrorStackData_Object(value)
}

#[inline]
pub unsafe fn Cast_d47d(value: Tagged_BytecodeArray, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_b237(value)
}

#[inline]
pub unsafe fn Cast_ExposedTrustedObject_Code_Tagged(
    value: Tagged_Code,
    loc: SourceLocation,
) -> Tagged_ExposedTrustedObject {
    UncheckedCast_ExposedTrustedObject_Code(value)
}

#[inline]
pub unsafe fn Cast_4e8e(value: Tagged_ExposedTrustedObject, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_7abd(value)
}

#[inline]
pub unsafe fn Cast_0e66(value: Tagged_RegExpData, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_ExposedTrustedObject_RegExpData(value)
}

#[inline]
pub unsafe fn Cast_4dd3(value: Tagged_Union_Code_BytecodeArray, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_9236(value)
}

#[inline]
pub unsafe fn Cast_8ed2(value: Tagged_WasmDispatchTable, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_4b4e(value)
}

#[inline]
pub unsafe fn Cast_4a42(value: Tagged_WasmInternalFunction, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_f4ca(value)
}

#[inline]
pub unsafe fn Cast_f962(value: Tagged_WasmSuspenderObject, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_11b4(value)
}

#[inline]
pub unsafe fn Cast_4034(value: Tagged_WasmTrustedInstanceData, loc: SourceLocation) -> Tagged_ExposedTrustedObject {
    UncheckedCast_0d0b(value)
}

#[inline]
pub unsafe fn Cast_ExtendedMap_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ExtendedMap {
    UncheckedCast_ExtendedMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_c688(value: DirectHandle_ExternalString, loc: SourceLocation) -> DirectHandle_ExternalOneByteString {
    UncheckedCast_b450(value)
}

#[inline]
pub unsafe fn Cast_2259(value: Tagged_ExternalString, loc: SourceLocation) -> Tagged_ExternalOneByteString {
    UncheckedCast_48f3(value)
}

#[inline]
pub unsafe fn Cast_5651(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ExternalOneByteString {
    UncheckedCast_ExternalOneByteString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_0a4b(value: Tagged_Object, loc: SourceLocation) -> Tagged_ExternalOneByteString {
    UncheckedCast_ExternalOneByteString_Object(value)
}

#[inline]
pub unsafe fn Cast_5bac(value: Tagged_String_, loc: SourceLocation) -> Tagged_ExternalOneByteString {
    UncheckedCast_ExternalOneByteString_String_(value)
}

#[inline]
pub unsafe fn Cast_ExternalString_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_ExternalString {
    crate::src::handles::handles::UncheckedCast_ExternalString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ExternalString_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_ExternalString {
    UncheckedCast_ExternalString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ExternalString_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ExternalString {
    UncheckedCast_ExternalString_Object(value)
}

#[inline]
pub unsafe fn Cast_ExternalString_String__Tagged(value: Tagged_String_, loc: SourceLocation) -> Tagged_ExternalString {
    UncheckedCast_ExternalString_String_(value)
}

#[inline]
pub unsafe fn Cast_ExternalString_d26d(value: Tagged_ea67, loc: SourceLocation) -> Tagged_ExternalString {
    UncheckedCast_ExternalString_1978(value)
}

#[inline]
pub unsafe fn Cast_582b(value: DirectHandle_ExternalString, loc: SourceLocation) -> DirectHandle_ExternalTwoByteString {
    UncheckedCast_f5c7(value)
}

#[inline]
pub unsafe fn Cast_de33(value: Tagged_ExternalString, loc: SourceLocation) -> Tagged_ExternalTwoByteString {
    UncheckedCast_27d9(value)
}

#[inline]
pub unsafe fn Cast_b925(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ExternalTwoByteString {
    UncheckedCast_ExternalTwoByteString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_938b(value: Tagged_Object, loc: SourceLocation) -> Tagged_ExternalTwoByteString {
    UncheckedCast_ExternalTwoByteString_Object(value)
}

#[inline]
pub unsafe fn Cast_a7d1(value: Tagged_String_, loc: SourceLocation) -> Tagged_ExternalTwoByteString {
    UncheckedCast_ExternalTwoByteString_String_(value)
}

#[inline]
pub unsafe fn Cast_False_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_False {
    crate::src::handles::handles::UncheckedCast_False_Object(value)
}

#[inline]
pub unsafe fn Cast_FeedbackCell_FeedbackCell_Tagged(
    value: Tagged_FeedbackCell,
    loc: SourceLocation,
) -> Tagged_FeedbackCell {
    UncheckedCast_FeedbackCell_FeedbackCell(value)
}

#[inline]
pub unsafe fn Cast_FeedbackCell_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_FeedbackCell {
    crate::src::handles::handles::UncheckedCast_FeedbackCell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FeedbackCell_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_FeedbackCell {
    UncheckedCast_FeedbackCell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FeedbackCell_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_FeedbackCell {
    crate::src::handles::handles::UncheckedCast_FeedbackCell_Object(value)
}

#[inline]
pub unsafe fn Cast_FeedbackMetadata_5a7b(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FeedbackMetadata {
    UncheckedCast_FeedbackMetadata_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FeedbackMetadata_ea0c(value: Tagged_487e, loc: SourceLocation) -> Tagged_FeedbackMetadata {
    UncheckedCast_FeedbackMetadata_e393(value)
}

#[inline]
pub unsafe fn Cast_FeedbackVector_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_FeedbackVector {
    crate::src::handles::handles::UncheckedCast_FeedbackVector_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FeedbackVector_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_FeedbackVector {
    UncheckedCast_FeedbackVector_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FeedbackVector_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_FeedbackVector {
    crate::src::handles::handles::UncheckedCast_FeedbackVector_Object(value)
}

#[inline]
pub unsafe fn Cast_FeedbackVector_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_FeedbackVector {
    UncheckedCast_FeedbackVector_Object(value)
}

#[inline]
pub unsafe fn Cast_FeedbackVector_3d22(value: Tagged_69f1, loc: SourceLocation) -> Tagged_FeedbackVector {
    UncheckedCast_FeedbackVector_eaf3(value)
}

#[inline]
pub unsafe fn Cast_FieldType_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FieldType {
    UncheckedCast_FieldType_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FieldType_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_FieldType {
    UncheckedCast_FieldType_Object(value)
}

#[inline]
pub unsafe fn Cast_FieldType_MaybeObject_Tagged(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_FieldType {
    UncheckedCast_FieldType_MaybeObject(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_FixedArray_Handle(value: Handle_FixedArray, loc: SourceLocation) -> Handle_FixedArray {
    crate::src::handles::handles::UncheckedCast_FixedArray_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_FixedArray_Tagged(value: Tagged_FixedArray, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_ec10(value: DirectHandle_FixedArrayBase, loc: SourceLocation) -> DirectHandle_FixedArray {
    UncheckedCast_FixedArray_FixedArrayBase_DirectHandle_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_FixedArrayBase_Handle(
    value: Handle_FixedArrayBase,
    loc: SourceLocation,
) -> Handle_FixedArray {
    crate::src::handles::handles::UncheckedCast_FixedArray_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_FixedArrayBase_Tagged(
    value: Tagged_FixedArrayBase,
    loc: SourceLocation,
) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_FixedArray {
    UncheckedCast_FixedArray_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_FixedArray {
    crate::src::handles::handles::UncheckedCast_FixedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_OrderedHashSet_Handle(
    value: Handle_OrderedHashSet,
    loc: SourceLocation,
) -> Handle_FixedArray {
    UncheckedCast_FixedArray_OrderedHashSet(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_383f(value: Tagged_d38a, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_baa1(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_12d2(value: Tagged_bf90, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_b945(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_fe1c(value: Tagged_803d, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_94fa(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_c33d(value: Tagged_e64c, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_f6a3(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_93b9(value: Handle_7954, loc: SourceLocation) -> Handle_FixedArray {
    UncheckedCast_FixedArray_5872(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_531f(value: Tagged_4e56, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_a675(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_7e3f(
    value: Tagged_Union_Smi_FixedArray_Undefined,
    loc: SourceLocation,
) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_bf27(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_a0ff(
    value: DirectHandle_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> DirectHandle_FixedArray {
    UncheckedCast_FixedArray_Union_Smi_FixedArray_DirectHandle_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_d312(value: Tagged_Union_Smi_FixedArray, loc: SourceLocation) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_Union_Smi_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_FixedArray_5c84(value: Handle_Union_Undefined_FixedArray, loc: SourceLocation) -> Handle_FixedArray {
    UncheckedCast_FixedArray_6220(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_FixedArray_Handle(
    value: Handle_FixedArray,
    loc: SourceLocation,
) -> Handle_FixedArrayBase {
    UncheckedCast_FixedArrayBase_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_4d02(value: Handle_FixedArrayBase, loc: SourceLocation) -> Handle_FixedArrayBase {
    UncheckedCast_FixedArrayBase_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_21e7(value: Tagged_GlobalDictionary, loc: SourceLocation) -> Tagged_FixedArrayBase {
    UncheckedCast_FixedArrayBase_GlobalDictionary(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_FixedArrayBase {
    UncheckedCast_FixedArrayBase_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_da83(
    value: DirectHandle_NumberDictionary,
    loc: SourceLocation,
) -> DirectHandle_FixedArrayBase {
    UncheckedCast_FixedArrayBase_NumberDictionary_DirectHandle_NumberDictionary(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_FixedArrayBase {
    crate::src::handles::handles::UncheckedCast_FixedArrayBase_Object(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_0e77(value: Tagged_2a73, loc: SourceLocation) -> Tagged_FixedArrayBase {
    UncheckedCast_FixedArrayBase_9eb3(value)
}

#[inline]
pub unsafe fn Cast_FixedArrayBase_1cc4(value: Tagged_a5ac, loc: SourceLocation) -> Tagged_FixedArrayBase {
    UncheckedCast_FixedArrayBase_5b53(value)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_f578(
    value: DirectHandle_FixedArrayBase,
    loc: SourceLocation,
) -> DirectHandle_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_FixedArrayBase_DirectHandle_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_19de(value: Handle_FixedArrayBase, loc: SourceLocation) -> Handle_FixedDoubleArray {
    crate::src::handles::handles::UncheckedCast_FixedDoubleArray_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_e8c4(value: Tagged_FixedArrayBase, loc: SourceLocation) -> Tagged_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_50ac(
    value: Handle_FixedDoubleArray,
    loc: SourceLocation,
) -> Handle_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_0866(value)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_3b88(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_00e1(
    value: Tagged_Union_Undefined_FixedDoubleArray,
    loc: SourceLocation,
) -> Tagged_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_31b6(value)
}

#[inline]
pub unsafe fn Cast_FixedInt32Array_ByteArray_Handle(
    value: Handle_ByteArray,
    loc: SourceLocation,
) -> Handle_FixedInt32Array {
    crate::src::handles::handles::UncheckedCast_FixedInt32Array_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_FixedInt32Array_ByteArray_Tagged(
    value: Tagged_ByteArray,
    loc: SourceLocation,
) -> Tagged_FixedInt32Array {
    UncheckedCast_FixedInt32Array_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_FixedUInt32Array_7341(value: Handle_ByteArray, loc: SourceLocation) -> Handle_FixedUInt32Array {
    crate::src::handles::handles::UncheckedCast_FixedUInt32Array_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_FixedUInt32Array_99f5(value: Tagged_ByteArray, loc: SourceLocation) -> Tagged_FixedUInt32Array {
    UncheckedCast_FixedUInt32Array_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_FixedUInt16Array_2569(value: Handle_ByteArray, loc: SourceLocation) -> Handle_FixedUInt16Array {
    UncheckedCast_FixedUInt16Array_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_FixedUInt16Array_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_FixedUInt16Array {
    UncheckedCast_FixedUInt16Array_Object(value)
}

#[inline]
pub unsafe fn Cast_8cdd(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ForInEnumeratorHolder {
    UncheckedCast_ForInEnumeratorHolder_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Foreign_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Foreign {
    UncheckedCast_Foreign_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Foreign_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Foreign {
    UncheckedCast_Foreign_Object(value)
}

#[inline]
pub unsafe fn Cast_FreeSpace_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FreeSpace {
    UncheckedCast_FreeSpace_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_5928(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FreshlyAllocatedBigInt {
    UncheckedCast_a884(value)
}

#[inline]
pub unsafe fn Cast_288c(value: Handle_HeapObject, loc: SourceLocation) -> Handle_FunctionTemplateInfo {
    crate::src::handles::handles::UncheckedCast_FunctionTemplateInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_26ba(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FunctionTemplateInfo {
    UncheckedCast_FunctionTemplateInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_fe82(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_FunctionTemplateInfo {
    UncheckedCast_FunctionTemplateInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_0d39(value: Handle_Object, loc: SourceLocation) -> Handle_FunctionTemplateInfo {
    crate::src::handles::handles::UncheckedCast_FunctionTemplateInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_0593(value: Tagged_Object, loc: SourceLocation) -> Tagged_FunctionTemplateInfo {
    UncheckedCast_FunctionTemplateInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_7bc5(value: Tagged_24bc, loc: SourceLocation) -> Tagged_FunctionTemplateInfo {
    UncheckedCast_904d(value)
}

#[inline]
pub unsafe fn Cast_3ea9(value: Tagged_cc7d, loc: SourceLocation) -> Tagged_FunctionTemplateInfo {
    UncheckedCast_f7ad(value)
}

#[inline]
pub unsafe fn Cast_11b0(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_FunctionTemplateRareData {
    UncheckedCast_3ada(value)
}

#[inline]
pub unsafe fn Cast_GcSafeCode_Code_Tagged(value: Tagged_Code, loc: SourceLocation) -> Tagged_GcSafeCode {
    UncheckedCast_GcSafeCode_Code(value)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_859c(value: Tagged_99a5, loc: SourceLocation) -> Tagged_GlobalDictionary {
    UncheckedCast_GlobalDictionary_6e46(value)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_528d(value: Handle_FixedArray, loc: SourceLocation) -> Handle_GlobalDictionary {
    UncheckedCast_GlobalDictionary_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_5f84(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_GlobalDictionary {
    UncheckedCast_GlobalDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_d454(value: Tagged_1f9b, loc: SourceLocation) -> Tagged_GlobalDictionary {
    UncheckedCast_GlobalDictionary_777a(value)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_c581(value: Tagged_3308, loc: SourceLocation) -> Tagged_GlobalDictionary {
    UncheckedCast_GlobalDictionary_06cc(value)
}

#[inline]
pub unsafe fn Cast_HashSeedWrapper_4279(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_HashSeedWrapper {
    UncheckedCast_HashSeedWrapper_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_HeapNumber {
    UncheckedCast_HeapNumber_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_Object(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_b604(value: Tagged_e6f4, loc: SourceLocation) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_d0e8(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_05a1(value: Tagged_d16a, loc: SourceLocation) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_2095(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_HeapNumber {
    crate::src::handles::handles::UncheckedCast_HeapNumber_JSAny(value)
}

#[inline]
pub unsafe fn Cast_HeapNumber_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_JSAny(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Boolean_Handle(value: Handle_Boolean, loc: SourceLocation) -> Handle_HeapObject {
    UncheckedCast_HeapObject_Boolean(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Code_DirectHandle(
    value: DirectHandle_Code,
    loc: SourceLocation,
) -> DirectHandle_HeapObject {
    UncheckedCast_HeapObject_Code_DirectHandle_Code(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Context_Tagged(value: Tagged_Context, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_Context(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_0e77(value: Tagged_EphemeronHashTable, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_EphemeronHashTable(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_FixedArray_Tagged(value: Tagged_FixedArray, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_97f0(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_HeapObject {
    UncheckedCast_HeapObject_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_HeapObject {
    crate::src::handles::handles::UncheckedCast_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_e80c(value: Tagged_InstructionStream, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_InstructionStream(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_9e7f(value: Tagged_JSFinalizationRegistry, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_9847(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_JSGlobalProxy_Tagged(
    value: Tagged_JSGlobalProxy,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_JSGlobalProxy(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_1098(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_HeapObject {
    UncheckedCast_HeapObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Map_Tagged(value: Tagged_Map, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_Map(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_NativeContext_Tagged(
    value: Tagged_NativeContext,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_NativeContext(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_HeapObject {
    UncheckedCast_HeapObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_HeapObject {
    crate::src::handles::handles::UncheckedCast_HeapObject_Object(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_Object(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_RegExpData_Tagged(value: Tagged_RegExpData, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_RegExpData(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Undefined_Handle(value: Handle_Undefined, loc: SourceLocation) -> Handle_HeapObject {
    UncheckedCast_HeapObject_Undefined(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_JSPrototype_Tagged(value: Tagged_JSPrototype, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_HeapObject {
    UncheckedCast_HeapObject_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_HeapObject {
    crate::src::handles::handles::UncheckedCast_HeapObject_JSAny(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_JSAny(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_MaybeObject_Tagged(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_MaybeObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_43a7(value: Tagged_1f9b, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_ea72(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_218a(value: Tagged_af7b, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_2c08(value)
}

#[inline]
pub unsafe fn Cast_Hole_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Hole {
    UncheckedCast_Hole_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_74f1(value: Handle_HeapObject, loc: SourceLocation) -> Handle_InterceptorInfo {
    crate::src::handles::handles::UncheckedCast_InterceptorInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_77c6(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_InterceptorInfo {
    UncheckedCast_InterceptorInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_8fde(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_InterceptorInfo {
    UncheckedCast_InterceptorInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_InterceptorInfo {
    crate::src::handles::handles::UncheckedCast_InterceptorInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_InterceptorInfo {
    UncheckedCast_InterceptorInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_39bd(value: Tagged_a613, loc: SourceLocation) -> Tagged_InterceptorInfo {
    UncheckedCast_InterceptorInfo_a5ca(value)
}

#[inline]
pub unsafe fn Cast_InterceptorInfo_b0f1(
    value: Tagged_Union_Undefined_InterceptorInfo,
    loc: SourceLocation,
) -> Tagged_InterceptorInfo {
    UncheckedCast_InterceptorInfo_5553(value)
}

#[inline]
pub unsafe fn Cast_9977(value: Tagged_ExternalOneByteString, loc: SourceLocation) -> Tagged_InternalizedString {
    UncheckedCast_8690(value)
}

#[inline]
pub unsafe fn Cast_c0f2(value: Tagged_ExternalTwoByteString, loc: SourceLocation) -> Tagged_InternalizedString {
    UncheckedCast_626f(value)
}

#[inline]
pub unsafe fn Cast_f369(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_InternalizedString {
    UncheckedCast_InternalizedString_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_5df1(value: Handle_HeapObject, loc: SourceLocation) -> Handle_InternalizedString {
    UncheckedCast_InternalizedString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_InternalizedString_Name_Tagged(
    value: Tagged_Name,
    loc: SourceLocation,
) -> Tagged_InternalizedString {
    UncheckedCast_InternalizedString_Name(value)
}

#[inline]
pub unsafe fn Cast_InternalizedString_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_InternalizedString {
    UncheckedCast_InternalizedString_Object(value)
}

#[inline]
pub unsafe fn Cast_fa2f(value: DirectHandle_SeqOneByteString, loc: SourceLocation) -> DirectHandle_InternalizedString {
    UncheckedCast_7895(value)
}

#[inline]
pub unsafe fn Cast_c1f3(value: Handle_SeqOneByteString, loc: SourceLocation) -> Handle_InternalizedString {
    UncheckedCast_68af(value)
}

#[inline]
pub unsafe fn Cast_75e0(value: DirectHandle_SeqTwoByteString, loc: SourceLocation) -> DirectHandle_InternalizedString {
    UncheckedCast_41cc(value)
}

#[inline]
pub unsafe fn Cast_ed87(value: Handle_SeqTwoByteString, loc: SourceLocation) -> Handle_InternalizedString {
    UncheckedCast_195d(value)
}

#[inline]
pub unsafe fn Cast_600e(value: DirectHandle_String_, loc: SourceLocation) -> DirectHandle_InternalizedString {
    UncheckedCast_InternalizedString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_6014(value: Handle_String_, loc: SourceLocation) -> Handle_InternalizedString {
    crate::src::handles::handles::UncheckedCast_InternalizedString_String_(value)
}

#[inline]
pub unsafe fn Cast_9938(value: DirectHandle_30d8, loc: SourceLocation) -> DirectHandle_InternalizedString {
    UncheckedCast_f713(value)
}

#[inline]
pub unsafe fn Cast_8210(value: Tagged_a697, loc: SourceLocation) -> Tagged_InternalizedString {
    UncheckedCast_760d(value)
}

#[inline]
pub unsafe fn Cast_JSArray_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSArray_Tagged(value: Tagged_JSArray, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_JSArray(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSObject_DirectHandle(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSArray {
    UncheckedCast_JSArray_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSArray {
    crate::src::handles::handles::UncheckedCast_JSArray_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSArray {
    UncheckedCast_JSArray_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSArray_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSArray {
    UncheckedCast_JSArray_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArray_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSArray {
    crate::src::handles::handles::UncheckedCast_JSArray_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArray_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArray_e928(value: DirectHandle_JSObjectOrUndefined, loc: SourceLocation) -> DirectHandle_JSArray {
    UncheckedCast_JSArray_JSObjectOrUndefined_DirectHandle_JSObjectOrUndefined(value)
}

#[inline]
pub unsafe fn Cast_JSArray_4baf(value: Tagged_a5ac, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_e4e9(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSAny_DirectHandle(value: DirectHandle_JSAny, loc: SourceLocation) -> DirectHandle_JSArray {
    UncheckedCast_JSArray_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSArray {
    crate::src::handles::handles::UncheckedCast_JSArray_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSArray_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_JSArray {
    UncheckedCast_JSArray_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_6400(value: Tagged_JSArrayBuffer, loc: SourceLocation) -> Tagged_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_JSArrayBuffer(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_07a1(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_a9d4(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_JSReceiver_Tagged(
    value: Tagged_JSReceiver,
    loc: SourceLocation,
) -> Tagged_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_06f5(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSArrayBuffer {
    crate::src::handles::handles::UncheckedCast_JSArrayBuffer_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_f5ef(
    value: Tagged_Union_JSArrayBuffer_Undefined,
    loc: SourceLocation,
) -> Tagged_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_37c2(value)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSArrayBuffer {
    UncheckedCast_JSArrayBuffer_JSAny(value)
}

#[inline]
pub unsafe fn Cast_b98b(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSArrayBufferView {
    UncheckedCast_JSArrayBufferView_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ff84(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSArrayBufferView {
    crate::src::handles::handles::UncheckedCast_JSArrayBufferView_JSObject(value)
}

#[inline]
pub unsafe fn Cast_1058(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSArrayBufferView {
    UncheckedCast_JSArrayBufferView_JSObject(value)
}

#[inline]
pub unsafe fn Cast_8d4c(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSArrayBufferView {
    UncheckedCast_JSArrayBufferView_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_d2da(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSArrayBufferView {
    UncheckedCast_JSArrayBufferView_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSArrayIterator_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSArrayIterator {
    UncheckedCast_JSArrayIterator_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSArrayIterator_af93(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSArrayIterator {
    UncheckedCast_JSArrayIterator_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_2f62(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSAsyncDisposableStack {
    UncheckedCast_JSAsyncDisposableStack_JSObject(value)
}

#[inline]
pub unsafe fn Cast_4d34(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSAsyncDisposableStack {
    UncheckedCast_JSAsyncDisposableStack_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_8d50(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSAsyncDisposableStack {
    UncheckedCast_JSAsyncDisposableStack_JSAny(value)
}

#[inline]
pub unsafe fn Cast_0e12(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSAsyncFromSyncIterator {
    UncheckedCast_JSAsyncFromSyncIterator_JSObject(value)
}

#[inline]
pub unsafe fn Cast_cc4e(value: Handle_JSGeneratorObject, loc: SourceLocation) -> Handle_JSAsyncFunctionObject {
    UncheckedCast_8601(value)
}

#[inline]
pub unsafe fn Cast_3da2(value: Tagged_JSGeneratorObject, loc: SourceLocation) -> Tagged_JSAsyncFunctionObject {
    UncheckedCast_4ef3(value)
}

#[inline]
pub unsafe fn Cast_23c6(value: Handle_JSGeneratorObject, loc: SourceLocation) -> Handle_JSAsyncGeneratorObject {
    UncheckedCast_b6ff(value)
}

#[inline]
pub unsafe fn Cast_3497(value: Tagged_JSGeneratorObject, loc: SourceLocation) -> Tagged_JSAsyncGeneratorObject {
    UncheckedCast_940a(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_0737(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSBoundFunction {
    UncheckedCast_JSBoundFunction_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSBoundFunction {
    crate::src::handles::handles::UncheckedCast_JSBoundFunction_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_JSObject_Tagged(
    value: Tagged_JSObject,
    loc: SourceLocation,
) -> Tagged_JSBoundFunction {
    UncheckedCast_JSBoundFunction_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_be18(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSBoundFunction {
    UncheckedCast_JSBoundFunction_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_1e8e(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_JSBoundFunction {
    crate::src::handles::handles::UncheckedCast_JSBoundFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_0686(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSBoundFunction {
    UncheckedCast_JSBoundFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_094a(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSBoundFunction {
    UncheckedCast_JSBoundFunction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSBoundFunction {
    UncheckedCast_JSBoundFunction_Object(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_05be(value: Tagged_JSCallable, loc: SourceLocation) -> Tagged_JSBoundFunction {
    UncheckedCast_JSBoundFunction_JSCallable(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_21cb(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_JSBoundFunction {
    UncheckedCast_JSBoundFunction_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSCollator_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSCollator {
    UncheckedCast_JSCollator_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSCollator_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSCollator {
    UncheckedCast_JSCollator_Object(value)
}

#[inline]
pub unsafe fn Cast_JSCollator_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSCollator {
    UncheckedCast_JSCollator_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSCollection_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSCollection {
    UncheckedCast_JSCollection_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSDataView_6bf6(value: Tagged_JSArrayBufferView, loc: SourceLocation) -> Tagged_JSDataView {
    UncheckedCast_JSDataView_JSArrayBufferView(value)
}

#[inline]
pub unsafe fn Cast_JSDataView_3b37(
    value: Handle_JSDataViewOrRabGsabDataView,
    loc: SourceLocation,
) -> Handle_JSDataView {
    UncheckedCast_JSDataView_15d3(value)
}

#[inline]
pub unsafe fn Cast_0eb9(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSDataViewOrRabGsabDataView {
    UncheckedCast_6d63(value)
}

#[inline]
pub unsafe fn Cast_e832(value: Handle_JSArrayBufferView, loc: SourceLocation) -> Handle_JSDataViewOrRabGsabDataView {
    UncheckedCast_5839(value)
}

#[inline]
pub unsafe fn Cast_9ea9(value: Tagged_JSArrayBufferView, loc: SourceLocation) -> Tagged_JSDataViewOrRabGsabDataView {
    UncheckedCast_162a(value)
}

#[inline]
pub unsafe fn Cast_df83(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSDataViewOrRabGsabDataView {
    UncheckedCast_c829(value)
}

#[inline]
pub unsafe fn Cast_1c5c(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSDataViewOrRabGsabDataView {
    UncheckedCast_8899(value)
}

#[inline]
pub unsafe fn Cast_JSDate_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSDate {
    UncheckedCast_JSDate_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSDate_JSObject_MaybeHandle(value: MaybeHandle_JSObject, loc: SourceLocation) -> MaybeHandle_JSDate {
    UncheckedCast_JSDate_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSDate_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSDate {
    UncheckedCast_JSDate_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSDate_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSDate {
    UncheckedCast_JSDate_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSDate_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSDate {
    UncheckedCast_JSDate_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSDate_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSDate {
    UncheckedCast_JSDate_Object(value)
}

#[inline]
pub unsafe fn Cast_JSDate_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSDate {
    UncheckedCast_JSDate_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSDateTimeFormat_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSDateTimeFormat {
    UncheckedCast_JSDateTimeFormat_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSDateTimeFormat_2f6a(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSDateTimeFormat {
    UncheckedCast_JSDateTimeFormat_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSDateTimeFormat_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSDateTimeFormat {
    UncheckedCast_JSDateTimeFormat_Object(value)
}

#[inline]
pub unsafe fn Cast_JSDateTimeFormat_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSDateTimeFormat {
    UncheckedCast_JSDateTimeFormat_JSAny(value)
}

#[inline]
pub unsafe fn Cast_21d6(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSDeferredModuleNamespace {
    UncheckedCast_46c0(value)
}

#[inline]
pub unsafe fn Cast_0509(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSDeferredModuleNamespace {
    UncheckedCast_602a(value)
}

#[inline]
pub unsafe fn Cast_9359(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSDeferredModuleNamespace {
    UncheckedCast_cc47(value)
}

#[inline]
pub unsafe fn Cast_2f53(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSDeferredModuleNamespace {
    UncheckedCast_JSDeferredModuleNamespace_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSDisplayNames_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSDisplayNames {
    UncheckedCast_JSDisplayNames_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSDisplayNames_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSDisplayNames {
    UncheckedCast_JSDisplayNames_JSAny(value)
}

#[inline]
pub unsafe fn Cast_9390(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSDisposableStackBase {
    UncheckedCast_JSDisposableStackBase_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_027d(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSDisposableStackBase {
    UncheckedCast_JSDisposableStackBase_JSObject(value)
}

#[inline]
pub unsafe fn Cast_f1f1(value: Handle_Object, loc: SourceLocation) -> Handle_JSDisposableStackBase {
    crate::src::handles::handles::UncheckedCast_JSDisposableStackBase_Object(value)
}

#[inline]
pub unsafe fn Cast_2f38(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSDisposableStackBase {
    UncheckedCast_JSDisposableStackBase_Object(value)
}

#[inline]
pub unsafe fn Cast_JSDurationFormat_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSDurationFormat {
    UncheckedCast_JSDurationFormat_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSDurationFormat_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSDurationFormat {
    UncheckedCast_JSDurationFormat_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSExternalObject_d129(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSExternalObject {
    UncheckedCast_JSExternalObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSExternalObject_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSExternalObject {
    UncheckedCast_JSExternalObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSExternalObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSExternalObject {
    UncheckedCast_JSExternalObject_Object(value)
}

#[inline]
pub unsafe fn Cast_fb92(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSFinalizationRegistry {
    UncheckedCast_2981(value)
}

#[inline]
pub unsafe fn Cast_ecb3(value: Tagged_JSFinalizationRegistry, loc: SourceLocation) -> Tagged_JSFinalizationRegistry {
    UncheckedCast_0693(value)
}

#[inline]
pub unsafe fn Cast_a60a(value: Handle_Object, loc: SourceLocation) -> Handle_JSFinalizationRegistry {
    crate::src::handles::handles::UncheckedCast_JSFinalizationRegistry_Object(value)
}

#[inline]
pub unsafe fn Cast_e611(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSFinalizationRegistry {
    UncheckedCast_JSFinalizationRegistry_Object(value)
}

#[inline]
pub unsafe fn Cast_3f1e(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSFinalizationRegistry {
    UncheckedCast_JSFinalizationRegistry_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_af38(value: DirectHandle_JSFunction, loc: SourceLocation) -> DirectHandle_JSFunction {
    UncheckedCast_JSFunction_JSFunction_DirectHandle_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSFunction_Tagged(value: Tagged_JSFunction, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSObject_DirectHandle(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSFunction {
    UncheckedCast_JSFunction_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSFunction {
    crate::src::handles::handles::UncheckedCast_JSFunction_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_d281(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSFunction {
    UncheckedCast_JSFunction_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSReceiver_Handle(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_JSFunction {
    crate::src::handles::handles::UncheckedCast_JSFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSFunction {
    UncheckedCast_JSFunction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSFunction {
    crate::src::handles::handles::UncheckedCast_JSFunction_Object(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_Object(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_5224(value: Tagged_2e84, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_899e(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSCallable_Tagged(value: Tagged_JSCallable, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_JSCallable(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_f550(value: Tagged_Union_JSFunction_Smi, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_Union_JSFunction_Smi(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_2be9(value: Tagged_Union_JSFunction_Undefined, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_0c1f(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_6ab4(value: Tagged_0e25, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_2ef7(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_JSFunction {
    UncheckedCast_JSFunction_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_ef8e(value: Tagged_a4a9, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_da24(value)
}

#[inline]
pub unsafe fn Cast_b314(value: Tagged_JSFunction, loc: SourceLocation) -> Tagged_JSFunctionWithPrototype {
    UncheckedCast_330b(value)
}

#[inline]
pub unsafe fn Cast_65ef(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSGeneratorObject {
    UncheckedCast_JSGeneratorObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_48e5(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSGeneratorObject {
    UncheckedCast_JSGeneratorObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_66af(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSGeneratorObject {
    UncheckedCast_JSGeneratorObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_4cfd(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSGeneratorObject {
    UncheckedCast_JSGeneratorObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSGeneratorObject_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_JSGeneratorObject {
    crate::src::handles::handles::UncheckedCast_JSGeneratorObject_Object(value)
}

#[inline]
pub unsafe fn Cast_JSGeneratorObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSGeneratorObject {
    UncheckedCast_JSGeneratorObject_Object(value)
}

#[inline]
pub unsafe fn Cast_d0ba(value: Tagged_0e25, loc: SourceLocation) -> Tagged_JSGeneratorObject {
    UncheckedCast_4e45(value)
}

#[inline]
pub unsafe fn Cast_0c53(value: Tagged_a4a9, loc: SourceLocation) -> Tagged_JSGeneratorObject {
    UncheckedCast_8886(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_JSGlobalObject {
    UncheckedCast_JSGlobalObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_54d4(value: Tagged_JSGlobalObject, loc: SourceLocation) -> Tagged_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSGlobalObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_459d(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_JSObject_Tagged(
    value: Tagged_JSObject,
    loc: SourceLocation,
) -> Tagged_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_8b6f(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_JSReceiver_Tagged(
    value: Tagged_JSReceiver,
    loc: SourceLocation,
) -> Tagged_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_7838(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSGlobalObject {
    UncheckedCast_JSGlobalObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_3f8b(
    value: DirectHandle_Union_JSObject_JSProxy,
    loc: SourceLocation,
) -> DirectHandle_JSGlobalObject {
    UncheckedCast_JSGlobalObject_2f2a(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_c5fb(value: Tagged_JSGlobalProxy, loc: SourceLocation) -> Tagged_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_JSGlobalProxy(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSGlobalProxy {
    crate::src::handles::handles::UncheckedCast_JSGlobalProxy_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_faf6(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_Object(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSInterceptorMap_cc9f(
    value: DirectHandle_ExtendedMap,
    loc: SourceLocation,
) -> DirectHandle_JSInterceptorMap {
    UncheckedCast_JSInterceptorMap_ExtendedMap_DirectHandle_ExtendedMap(value)
}

#[inline]
pub unsafe fn Cast_JSInterceptorMap_Map_Tagged(value: Tagged_Map, loc: SourceLocation) -> Tagged_JSInterceptorMap {
    UncheckedCast_JSInterceptorMap_Map(value)
}

#[inline]
pub unsafe fn Cast_JSIteratorResult_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSIteratorResult {
    UncheckedCast_JSIteratorResult_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSIteratorResult_dd43(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSIteratorResult {
    UncheckedCast_JSIteratorResult_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSListFormat_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSListFormat {
    UncheckedCast_JSListFormat_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSListFormat_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSListFormat {
    crate::src::handles::handles::UncheckedCast_JSListFormat_Object(value)
}

#[inline]
pub unsafe fn Cast_JSListFormat_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSListFormat {
    UncheckedCast_JSListFormat_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSLocale_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSLocale {
    UncheckedCast_JSLocale_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSLocale_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSLocale {
    UncheckedCast_JSLocale_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSLocale_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSLocale {
    UncheckedCast_JSLocale_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSMap_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSMap {
    UncheckedCast_JSMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSMap_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSMap {
    UncheckedCast_JSMap_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSMap_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSMap {
    UncheckedCast_JSMap_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSMap_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSMap {
    crate::src::handles::handles::UncheckedCast_JSMap_Object(value)
}

#[inline]
pub unsafe fn Cast_JSMap_Object_MaybeHandle(value: MaybeHandle_Object, loc: SourceLocation) -> MaybeHandle_JSMap {
    crate::src::handles::maybe_handles::UncheckedCast_JSMap_Object(value)
}

#[inline]
pub unsafe fn Cast_JSMap_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSMap {
    UncheckedCast_JSMap_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSMapIterator_a9e8(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSMapIterator {
    UncheckedCast_JSMapIterator_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSMapIterator_2f8b(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSMapIterator {
    UncheckedCast_JSMapIterator_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSMessageObject_d48e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSMessageObject {
    UncheckedCast_JSMessageObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSMessageObject_673a(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSMessageObject {
    UncheckedCast_JSMessageObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSMessageObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSMessageObject {
    UncheckedCast_JSMessageObject_Object(value)
}

#[inline]
pub unsafe fn Cast_d94a(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSModuleNamespace {
    UncheckedCast_JSModuleNamespace_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_2cdb(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSModuleNamespace {
    UncheckedCast_JSModuleNamespace_JSObject(value)
}

#[inline]
pub unsafe fn Cast_5106(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSModuleNamespace {
    UncheckedCast_JSModuleNamespace_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_fbd5(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSModuleNamespace {
    UncheckedCast_JSModuleNamespace_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSModuleNamespace_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_JSModuleNamespace {
    crate::src::handles::handles::UncheckedCast_JSModuleNamespace_Object(value)
}

#[inline]
pub unsafe fn Cast_JSModuleNamespace_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSModuleNamespace {
    UncheckedCast_JSModuleNamespace_Object(value)
}

#[inline]
pub unsafe fn Cast_9f09(value: Tagged_0862, loc: SourceLocation) -> Tagged_JSModuleNamespace {
    UncheckedCast_fd7c(value)
}

#[inline]
pub unsafe fn Cast_JSNumberFormat_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSNumberFormat {
    UncheckedCast_JSNumberFormat_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSNumberFormat_6a3f(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSNumberFormat {
    UncheckedCast_JSNumberFormat_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSNumberFormat_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSNumberFormat {
    UncheckedCast_JSNumberFormat_Object(value)
}

#[inline]
pub unsafe fn Cast_JSNumberFormat_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSNumberFormat {
    UncheckedCast_JSNumberFormat_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSObject_HeapObject_DirectHandle(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_JSObject {
    crate::src::handles::handles::UncheckedCast_JSObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSArray_DirectHandle(
    value: DirectHandle_JSArray,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSArray_DirectHandle_JSArray(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSFunction_DirectHandle(
    value: DirectHandle_JSFunction,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSFunction_DirectHandle_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_JSObject_f28e(value: DirectHandle_JSGlobalObject, loc: SourceLocation) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSGlobalObject_DirectHandle_JSGlobalObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSGlobalObject_Tagged(
    value: Tagged_JSGlobalObject,
    loc: SourceLocation,
) -> Tagged_JSObject {
    UncheckedCast_JSObject_JSGlobalObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSObject_DirectHandle(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSPromise_Handle(value: Handle_JSPromise, loc: SourceLocation) -> Handle_JSObject {
    UncheckedCast_JSObject_JSPromise(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSReceiver_Handle(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_JSObject {
    crate::src::handles::handles::UncheckedCast_JSObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSObject_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSObject_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSObject {
    crate::src::handles::handles::UncheckedCast_JSObject_Object(value)
}

#[inline]
pub unsafe fn Cast_JSObject_Object_MaybeHandle(value: MaybeHandle_Object, loc: SourceLocation) -> MaybeHandle_JSObject {
    crate::src::handles::maybe_handles::UncheckedCast_JSObject_Object(value)
}

#[inline]
pub unsafe fn Cast_JSObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_Object(value)
}

#[inline]
pub unsafe fn Cast_JSObject_8523(value: Tagged_ea67, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_a0f5(value)
}

#[inline]
pub unsafe fn Cast_JSObject_d6f1(
    value: DirectHandle_Union_JSObject_JSProxy,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_Union_JSObject_JSProxy_DirectHandle_Union_JSObject_JSProxy(value)
}

#[inline]
pub unsafe fn Cast_JSObject_50b8(value: Handle_Union_JSObject_TheHole, loc: SourceLocation) -> Handle_JSObject {
    UncheckedCast_JSObject_Union_JSObject_TheHole(value)
}

#[inline]
pub unsafe fn Cast_JSObject_79e8(value: DirectHandle_JSPrototype, loc: SourceLocation) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSPrototype_DirectHandle_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSPrototype_Handle(value: Handle_JSPrototype, loc: SourceLocation) -> Handle_JSObject {
    crate::src::handles::handles::UncheckedCast_JSObject_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSPrototype_Tagged(value: Tagged_JSPrototype, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSObject_8ff6(value: Tagged_a5ac, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_a92e(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_JSObject {
    UncheckedCast_JSObject_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSObject {
    crate::src::handles::handles::UncheckedCast_JSObject_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSObject_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSObject_fdd8(value: Tagged_Union_Smi_JSObject, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_Union_Smi_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSPluralRules_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSPluralRules {
    UncheckedCast_JSPluralRules_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSPluralRules_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSPluralRules {
    UncheckedCast_JSPluralRules_JSAny(value)
}

#[inline]
pub unsafe fn Cast_4cba(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_f15d(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_0543(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSPrimitiveWrapper {
    crate::src::handles::handles::UncheckedCast_JSPrimitiveWrapper_JSObject(value)
}

#[inline]
pub unsafe fn Cast_ba99(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_JSObject(value)
}

#[inline]
pub unsafe fn Cast_0dbe(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_9ffb(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_f1cd(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPrimitiveWrapper_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_JSPrimitiveWrapper {
    crate::src::handles::handles::UncheckedCast_JSPrimitiveWrapper_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPrimitiveWrapper_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPrimitiveWrapper_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSPrimitiveWrapper {
    UncheckedCast_JSPrimitiveWrapper_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_660c(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_JSPromise {
    UncheckedCast_JSPromise_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_JSPromise {
    crate::src::handles::handles::UncheckedCast_JSPromise_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSPromise {
    UncheckedCast_JSPromise_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSPromise {
    UncheckedCast_JSPromise_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_JSPromise_DirectHandle(
    value: DirectHandle_JSPromise,
    loc: SourceLocation,
) -> DirectHandle_JSPromise {
    UncheckedCast_JSPromise_JSPromise_DirectHandle_JSPromise(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_JSPromise_Handle(value: Handle_JSPromise, loc: SourceLocation) -> Handle_JSPromise {
    crate::src::handles::handles::UncheckedCast_JSPromise_JSPromise(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_JSPromise_Tagged(value: Tagged_JSPromise, loc: SourceLocation) -> Tagged_JSPromise {
    UncheckedCast_JSPromise_JSPromise(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_422a(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSPromise {
    UncheckedCast_JSPromise_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSPromise {
    UncheckedCast_JSPromise_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSPromise {
    UncheckedCast_JSPromise_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSPromise {
    crate::src::handles::handles::UncheckedCast_JSPromise_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSPromise {
    UncheckedCast_JSPromise_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_9add(value: Tagged_Union_JSPromise_Undefined, loc: SourceLocation) -> Tagged_JSPromise {
    UncheckedCast_JSPromise_8764(value)
}

#[inline]
pub unsafe fn Cast_JSPromise_737f(value: Tagged_Union_JSReceiver_Undefined, loc: SourceLocation) -> Tagged_JSPromise {
    UncheckedCast_JSPromise_082f(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSProxy {
    UncheckedCast_JSProxy_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSProxy {
    UncheckedCast_JSProxy_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSProxy {
    UncheckedCast_JSProxy_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSProxy {
    UncheckedCast_JSProxy_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSProxy {
    UncheckedCast_JSProxy_Object(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_JSPrototype_Handle(value: Handle_JSPrototype, loc: SourceLocation) -> Handle_JSProxy {
    UncheckedCast_JSProxy_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSProxy_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSProxy {
    UncheckedCast_JSProxy_JSAny(value)
}

#[inline]
pub unsafe fn Cast_0cf5(value: Tagged_JSArrayBufferView, loc: SourceLocation) -> Tagged_JSRabGsabDataView {
    UncheckedCast_0cfe(value)
}

#[inline]
pub unsafe fn Cast_JSRawJson_JSObject_DirectHandle(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSRawJson {
    UncheckedCast_JSRawJson_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSRawJson_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSRawJson {
    UncheckedCast_JSRawJson_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_1f51(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_JSReceiver {
    crate::src::handles::handles::UncheckedCast_JSReceiver_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_6bbe(value: DirectHandle_JSFunction, loc: SourceLocation) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_JSFunction_DirectHandle_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSObject_DirectHandle(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSProxy_DirectHandle(
    value: DirectHandle_JSProxy,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_JSProxy_DirectHandle_JSProxy(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSProxy_Handle(value: Handle_JSProxy, loc: SourceLocation) -> Handle_JSReceiver {
    UncheckedCast_JSReceiver_JSProxy(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_335f(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSReceiver {
    crate::src::handles::handles::UncheckedCast_JSReceiver_Object(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_Object_MaybeHandle(
    value: MaybeHandle_Object,
    loc: SourceLocation,
) -> MaybeHandle_JSReceiver {
    crate::src::handles::maybe_handles::UncheckedCast_JSReceiver_Object(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_Object(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_String__DirectHandle(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_Symbol_DirectHandle(
    value: DirectHandle_Symbol,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_Symbol_DirectHandle_Symbol(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_b762(value: Tagged_2e84, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_cb26(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_79a3(
    value: DirectHandle_Union_JSObject_JSProxy,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_6d0e(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_7a44(value: Handle_7954, loc: SourceLocation) -> Handle_JSReceiver {
    UncheckedCast_JSReceiver_4dd0(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_dd2c(value: DirectHandle_JSPrototype, loc: SourceLocation) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_JSPrototype_DirectHandle_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSPrototype_Handle(value: Handle_JSPrototype, loc: SourceLocation) -> Handle_JSReceiver {
    crate::src::handles::handles::UncheckedCast_JSReceiver_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSPrototype_Tagged(value: Tagged_JSPrototype, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_0816(value: Tagged_Union_JSReceiver_Undefined, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_0547(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSReceiver {
    crate::src::handles::handles::UncheckedCast_JSReceiver_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_JSReceiver {
    UncheckedCast_JSReceiver_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_f89b(value: DirectHandle_33d3, loc: SourceLocation) -> DirectHandle_JSReceiver {
    UncheckedCast_JSReceiver_cbc9(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSRegExp {
    UncheckedCast_JSRegExp_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSRegExp {
    crate::src::handles::handles::UncheckedCast_JSRegExp_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSRegExp {
    UncheckedCast_JSRegExp_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSRegExp {
    UncheckedCast_JSRegExp_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSRegExp {
    UncheckedCast_JSRegExp_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSRegExp {
    crate::src::handles::handles::UncheckedCast_JSRegExp_Object(value)
}

#[inline]
pub unsafe fn Cast_JSRegExp_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSRegExp {
    UncheckedCast_JSRegExp_Object(value)
}

#[inline]
pub unsafe fn Cast_4ff1(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSRegExpResultIndices {
    UncheckedCast_JSRegExpResultIndices_JSObject(value)
}

#[inline]
pub unsafe fn Cast_6e02(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSRelativeTimeFormat {
    UncheckedCast_JSRelativeTimeFormat_JSObject(value)
}

#[inline]
pub unsafe fn Cast_4ad8(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSRelativeTimeFormat {
    UncheckedCast_JSRelativeTimeFormat_JSAny(value)
}

#[inline]
pub unsafe fn Cast_cffd(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSSegmentDataObject {
    UncheckedCast_JSSegmentDataObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_1e84(value: Tagged_JSSegmentDataObject, loc: SourceLocation) -> Tagged_JSSegmentDataObject {
    UncheckedCast_6cc3(value)
}

#[inline]
pub unsafe fn Cast_017b(value: Tagged_JSSegmentDataObject, loc: SourceLocation) -> Tagged_e0e9 {
    UncheckedCast_7c56(value)
}

#[inline]
pub unsafe fn Cast_129e(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSSegmentIterator {
    UncheckedCast_JSSegmentIterator_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSSegmentIterator_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSSegmentIterator {
    UncheckedCast_JSSegmentIterator_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSSegmenter_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSSegmenter {
    UncheckedCast_JSSegmenter_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSSegmenter_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSSegmenter {
    UncheckedCast_JSSegmenter_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSSegments_JSObject_DirectHandle(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_JSSegments {
    UncheckedCast_JSSegments_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSSegments_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSSegments {
    UncheckedCast_JSSegments_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSSet_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSSet {
    UncheckedCast_JSSet_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSSet_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSSet {
    UncheckedCast_JSSet_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSSet_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSSet {
    UncheckedCast_JSSet_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSSet_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSSet {
    crate::src::handles::handles::UncheckedCast_JSSet_Object(value)
}

#[inline]
pub unsafe fn Cast_JSSet_Object_MaybeHandle(value: MaybeHandle_Object, loc: SourceLocation) -> MaybeHandle_JSSet {
    crate::src::handles::maybe_handles::UncheckedCast_JSSet_Object(value)
}

#[inline]
pub unsafe fn Cast_JSSet_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSSet {
    UncheckedCast_JSSet_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSSetIterator_f152(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSSetIterator {
    UncheckedCast_JSSetIterator_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSSetIterator_1373(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSSetIterator {
    UncheckedCast_JSSetIterator_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSShadowRealm_c858(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSShadowRealm {
    UncheckedCast_JSShadowRealm_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSShadowRealm_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSShadowRealm {
    UncheckedCast_JSShadowRealm_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSSpecialObject_dfbb(value: Tagged_JSPrototype, loc: SourceLocation) -> Tagged_JSSpecialObject {
    UncheckedCast_JSSpecialObject_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSStringIterator_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_JSStringIterator {
    UncheckedCast_JSStringIterator_JSObject(value)
}

#[inline]
pub unsafe fn Cast_b942(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSSyncDisposableStack {
    UncheckedCast_JSSyncDisposableStack_JSObject(value)
}

#[inline]
pub unsafe fn Cast_b6f3(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSSyncDisposableStack {
    UncheckedCast_JSSyncDisposableStack_JSAny(value)
}

#[inline]
pub unsafe fn Cast_4d27(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalDuration {
    UncheckedCast_JSTemporalDuration_JSObject(value)
}

#[inline]
pub unsafe fn Cast_8fc5(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalDuration {
    UncheckedCast_JSTemporalDuration_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTemporalDuration_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSTemporalDuration {
    UncheckedCast_JSTemporalDuration_JSAny(value)
}

#[inline]
pub unsafe fn Cast_4282(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalInstant {
    UncheckedCast_JSTemporalInstant_JSObject(value)
}

#[inline]
pub unsafe fn Cast_05e8(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalInstant {
    UncheckedCast_JSTemporalInstant_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTemporalInstant_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSTemporalInstant {
    UncheckedCast_JSTemporalInstant_JSAny(value)
}

#[inline]
pub unsafe fn Cast_bb4e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSTemporalPlainDate {
    UncheckedCast_JSTemporalPlainDate_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_1c6c(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalPlainDate {
    UncheckedCast_JSTemporalPlainDate_JSObject(value)
}

#[inline]
pub unsafe fn Cast_7898(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalPlainDate {
    UncheckedCast_JSTemporalPlainDate_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTemporalPlainDate_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSTemporalPlainDate {
    UncheckedCast_JSTemporalPlainDate_JSAny(value)
}

#[inline]
pub unsafe fn Cast_9537(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSTemporalPlainDateTime {
    UncheckedCast_5be9(value)
}

#[inline]
pub unsafe fn Cast_2fa2(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalPlainDateTime {
    UncheckedCast_JSTemporalPlainDateTime_JSObject(value)
}

#[inline]
pub unsafe fn Cast_ae1d(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalPlainDateTime {
    UncheckedCast_JSTemporalPlainDateTime_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_4ed9(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSTemporalPlainDateTime {
    UncheckedCast_JSTemporalPlainDateTime_JSAny(value)
}

#[inline]
pub unsafe fn Cast_5164(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSTemporalPlainMonthDay {
    UncheckedCast_559d(value)
}

#[inline]
pub unsafe fn Cast_caf9(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalPlainMonthDay {
    UncheckedCast_JSTemporalPlainMonthDay_JSObject(value)
}

#[inline]
pub unsafe fn Cast_6522(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalPlainMonthDay {
    UncheckedCast_JSTemporalPlainMonthDay_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_937f(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSTemporalPlainMonthDay {
    UncheckedCast_JSTemporalPlainMonthDay_JSAny(value)
}

#[inline]
pub unsafe fn Cast_f3a0(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalPlainTime {
    UncheckedCast_JSTemporalPlainTime_JSObject(value)
}

#[inline]
pub unsafe fn Cast_08e6(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalPlainTime {
    UncheckedCast_JSTemporalPlainTime_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTemporalPlainTime_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSTemporalPlainTime {
    UncheckedCast_JSTemporalPlainTime_JSAny(value)
}

#[inline]
pub unsafe fn Cast_6f86(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSTemporalPlainYearMonth {
    UncheckedCast_98cb(value)
}

#[inline]
pub unsafe fn Cast_4eef(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalPlainYearMonth {
    UncheckedCast_567c(value)
}

#[inline]
pub unsafe fn Cast_fc90(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalPlainYearMonth {
    UncheckedCast_JSTemporalPlainYearMonth_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_a2bf(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSTemporalPlainYearMonth {
    UncheckedCast_JSTemporalPlainYearMonth_JSAny(value)
}

#[inline]
pub unsafe fn Cast_cd0f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSTemporalZonedDateTime {
    UncheckedCast_59cf(value)
}

#[inline]
pub unsafe fn Cast_ce6d(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSTemporalZonedDateTime {
    UncheckedCast_JSTemporalZonedDateTime_JSObject(value)
}

#[inline]
pub unsafe fn Cast_5932(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSTemporalZonedDateTime {
    UncheckedCast_2b28(value)
}

#[inline]
pub unsafe fn Cast_7768(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSTemporalZonedDateTime {
    UncheckedCast_JSTemporalZonedDateTime_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_84e8(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSTemporalZonedDateTime {
    UncheckedCast_JSTemporalZonedDateTime_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_JSTypedArray {
    UncheckedCast_JSTypedArray_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_ec1e(
    value: DirectHandle_JSArrayBufferView,
    loc: SourceLocation,
) -> DirectHandle_JSTypedArray {
    UncheckedCast_JSTypedArray_JSArrayBufferView_DirectHandle_JSArrayBufferView(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_838a(value: Handle_JSArrayBufferView, loc: SourceLocation) -> Handle_JSTypedArray {
    crate::src::handles::handles::UncheckedCast_JSTypedArray_JSArrayBufferView(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_bbb9(value: Tagged_JSArrayBufferView, loc: SourceLocation) -> Tagged_JSTypedArray {
    UncheckedCast_JSTypedArray_JSArrayBufferView(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_4349(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_JSTypedArray {
    UncheckedCast_JSTypedArray_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSTypedArray {
    UncheckedCast_JSTypedArray_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_a076(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSTypedArray {
    UncheckedCast_JSTypedArray_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_JSReceiver_Tagged(
    value: Tagged_JSReceiver,
    loc: SourceLocation,
) -> Tagged_JSTypedArray {
    UncheckedCast_JSTypedArray_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSTypedArray {
    UncheckedCast_JSTypedArray_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSTypedArray {
    crate::src::handles::handles::UncheckedCast_JSTypedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSTypedArray {
    UncheckedCast_JSTypedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_JSAny_DirectHandle(
    value: DirectHandle_JSAny,
    loc: SourceLocation,
) -> DirectHandle_JSTypedArray {
    UncheckedCast_JSTypedArray_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSTypedArray_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSTypedArray {
    UncheckedCast_JSTypedArray_JSAny(value)
}

#[inline]
pub unsafe fn Cast_5d6e(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSUint8ArraySetFromResult {
    UncheckedCast_4fd7(value)
}

#[inline]
pub unsafe fn Cast_3d28(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSV8BreakIterator {
    UncheckedCast_JSV8BreakIterator_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSV8BreakIterator_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_JSV8BreakIterator {
    UncheckedCast_JSV8BreakIterator_Object(value)
}

#[inline]
pub unsafe fn Cast_JSV8BreakIterator_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_JSV8BreakIterator {
    UncheckedCast_JSV8BreakIterator_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSWeakCollection_76df(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSWeakCollection {
    UncheckedCast_JSWeakCollection_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSWeakCollection_7a13(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSWeakCollection {
    UncheckedCast_JSWeakCollection_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSWeakCollection_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_JSWeakCollection {
    crate::src::handles::handles::UncheckedCast_JSWeakCollection_Object(value)
}

#[inline]
pub unsafe fn Cast_JSWeakMap_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSWeakMap {
    UncheckedCast_JSWeakMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSWeakMap_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_JSWeakMap {
    UncheckedCast_JSWeakMap_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSWeakRef_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSWeakRef {
    UncheckedCast_JSWeakRef_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSWeakRef_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSWeakRef {
    UncheckedCast_JSWeakRef_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSWeakSet_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSWeakSet {
    UncheckedCast_JSWeakSet_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_795e(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSWrappedFunction {
    UncheckedCast_JSWrappedFunction_JSObject(value)
}

#[inline]
pub unsafe fn Cast_08c0(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_JSWrappedFunction {
    UncheckedCast_JSWrappedFunction_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_6f04(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSWrappedFunction {
    UncheckedCast_JSWrappedFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_10d8(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSWrappedFunction {
    UncheckedCast_JSWrappedFunction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_51bc(value: Tagged_JSCallable, loc: SourceLocation) -> Tagged_JSWrappedFunction {
    UncheckedCast_JSWrappedFunction_JSCallable(value)
}

#[inline]
pub unsafe fn Cast_LoadHandler_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_LoadHandler {
    UncheckedCast_LoadHandler_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_LoadHandler_fe9d(value: Tagged_Union_Smi_LoadHandler, loc: SourceLocation) -> Tagged_LoadHandler {
    UncheckedCast_LoadHandler_840c(value)
}

#[inline]
pub unsafe fn Cast_de94(value: Handle_Foreign, loc: SourceLocation) -> Handle_Managed_BreakIterator {
    crate::src::handles::handles::UncheckedCast_Managed_BreakIterator_Foreign(value)
}

#[inline]
pub unsafe fn Cast_4016(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_Managed_BreakIterator {
    UncheckedCast_Managed_BreakIterator_Foreign(value)
}

#[inline]
pub unsafe fn Cast_336e(value: Handle_Object, loc: SourceLocation) -> Handle_Managed_BreakIterator {
    UncheckedCast_Managed_BreakIterator_Object(value)
}

#[inline]
pub unsafe fn Cast_Managed_Collator_Foreign_Handle(
    value: Handle_Foreign,
    loc: SourceLocation,
) -> Handle_Managed_Collator {
    crate::src::handles::handles::UncheckedCast_Managed_Collator_Foreign(value)
}

#[inline]
pub unsafe fn Cast_Managed_Collator_Foreign_Tagged(
    value: Tagged_Foreign,
    loc: SourceLocation,
) -> Tagged_Managed_Collator {
    UncheckedCast_Managed_Collator_Foreign(value)
}

#[inline]
pub unsafe fn Cast_Managed_Collator_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_Managed_Collator {
    UncheckedCast_Managed_Collator_Object(value)
}

#[inline]
pub unsafe fn Cast_c72d(value: Handle_Foreign, loc: SourceLocation) -> Handle_Managed_DateIntervalFormat {
    UncheckedCast_dec3(value)
}

#[inline]
pub unsafe fn Cast_69df(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_Managed_DateIntervalFormat {
    UncheckedCast_c2ec(value)
}

#[inline]
pub unsafe fn Cast_ff10(value: Handle_Object, loc: SourceLocation) -> Handle_Managed_DateIntervalFormat {
    UncheckedCast_a83a(value)
}

#[inline]
pub unsafe fn Cast_09bd(value: Handle_Foreign, loc: SourceLocation) -> Handle_Managed_ListFormatter {
    crate::src::handles::handles::UncheckedCast_Managed_ListFormatter_Foreign(value)
}

#[inline]
pub unsafe fn Cast_3f94(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_Managed_ListFormatter {
    UncheckedCast_Managed_ListFormatter_Foreign(value)
}

#[inline]
pub unsafe fn Cast_d3d6(value: Handle_Object, loc: SourceLocation) -> Handle_Managed_ListFormatter {
    UncheckedCast_Managed_ListFormatter_Object(value)
}

#[inline]
pub unsafe fn Cast_Managed_Locale_Foreign_Handle(value: Handle_Foreign, loc: SourceLocation) -> Handle_Managed_Locale {
    crate::src::handles::handles::UncheckedCast_Managed_Locale_Foreign(value)
}

#[inline]
pub unsafe fn Cast_Managed_Locale_Foreign_Tagged(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_Managed_Locale {
    UncheckedCast_Managed_Locale_Foreign(value)
}

#[inline]
pub unsafe fn Cast_Managed_Locale_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Managed_Locale {
    UncheckedCast_Managed_Locale_Object(value)
}

#[inline]
pub unsafe fn Cast_3d2d(value: Handle_Foreign, loc: SourceLocation) -> Handle_a520 { UncheckedCast_1072(value) }

#[inline]
pub unsafe fn Cast_6166(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_2f4e { UncheckedCast_462d(value) }

#[inline]
pub unsafe fn Cast_562a(value: Handle_Object, loc: SourceLocation) -> Handle_a520 { UncheckedCast_a0d9(value) }

#[inline]
pub unsafe fn Cast_6bf7(value: Handle_Foreign, loc: SourceLocation) -> Handle_Managed_SimpleDateFormat {
    crate::src::handles::handles::UncheckedCast_Managed_SimpleDateFormat_Foreign(value)
}

#[inline]
pub unsafe fn Cast_5015(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_Managed_SimpleDateFormat {
    UncheckedCast_Managed_SimpleDateFormat_Foreign(value)
}

#[inline]
pub unsafe fn Cast_ec28(value: Handle_Object, loc: SourceLocation) -> Handle_Managed_SimpleDateFormat {
    UncheckedCast_Managed_SimpleDateFormat_Object(value)
}

#[inline]
pub unsafe fn Cast_273b(value: Handle_Foreign, loc: SourceLocation) -> Handle_Managed_LocalizedNumberFormatter {
    UncheckedCast_fb1e(value)
}

#[inline]
pub unsafe fn Cast_0b44(value: Tagged_Foreign, loc: SourceLocation) -> Tagged_Managed_LocalizedNumberFormatter {
    UncheckedCast_a596(value)
}

#[inline]
pub unsafe fn Cast_50a7(value: Handle_Object, loc: SourceLocation) -> Handle_Managed_LocalizedNumberFormatter {
    UncheckedCast_7834(value)
}

#[inline]
pub unsafe fn Cast_93b2(value: Handle_Foreign, loc: SourceLocation) -> Handle_b39c { UncheckedCast_0ccd(value) }

#[inline]
pub unsafe fn Cast_3548(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_9b98 { UncheckedCast_3c5b(value) }

#[inline]
pub unsafe fn Cast_9c7b(value: Handle_Object, loc: SourceLocation) -> Handle_b39c { UncheckedCast_2ef9(value) }

#[inline]
pub unsafe fn Cast_63ea(value: Tagged_Object, loc: SourceLocation) -> Tagged_9b98 { UncheckedCast_ae72(value) }

#[inline]
pub unsafe fn Cast_Map_FieldType_DirectHandle(value: DirectHandle_FieldType, loc: SourceLocation) -> DirectHandle_Map {
    UncheckedCast_Map_FieldType_DirectHandle_FieldType(value)
}

#[inline]
pub unsafe fn Cast_Map_FieldType_Tagged(value: Tagged_FieldType, loc: SourceLocation) -> Tagged_Map {
    UncheckedCast_Map_FieldType(value)
}

#[inline]
pub unsafe fn Cast_Map_HeapObject_DirectHandle(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_Map {
    UncheckedCast_Map_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Map_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_Map {
    crate::src::handles::handles::UncheckedCast_Map_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Map_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Map {
    UncheckedCast_Map_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Map_Map_Tagged(value: Tagged_Map, loc: SourceLocation) -> Tagged_Map { UncheckedCast_Map_Map(value) }

#[inline]
pub unsafe fn Cast_Map_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Map {
    crate::src::handles::handles::UncheckedCast_Map_Object(value)
}

#[inline]
pub unsafe fn Cast_Map_Object_MaybeHandle(value: MaybeHandle_Object, loc: SourceLocation) -> MaybeHandle_Map {
    crate::src::handles::maybe_handles::UncheckedCast_Map_Object(value)
}

#[inline]
pub unsafe fn Cast_Map_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Map {
    UncheckedCast_Map_Object(value)
}

#[inline]
pub unsafe fn Cast_Map_e0dc(value: Tagged_Union_DependentCode_Map, loc: SourceLocation) -> Tagged_Map {
    UncheckedCast_Map_Union_DependentCode_Map(value)
}

#[inline]
pub unsafe fn Cast_Map_5821(value: DirectHandle_bff9, loc: SourceLocation) -> DirectHandle_Map {
    UncheckedCast_Map_c76c(value)
}

#[inline]
pub unsafe fn Cast_Map_7e60(value: Tagged_211f, loc: SourceLocation) -> Tagged_Map { UncheckedCast_Map_44c3(value) }

#[inline]
pub unsafe fn Cast_Map_6982(value: DirectHandle_Union_Map_PropertyCell, loc: SourceLocation) -> DirectHandle_Map {
    UncheckedCast_Map_Union_Map_PropertyCell_DirectHandle_Union_Map_PropertyCell(value)
}

#[inline]
pub unsafe fn Cast_Map_a853(value: Tagged_9f24, loc: SourceLocation) -> Tagged_Map { UncheckedCast_Map_943d(value) }

#[inline]
pub unsafe fn Cast_MegaDomHandler_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_MegaDomHandler {
    UncheckedCast_MegaDomHandler_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_MegaDomHandler_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_MegaDomHandler {
    crate::src::handles::handles::UncheckedCast_MegaDomHandler_Object(value)
}

#[inline]
pub unsafe fn Cast_Microtask_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Microtask {
    UncheckedCast_Microtask_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Microtask_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Microtask {
    UncheckedCast_Microtask_Object(value)
}

#[inline]
pub unsafe fn Cast_Module_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Module {
    UncheckedCast_Module_Object(value)
}

#[inline]
pub unsafe fn Cast_Module_e928(value: DirectHandle_SourceTextModule, loc: SourceLocation) -> DirectHandle_Module {
    UncheckedCast_Module_SourceTextModule_DirectHandle_SourceTextModule(value)
}

#[inline]
pub unsafe fn Cast_f86f(
    value: DirectHandle_InState_Module_2,
    loc: SourceLocation,
) -> DirectHandle_InState_SourceTextModule_2 {
    UncheckedCast_61a7(value)
}

#[inline]
pub unsafe fn Cast_37b3(value: Handle_InState_Module_3, loc: SourceLocation) -> Handle_InState_SyntheticModule_3 {
    UncheckedCast_fdcf(value)
}

#[inline]
pub unsafe fn Cast_178d(value: Handle_InState_Module_1, loc: SourceLocation) -> Handle_InState_SyntheticModule_1 {
    UncheckedCast_40d7(value)
}

#[inline]
pub unsafe fn Cast_ModuleRequest_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_ModuleRequest {
    UncheckedCast_ModuleRequest_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ModuleRequest_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ModuleRequest {
    UncheckedCast_ModuleRequest_Object(value)
}

#[inline]
pub unsafe fn Cast_MutableBigInt_9fc5(
    value: Handle_FreshlyAllocatedBigInt,
    loc: SourceLocation,
) -> Handle_MutableBigInt {
    UncheckedCast_MutableBigInt_9ef7(value)
}

#[inline]
pub unsafe fn Cast_MutableBigInt_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_MutableBigInt {
    UncheckedCast_MutableBigInt_Object(value)
}

#[inline]
pub unsafe fn Cast_Name_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Name {
    UncheckedCast_Name_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Name_Name_Tagged(value: Tagged_Name, loc: SourceLocation) -> Tagged_Name {
    UncheckedCast_Name_Name(value)
}

#[inline]
pub unsafe fn Cast_Name_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Name {
    UncheckedCast_Name_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Name_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Name {
    crate::src::handles::handles::UncheckedCast_Name_Object(value)
}

#[inline]
pub unsafe fn Cast_Name_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Name {
    UncheckedCast_Name_Object(value)
}

#[inline]
pub unsafe fn Cast_Name_String__Handle(value: Handle_String_, loc: SourceLocation) -> Handle_Name {
    UncheckedCast_Name_String_(value)
}

#[inline]
pub unsafe fn Cast_Name_Union_Name_Smi_Tagged(value: Tagged_Union_Name_Smi, loc: SourceLocation) -> Tagged_Name {
    UncheckedCast_Name_Union_Name_Smi(value)
}

#[inline]
pub unsafe fn Cast_Name_Union_Name_Undefined_Tagged(
    value: Tagged_Union_Name_Undefined,
    loc: SourceLocation,
) -> Tagged_Name {
    UncheckedCast_Name_Union_Name_Undefined(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_1a80(value: Tagged_ca7e, loc: SourceLocation) -> Tagged_NameDictionary {
    UncheckedCast_NameDictionary_1cac(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_FixedArray_Handle(
    value: Handle_FixedArray,
    loc: SourceLocation,
) -> Handle_NameDictionary {
    UncheckedCast_NameDictionary_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_9e3a(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_NameDictionary {
    UncheckedCast_NameDictionary_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_NameDictionary {
    crate::src::handles::handles::UncheckedCast_NameDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_NameDictionary {
    UncheckedCast_NameDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_2fca(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_NameDictionary {
    UncheckedCast_NameDictionary_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_NameDictionary {
    crate::src::handles::handles::UncheckedCast_NameDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_9df1(value: Tagged_1f9b, loc: SourceLocation) -> Tagged_NameDictionary {
    UncheckedCast_NameDictionary_98c5(value)
}

#[inline]
pub unsafe fn Cast_NameDictionary_89d9(value: Tagged_3308, loc: SourceLocation) -> Tagged_NameDictionary {
    UncheckedCast_NameDictionary_fd52(value)
}

#[inline]
pub unsafe fn Cast_23da(value: Handle_FixedArray, loc: SourceLocation) -> Handle_NameToIndexHashTable {
    UncheckedCast_NameToIndexHashTable_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_82d4(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_NameToIndexHashTable {
    UncheckedCast_NameToIndexHashTable_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_fd5c(value: Tagged_Object, loc: SourceLocation) -> Tagged_NameToIndexHashTable {
    UncheckedCast_NameToIndexHashTable_Object(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_d24b(value: DirectHandle_Context, loc: SourceLocation) -> DirectHandle_NativeContext {
    UncheckedCast_NativeContext_Context_DirectHandle_Context(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_Context_Tagged(value: Tagged_Context, loc: SourceLocation) -> Tagged_NativeContext {
    UncheckedCast_NativeContext_Context(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_NativeContext {
    UncheckedCast_NativeContext_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_9eda(
    value: DirectHandle_NativeContext,
    loc: SourceLocation,
) -> DirectHandle_NativeContext {
    UncheckedCast_NativeContext_NativeContext_DirectHandle_NativeContext(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_ffa3(value: Tagged_NativeContext, loc: SourceLocation) -> Tagged_NativeContext {
    UncheckedCast_NativeContext_NativeContext(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_c42d(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_NativeContext {
    UncheckedCast_NativeContext_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_NativeContext {
    crate::src::handles::handles::UncheckedCast_NativeContext_Object(value)
}

#[inline]
pub unsafe fn Cast_NativeContext_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_NativeContext {
    UncheckedCast_NativeContext_Object(value)
}

#[inline]
pub unsafe fn Cast_9b86(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_NormalizedMapCache {
    UncheckedCast_NormalizedMapCache_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_83d1(value: DirectHandle_WeakFixedArray, loc: SourceLocation) -> DirectHandle_NormalizedMapCache {
    UncheckedCast_4e29(value)
}

#[inline]
pub unsafe fn Cast_Null_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Null {
    crate::src::handles::handles::UncheckedCast_Null_Object(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_5415(value: Tagged_0ec5, loc: SourceLocation) -> Tagged_NumberDictionary {
    UncheckedCast_NumberDictionary_8d8f(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_015a(
    value: DirectHandle_FixedArray,
    loc: SourceLocation,
) -> DirectHandle_NumberDictionary {
    UncheckedCast_NumberDictionary_FixedArray_DirectHandle_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_ea61(value: Handle_FixedArray, loc: SourceLocation) -> Handle_NumberDictionary {
    UncheckedCast_NumberDictionary_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_ab15(
    value: DirectHandle_FixedArrayBase,
    loc: SourceLocation,
) -> DirectHandle_NumberDictionary {
    UncheckedCast_NumberDictionary_FixedArrayBase_DirectHandle_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_16ea(value: Tagged_FixedArrayBase, loc: SourceLocation) -> Tagged_NumberDictionary {
    UncheckedCast_NumberDictionary_FixedArrayBase(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_5dc2(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_NumberDictionary {
    UncheckedCast_NumberDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_NumberDictionary {
    UncheckedCast_NumberDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_a098(value: Tagged_803d, loc: SourceLocation) -> Tagged_NumberDictionary {
    UncheckedCast_NumberDictionary_9849(value)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_855e(value: Tagged_2a73, loc: SourceLocation) -> Tagged_NumberDictionary {
    UncheckedCast_NumberDictionary_5601(value)
}

#[inline]
pub unsafe fn Cast_Object_BigInt_Handle(value: Handle_BigInt, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_BigInt(value)
}

#[inline]
pub unsafe fn Cast_Object_e793(
    value: DirectHandle_CppGCManaged_WasmStreaming,
    loc: SourceLocation,
) -> DirectHandle_Object {
    UncheckedCast_Object_9920(value)
}

#[inline]
pub unsafe fn Cast_Object_DescriptorArray_Handle(value: Handle_DescriptorArray, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_DescriptorArray(value)
}

#[inline]
pub unsafe fn Cast_Object_FixedArray_Tagged(value: Tagged_FixedArray, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_Object_JSPrimitiveWrapper_Handle(
    value: Handle_JSPrimitiveWrapper,
    loc: SourceLocation,
) -> Handle_Object {
    UncheckedCast_Object_JSPrimitiveWrapper(value)
}

#[inline]
pub unsafe fn Cast_Object_JSReceiver_DirectHandle(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_Object {
    UncheckedCast_Object_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_Object_Null_Handle(value: Handle_Null, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_Null(value)
}

#[inline]
pub unsafe fn Cast_Object_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Object {
    UncheckedCast_Object_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Object_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Object {
    crate::src::handles::handles::UncheckedCast_Object_Object(value)
}

#[inline]
pub unsafe fn Cast_Object_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_Object(value)
}

#[inline]
pub unsafe fn Cast_Object_PropertyArray_Handle(value: Handle_PropertyArray, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_PropertyArray(value)
}

#[inline]
pub unsafe fn Cast_Object_String__Handle(value: Handle_String_, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_String_(value)
}

#[inline]
pub unsafe fn Cast_Object_377b(value: Tagged_TrustedManaged_BackingStore, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_501d(value)
}

#[inline]
pub unsafe fn Cast_Object_7af2(value: Tagged_7ba8, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_7859(value)
}

#[inline]
pub unsafe fn Cast_Object_e709(value: Tagged_TrustedManaged_NativeModule, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_3259(value)
}

#[inline]
pub unsafe fn Cast_Object_Undefined_Handle(value: Handle_Undefined, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_Undefined(value)
}

#[inline]
pub unsafe fn Cast_Object_JSAny_DirectHandle(value: DirectHandle_JSAny, loc: SourceLocation) -> DirectHandle_Object {
    UncheckedCast_Object_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_Object_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_JSAny(value)
}

#[inline]
pub unsafe fn Cast_Object_MaybeObject_Tagged(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_MaybeObject(value)
}

#[inline]
pub unsafe fn Cast_Object_c9c5(value: DirectHandle_WasmInstanceObject, loc: SourceLocation) -> DirectHandle_Object {
    UncheckedCast_Object_WasmInstanceObject_DirectHandle_WasmInstanceObject(value)
}

#[inline]
pub unsafe fn Cast_Object_18df(value: DirectHandle_WasmModuleObject, loc: SourceLocation) -> DirectHandle_Object {
    UncheckedCast_Object_WasmModuleObject_DirectHandle_WasmModuleObject(value)
}

#[inline]
pub unsafe fn Cast_Object_WasmNull_Handle(value: Handle_WasmNull, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_WasmNull(value)
}

#[inline]
pub unsafe fn Cast_e84f(value: Handle_HeapObject, loc: SourceLocation) -> Handle_ObjectBoilerplateDescription {
    UncheckedCast_7657(value)
}

#[inline]
pub unsafe fn Cast_4329(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ObjectBoilerplateDescription {
    UncheckedCast_3716(value)
}

#[inline]
pub unsafe fn Cast_c983(value: Handle_Object, loc: SourceLocation) -> Handle_ObjectBoilerplateDescription {
    UncheckedCast_80b9(value)
}

#[inline]
pub unsafe fn Cast_6834(
    value: Handle_ObjectBoilerplateDescription,
    loc: SourceLocation,
) -> Handle_ObjectBoilerplateDescription {
    UncheckedCast_7cf4(value)
}

#[inline]
pub unsafe fn Cast_ObjectHashSet_FixedArray_Handle(
    value: Handle_FixedArray,
    loc: SourceLocation,
) -> Handle_ObjectHashSet {
    UncheckedCast_ObjectHashSet_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_ObjectHashTable_f475(value: Handle_FixedArray, loc: SourceLocation) -> Handle_ObjectHashTable {
    UncheckedCast_ObjectHashTable_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_ObjectHashTable_85d3(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ObjectHashTable {
    UncheckedCast_ObjectHashTable_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ObjectHashTable_ab7a(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_ObjectHashTable {
    UncheckedCast_ObjectHashTable_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_ObjectHashTable_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ObjectHashTable {
    UncheckedCast_ObjectHashTable_Object(value)
}

#[inline]
pub unsafe fn Cast_ee0f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ObjectTemplateInfo {
    UncheckedCast_ObjectTemplateInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_8bd2(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_ObjectTemplateInfo {
    UncheckedCast_ObjectTemplateInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_ObjectTemplateInfo_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_ObjectTemplateInfo {
    UncheckedCast_ObjectTemplateInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_bb8f(value: Tagged_afe1, loc: SourceLocation) -> Tagged_ObjectTemplateInfo {
    UncheckedCast_5f1c(value)
}

#[inline]
pub unsafe fn Cast_d3b3(value: Handle_FixedArray, loc: SourceLocation) -> Handle_ObjectTwoHashTable {
    UncheckedCast_ObjectTwoHashTable_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_ObjectTwoHashTable_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_ObjectTwoHashTable {
    crate::src::handles::handles::UncheckedCast_ObjectTwoHashTable_Object(value)
}

#[inline]
pub unsafe fn Cast_Oddball_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Oddball {
    UncheckedCast_Oddball_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Oddball_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_Oddball {
    UncheckedCast_Oddball_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Oddball_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Oddball {
    crate::src::handles::handles::UncheckedCast_Oddball_Object(value)
}

#[inline]
pub unsafe fn Cast_Oddball_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Oddball {
    UncheckedCast_Oddball_Object(value)
}

#[inline]
pub unsafe fn Cast_Oddball_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_Oddball {
    UncheckedCast_Oddball_JSAny(value)
}

#[inline]
pub unsafe fn Cast_02a1(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_OnHeapBasicBlockProfilerData {
    UncheckedCast_3dad(value)
}

#[inline]
pub unsafe fn Cast_5e04(value: Tagged_Object, loc: SourceLocation) -> Tagged_OnHeapBasicBlockProfilerData {
    UncheckedCast_066a(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashMap_FixedArray_Handle(
    value: Handle_FixedArray,
    loc: SourceLocation,
) -> Handle_OrderedHashMap {
    UncheckedCast_OrderedHashMap_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashMap_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_OrderedHashMap {
    crate::src::handles::handles::UncheckedCast_OrderedHashMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashMap_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_OrderedHashMap {
    UncheckedCast_OrderedHashMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashMap_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_OrderedHashMap {
    crate::src::handles::handles::UncheckedCast_OrderedHashMap_Object(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashMap_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_OrderedHashMap {
    UncheckedCast_OrderedHashMap_Object(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_FixedArray_Handle(
    value: Handle_FixedArray,
    loc: SourceLocation,
) -> Handle_OrderedHashSet {
    UncheckedCast_OrderedHashSet_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_HeapObject_Handle(
    value: Handle_HeapObject,
    loc: SourceLocation,
) -> Handle_OrderedHashSet {
    crate::src::handles::handles::UncheckedCast_OrderedHashSet_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_OrderedHashSet {
    UncheckedCast_OrderedHashSet_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_8036(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_OrderedHashSet {
    UncheckedCast_OrderedHashSet_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_OrderedHashSet {
    crate::src::handles::handles::UncheckedCast_OrderedHashSet_Object(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_OrderedHashSet {
    UncheckedCast_OrderedHashSet_Object(value)
}

#[inline]
pub unsafe fn Cast_OrderedHashSet_a259(value: Handle_OrderedHashSet, loc: SourceLocation) -> Handle_OrderedHashSet {
    UncheckedCast_OrderedHashSet_OrderedHashSet(value)
}

#[inline]
pub unsafe fn Cast_929b(value: Handle_FixedArray, loc: SourceLocation) -> Handle_OrderedNameDictionary {
    UncheckedCast_OrderedNameDictionary_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_bc93(value: Handle_HeapObject, loc: SourceLocation) -> Handle_OrderedNameDictionary {
    crate::src::handles::handles::UncheckedCast_OrderedNameDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_0967(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_OrderedNameDictionary {
    UncheckedCast_OrderedNameDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_5d63(value: Handle_ByteArray, loc: SourceLocation) -> Handle_PodArray_pair_i32_i32 {
    crate::src::handles::handles::UncheckedCast_PodArray_pair_i32_i32_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_e3bc(value: Tagged_ByteArray, loc: SourceLocation) -> Tagged_PodArray_pair_i32_i32 {
    UncheckedCast_PodArray_pair_i32_i32_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_PodArray_State_ByteArray_Handle(
    value: Handle_ByteArray,
    loc: SourceLocation,
) -> Handle_PodArray_State {
    crate::src::handles::handles::UncheckedCast_PodArray_State_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_PodArray_State_ByteArray_Tagged(
    value: Tagged_ByteArray,
    loc: SourceLocation,
) -> Tagged_PodArray_State {
    UncheckedCast_PodArray_State_ByteArray(value)
}

#[inline]
pub unsafe fn Cast_PreparseData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_PreparseData {
    UncheckedCast_PreparseData_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_07a7(value: Tagged_Object, loc: SourceLocation) -> Tagged_PrimitiveHeapObject {
    UncheckedCast_PrimitiveHeapObject_Object(value)
}

#[inline]
pub unsafe fn Cast_010a(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_PromiseCapability {
    UncheckedCast_PromiseCapability_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_b2ff(value: Handle_HeapObject, loc: SourceLocation) -> Handle_PromiseCapability {
    crate::src::handles::handles::UncheckedCast_PromiseCapability_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_4b16(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PromiseCapability {
    UncheckedCast_PromiseCapability_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_PromiseCapability_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_PromiseCapability {
    UncheckedCast_PromiseCapability_Object(value)
}

#[inline]
pub unsafe fn Cast_6cdb(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_PromiseFulfillReactionJobTask {
    UncheckedCast_abea(value)
}

#[inline]
pub unsafe fn Cast_2d9f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PromiseFulfillReactionJobTask {
    UncheckedCast_76c3(value)
}

#[inline]
pub unsafe fn Cast_PromiseReaction_db39(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_PromiseReaction {
    UncheckedCast_PromiseReaction_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_PromiseReaction_a5ce(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PromiseReaction {
    UncheckedCast_PromiseReaction_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_PromiseReaction_479f(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_PromiseReaction {
    UncheckedCast_PromiseReaction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_PromiseReaction_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_PromiseReaction {
    UncheckedCast_PromiseReaction_Object(value)
}

#[inline]
pub unsafe fn Cast_PromiseReaction_8a6e(
    value: Tagged_Union_Smi_PromiseReaction,
    loc: SourceLocation,
) -> Tagged_PromiseReaction {
    UncheckedCast_PromiseReaction_5c03(value)
}

#[inline]
pub unsafe fn Cast_22e7(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_PromiseReactionJobTask {
    UncheckedCast_7e46(value)
}

#[inline]
pub unsafe fn Cast_60e4(value: DirectHandle_Microtask, loc: SourceLocation) -> DirectHandle_PromiseReactionJobTask {
    UncheckedCast_PromiseReactionJobTask_Microtask_DirectHandle_Microtask(value)
}

#[inline]
pub unsafe fn Cast_5775(value: Tagged_Microtask, loc: SourceLocation) -> Tagged_PromiseReactionJobTask {
    UncheckedCast_PromiseReactionJobTask_Microtask(value)
}

#[inline]
pub unsafe fn Cast_f40d(value: Handle_Object, loc: SourceLocation) -> Handle_PromiseReactionJobTask {
    crate::src::handles::handles::UncheckedCast_PromiseReactionJobTask_Object(value)
}

#[inline]
pub unsafe fn Cast_2e98(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_PromiseRejectReactionJobTask {
    UncheckedCast_e50d(value)
}

#[inline]
pub unsafe fn Cast_6f1c(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PromiseRejectReactionJobTask {
    UncheckedCast_e3cc(value)
}

#[inline]
pub unsafe fn Cast_e73e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PromiseResolveThenableJobTask {
    UncheckedCast_10b9(value)
}

#[inline]
pub unsafe fn Cast_d7d1(
    value: DirectHandle_Microtask,
    loc: SourceLocation,
) -> DirectHandle_PromiseResolveThenableJobTask {
    UncheckedCast_f70a(value)
}

#[inline]
pub unsafe fn Cast_4e3e(value: Handle_Object, loc: SourceLocation) -> Handle_PromiseResolveThenableJobTask {
    UncheckedCast_1f7b(value)
}

#[inline]
pub unsafe fn Cast_PropertyArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_PropertyArray {
    UncheckedCast_PropertyArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_PropertyArray_9e4e(value: Tagged_1f9b, loc: SourceLocation) -> Tagged_PropertyArray {
    UncheckedCast_PropertyArray_bbbf(value)
}

#[inline]
pub unsafe fn Cast_PropertyArray_53d6(value: Tagged_3308, loc: SourceLocation) -> Tagged_PropertyArray {
    UncheckedCast_PropertyArray_45b5(value)
}

#[inline]
pub unsafe fn Cast_PropertyCell_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_PropertyCell {
    UncheckedCast_PropertyCell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_PropertyCell_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_PropertyCell {
    crate::src::handles::handles::UncheckedCast_PropertyCell_Object(value)
}

#[inline]
pub unsafe fn Cast_PropertyCell_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_PropertyCell {
    UncheckedCast_PropertyCell_Object(value)
}

#[inline]
pub unsafe fn Cast_PropertyCell_08d8(value: DirectHandle_bff9, loc: SourceLocation) -> DirectHandle_PropertyCell {
    UncheckedCast_PropertyCell_42d9(value)
}

#[inline]
pub unsafe fn Cast_PropertyCell_af90(value: Tagged_211f, loc: SourceLocation) -> Tagged_PropertyCell {
    UncheckedCast_PropertyCell_71bb(value)
}

#[inline]
pub unsafe fn Cast_PropertyCell_1188(
    value: DirectHandle_Union_Map_PropertyCell,
    loc: SourceLocation,
) -> DirectHandle_PropertyCell {
    UncheckedCast_PropertyCell_5cfc(value)
}

#[inline]
pub unsafe fn Cast_6d18(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PropertyDescriptorObject {
    UncheckedCast_7448(value)
}

#[inline]
pub unsafe fn Cast_PrototypeInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_PrototypeInfo {
    UncheckedCast_PrototypeInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_PrototypeInfo_1257(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_PrototypeInfo {
    UncheckedCast_PrototypeInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_PrototypeInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_PrototypeInfo {
    UncheckedCast_PrototypeInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_PrototypeInfo_7e68(value: Tagged_b0e7, loc: SourceLocation) -> Tagged_PrototypeInfo {
    UncheckedCast_PrototypeInfo_b255(value)
}

#[inline]
pub unsafe fn Cast_1b6f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_PrototypeSharedClosureInfo {
    UncheckedCast_fd0f(value)
}

#[inline]
pub unsafe fn Cast_d86b(value: Handle_Object, loc: SourceLocation) -> Handle_ReadOnly_FixedArray {
    crate::src::handles::handles::UncheckedCast_ReadOnly_FixedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_22b1(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_RegExpBoilerplateDescription {
    UncheckedCast_0809(value)
}

#[inline]
pub unsafe fn Cast_179f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_RegExpDataWrapper {
    UncheckedCast_RegExpDataWrapper_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_0224(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_RegExpDataWrapper {
    UncheckedCast_RegExpDataWrapper_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_RegExpDataWrapper_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_RegExpDataWrapper {
    UncheckedCast_RegExpDataWrapper_Object(value)
}

#[inline]
pub unsafe fn Cast_RegExpMatchInfo_a364(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_RegExpMatchInfo {
    UncheckedCast_RegExpMatchInfo_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_RegExpMatchInfo_1a68(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_RegExpMatchInfo {
    UncheckedCast_RegExpMatchInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_RegExpMatchInfo_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_RegExpMatchInfo {
    crate::src::handles::handles::UncheckedCast_RegExpMatchInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_RegExpMatchInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_RegExpMatchInfo {
    UncheckedCast_RegExpMatchInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_eccf(value: Handle_FixedArray, loc: SourceLocation) -> Handle_RegisteredSymbolTable {
    UncheckedCast_RegisteredSymbolTable_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_492a(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_RegisteredSymbolTable {
    UncheckedCast_RegisteredSymbolTable_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_c04e(value: Handle_Object, loc: SourceLocation) -> Handle_RegisteredSymbolTable {
    crate::src::handles::handles::UncheckedCast_RegisteredSymbolTable_Object(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_ScopeInfo {
    crate::src::handles::handles::UncheckedCast_ScopeInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_ScopeInfo {
    crate::src::handles::handles::UncheckedCast_ScopeInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_ScopeInfo_Tagged(value: Tagged_ScopeInfo, loc: SourceLocation) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_ScopeInfo(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_a080(value: DirectHandle_bff9, loc: SourceLocation) -> DirectHandle_ScopeInfo {
    UncheckedCast_ScopeInfo_5648(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_f0fd(value: Tagged_211f, loc: SourceLocation) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_b134(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_bb7e(value: Tagged_Union_ScopeInfo_TheHole, loc: SourceLocation) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_2902(value)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_3ed2(value: Tagged_Union_Smi_String__ScopeInfo, loc: SourceLocation) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_4d5f(value)
}

#[inline]
pub unsafe fn Cast_Script_HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_Script {
    crate::src::handles::handles::UncheckedCast_Script_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Script_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Script {
    UncheckedCast_Script_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Script_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Script {
    UncheckedCast_Script_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Script_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Script {
    crate::src::handles::handles::UncheckedCast_Script_Object(value)
}

#[inline]
pub unsafe fn Cast_Script_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Script {
    UncheckedCast_Script_Object(value)
}

#[inline]
pub unsafe fn Cast_Script_Script_Tagged(value: Tagged_Script, loc: SourceLocation) -> Tagged_Script {
    UncheckedCast_Script_Script(value)
}

#[inline]
pub unsafe fn Cast_0644(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ScriptContextTable {
    UncheckedCast_ScriptContextTable_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ScriptContextTable_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_ScriptContextTable {
    UncheckedCast_ScriptContextTable_Object(value)
}

#[inline]
pub unsafe fn Cast_c214(value: Tagged_ScriptContextTable, loc: SourceLocation) -> Tagged_ScriptContextTable {
    UncheckedCast_b4e9(value)
}

#[inline]
pub unsafe fn Cast_ScriptOrModule_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_ScriptOrModule {
    UncheckedCast_ScriptOrModule_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_e97b(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_Object(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_73cd(
    value: Handle_SeqOneByteString,
    loc: SourceLocation,
) -> Handle_SeqOneByteString {
    UncheckedCast_SeqOneByteString_a446(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_74da(
    value: Tagged_SeqOneByteString,
    loc: SourceLocation,
) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_645d(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_2f20(
    value: DirectHandle_SeqString,
    loc: SourceLocation,
) -> DirectHandle_SeqOneByteString {
    UncheckedCast_SeqOneByteString_SeqString_DirectHandle_SeqString(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_4225(value: Tagged_SeqString, loc: SourceLocation) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_SeqString(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_3ec4(
    value: Handle_SeqTwoByteString,
    loc: SourceLocation,
) -> Handle_SeqOneByteString {
    UncheckedCast_SeqOneByteString_460e(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_20ca(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_SeqOneByteString {
    UncheckedCast_SeqOneByteString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_String__Handle(
    value: Handle_String_,
    loc: SourceLocation,
) -> Handle_SeqOneByteString {
    crate::src::handles::handles::UncheckedCast_SeqOneByteString_String_(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_String__Tagged(
    value: Tagged_String_,
    loc: SourceLocation,
) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_String_(value)
}

#[inline]
pub unsafe fn Cast_SeqString_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SeqString {
    UncheckedCast_SeqString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SeqString_String__DirectHandle(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_SeqString {
    UncheckedCast_SeqString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_d8cb(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_cd3a(
    value: Handle_SeqOneByteString,
    loc: SourceLocation,
) -> Handle_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_5116(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_9d23(
    value: DirectHandle_SeqString,
    loc: SourceLocation,
) -> DirectHandle_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_SeqString_DirectHandle_SeqString(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_8d08(value: Tagged_SeqString, loc: SourceLocation) -> Tagged_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_SeqString(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_a3f8(
    value: Handle_SeqTwoByteString,
    loc: SourceLocation,
) -> Handle_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_b3cc(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_c239(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_String__Handle(
    value: Handle_String_,
    loc: SourceLocation,
) -> Handle_SeqTwoByteString {
    crate::src::handles::handles::UncheckedCast_SeqTwoByteString_String_(value)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_String__Tagged(
    value: Tagged_String_,
    loc: SourceLocation,
) -> Tagged_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_String_(value)
}

#[inline]
pub unsafe fn Cast_5d3e(value: DirectHandle_HeapObject, loc: SourceLocation) -> DirectHandle_SharedFunctionInfo {
    UncheckedCast_SharedFunctionInfo_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_c049(value: Handle_HeapObject, loc: SourceLocation) -> Handle_SharedFunctionInfo {
    crate::src::handles::handles::UncheckedCast_SharedFunctionInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_d483(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SharedFunctionInfo {
    UncheckedCast_SharedFunctionInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SharedFunctionInfo_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_SharedFunctionInfo {
    crate::src::handles::handles::UncheckedCast_SharedFunctionInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_SharedFunctionInfo_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_SharedFunctionInfo {
    UncheckedCast_SharedFunctionInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_9f6d(value: Tagged_SharedFunctionInfo, loc: SourceLocation) -> Tagged_SharedFunctionInfo {
    UncheckedCast_0539(value)
}

#[inline]
pub unsafe fn Cast_3383(value: Tagged_e64c, loc: SourceLocation) -> Tagged_SharedFunctionInfo {
    UncheckedCast_45eb(value)
}

#[inline]
pub unsafe fn Cast_ae00(value: Tagged_0e25, loc: SourceLocation) -> Tagged_SharedFunctionInfo {
    UncheckedCast_7a88(value)
}

#[inline]
pub unsafe fn Cast_7262(
    value: Tagged_Union_SharedFunctionInfo_Script,
    loc: SourceLocation,
) -> Tagged_SharedFunctionInfo {
    UncheckedCast_312a(value)
}

#[inline]
pub unsafe fn Cast_ba53(value: Tagged_19df, loc: SourceLocation) -> Tagged_SimpleNameDictionary {
    UncheckedCast_b702(value)
}

#[inline]
pub unsafe fn Cast_dc39(value: Handle_FixedArray, loc: SourceLocation) -> Handle_SimpleNameDictionary {
    UncheckedCast_SimpleNameDictionary_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_57f8(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SimpleNameDictionary {
    UncheckedCast_SimpleNameDictionary_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_d0c5(value: Handle_Object, loc: SourceLocation) -> Handle_SimpleNameDictionary {
    crate::src::handles::handles::UncheckedCast_SimpleNameDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_7938(value: Tagged_318a, loc: SourceLocation) -> Tagged_SimpleNumberDictionary {
    UncheckedCast_263c(value)
}

#[inline]
pub unsafe fn Cast_30ff(value: Handle_FixedArray, loc: SourceLocation) -> Handle_SimpleNumberDictionary {
    UncheckedCast_cdf7(value)
}

#[inline]
pub unsafe fn Cast_d529(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SimpleNumberDictionary {
    UncheckedCast_a2eb(value)
}

#[inline]
pub unsafe fn Cast_5d4b(value: Handle_Object, loc: SourceLocation) -> Handle_SimpleNumberDictionary {
    crate::src::handles::handles::UncheckedCast_SimpleNumberDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_0ecc(value: Tagged_Object, loc: SourceLocation) -> Tagged_SimpleNumberDictionary {
    UncheckedCast_SimpleNumberDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_SlicedString_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_SlicedString {
    UncheckedCast_SlicedString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SlicedString_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_SlicedString {
    UncheckedCast_SlicedString_Object(value)
}

#[inline]
pub unsafe fn Cast_SlicedString_7838(value: DirectHandle_String_, loc: SourceLocation) -> DirectHandle_SlicedString {
    UncheckedCast_SlicedString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_SlicedString_String__Tagged(value: Tagged_String_, loc: SourceLocation) -> Tagged_SlicedString {
    UncheckedCast_SlicedString_String_(value)
}

#[inline]
pub unsafe fn Cast_0449(
    value: DirectHandle_FixedArrayBase,
    loc: SourceLocation,
) -> DirectHandle_SloppyArgumentsElements {
    UncheckedCast_605b(value)
}

#[inline]
pub unsafe fn Cast_d283(value: Tagged_FixedArrayBase, loc: SourceLocation) -> Tagged_SloppyArgumentsElements {
    UncheckedCast_f9c9(value)
}

#[inline]
pub unsafe fn Cast_7dfa(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SloppyArgumentsElements {
    UncheckedCast_1f1d(value)
}

#[inline]
pub unsafe fn Cast_cbb2(value: Handle_HeapObject, loc: SourceLocation) -> Handle_SmallOrderedHashMap {
    crate::src::handles::handles::UncheckedCast_SmallOrderedHashMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_8078(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SmallOrderedHashMap {
    UncheckedCast_SmallOrderedHashMap_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_cc8d(value: Handle_HeapObject, loc: SourceLocation) -> Handle_SmallOrderedHashSet {
    crate::src::handles::handles::UncheckedCast_SmallOrderedHashSet_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_f852(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SmallOrderedHashSet {
    UncheckedCast_SmallOrderedHashSet_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_34d1(value: Handle_HeapObject, loc: SourceLocation) -> Handle_SmallOrderedNameDictionary {
    UncheckedCast_a50d(value)
}

#[inline]
pub unsafe fn Cast_a416(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SmallOrderedNameDictionary {
    UncheckedCast_f532(value)
}

#[inline]
pub unsafe fn Cast_Smi_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Smi {
    UncheckedCast_Smi_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Smi_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Smi {
    crate::src::handles::handles::UncheckedCast_Smi_Object(value)
}

#[inline]
pub unsafe fn Cast_Smi_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Object(value)
}

#[inline]
pub unsafe fn Cast_Smi_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Smi { UncheckedCast_Smi_Smi(value) }

#[inline]
pub unsafe fn Cast_Smi_Union_JSFunction_Smi_Tagged(
    value: Tagged_Union_JSFunction_Smi,
    loc: SourceLocation,
) -> Tagged_Smi {
    UncheckedCast_Smi_Union_JSFunction_Smi(value)
}

#[inline]
pub unsafe fn Cast_Smi_Union_Smi_Code_Tagged(value: Tagged_Union_Smi_Code, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Union_Smi_Code(value)
}

#[inline]
pub unsafe fn Cast_Smi_aa09(value: Tagged_Union_Smi_CppGCManagedBase, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Union_Smi_CppGCManagedBase(value)
}

#[inline]
pub unsafe fn Cast_Smi_0e8a(value: Tagged_d16a, loc: SourceLocation) -> Tagged_Smi { UncheckedCast_Smi_becb(value) }

#[inline]
pub unsafe fn Cast_Smi_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_JSAny(value)
}

#[inline]
pub unsafe fn Cast_Smi_MaybeObject_Tagged(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_MaybeObject(value)
}

#[inline]
pub unsafe fn Cast_Smi_Union_Smi_JSObject_Tagged(value: Tagged_Union_Smi_JSObject, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Union_Smi_JSObject(value)
}

#[inline]
pub unsafe fn Cast_Smi_206b(value: Tagged_8d14, loc: SourceLocation) -> Tagged_Smi { UncheckedCast_Smi_3893(value) }

#[inline]
pub unsafe fn Cast_Smi_7dbb(value: Tagged_Union_Smi_TrustedObject, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Cast_Smi_Union_Smi_Undefined_Tagged(
    value: Tagged_Union_Smi_Undefined,
    loc: SourceLocation,
) -> Tagged_Smi {
    UncheckedCast_Smi_Union_Smi_Undefined(value)
}

#[inline]
pub unsafe fn Cast_SmiStringCache_FixedArray_Handle(
    value: Handle_FixedArray,
    loc: SourceLocation,
) -> Handle_SmiStringCache {
    UncheckedCast_SmiStringCache_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_SortState_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SortState {
    UncheckedCast_SortState_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_4c08(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SourceTextModule {
    UncheckedCast_SourceTextModule_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_4e8a(
    value: DirectHandle_Module,
    loc: SourceLocation,
) -> DirectHandle_SourceTextModule {
    UncheckedCast_SourceTextModule_Module_DirectHandle_Module(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_Module_Handle(
    value: Handle_Module,
    loc: SourceLocation,
) -> Handle_SourceTextModule {
    crate::src::handles::handles::UncheckedCast_SourceTextModule_Module(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_Module_Tagged(
    value: Tagged_Module,
    loc: SourceLocation,
) -> Tagged_SourceTextModule {
    UncheckedCast_SourceTextModule_Module(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_SourceTextModule {
    crate::src::handles::handles::UncheckedCast_SourceTextModule_Object(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_SourceTextModule {
    UncheckedCast_SourceTextModule_Object(value)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_a65e(
    value: Tagged_Union_SourceTextModule_TheHole,
    loc: SourceLocation,
) -> Tagged_SourceTextModule {
    UncheckedCast_SourceTextModule_cda7(value)
}

#[inline]
pub unsafe fn Cast_c617(value: Handle_FixedArray, loc: SourceLocation) -> Handle_SourceTextModuleInfo {
    crate::src::handles::handles::UncheckedCast_SourceTextModuleInfo_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_0e62(value: Tagged_FixedArray, loc: SourceLocation) -> Tagged_SourceTextModuleInfo {
    UncheckedCast_SourceTextModuleInfo_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_966e(value: Tagged_Object, loc: SourceLocation) -> Tagged_SourceTextModuleInfo {
    UncheckedCast_SourceTextModuleInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_fdcd(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SourceTextModuleInfoEntry {
    UncheckedCast_9e3b(value)
}

#[inline]
pub unsafe fn Cast_b90c(value: Handle_Object, loc: SourceLocation) -> Handle_SourceTextModuleInfoEntry {
    crate::src::handles::handles::UncheckedCast_SourceTextModuleInfoEntry_Object(value)
}

#[inline]
pub unsafe fn Cast_e874(value: Tagged_Object, loc: SourceLocation) -> Tagged_SourceTextModuleInfoEntry {
    UncheckedCast_SourceTextModuleInfoEntry_Object(value)
}

#[inline]
pub unsafe fn Cast_StackFrameInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_StackFrameInfo {
    UncheckedCast_StackFrameInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_StackFrameInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_StackFrameInfo {
    UncheckedCast_StackFrameInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_StackTraceInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_StackTraceInfo {
    UncheckedCast_StackTraceInfo_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_StackTraceInfo_a6b3(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_StackTraceInfo {
    UncheckedCast_StackTraceInfo_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_StoreHandler_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_StoreHandler {
    UncheckedCast_StoreHandler_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_StoreHandler_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_StoreHandler {
    UncheckedCast_StoreHandler_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_String__ConsString_Tagged(value: Tagged_ConsString, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__ConsString(value)
}

#[inline]
pub unsafe fn Cast_String__HeapObject_DirectHandle(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_String_ {
    UncheckedCast_String__HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_String__HeapObject_Handle(value: Handle_HeapObject, loc: SourceLocation) -> Handle_String_ {
    crate::src::handles::handles::UncheckedCast_String__HeapObject(value)
}

#[inline]
pub unsafe fn Cast_String__HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__HeapObject(value)
}

#[inline]
pub unsafe fn Cast_String__0492(value: Handle_JSPrimitiveWrapper, loc: SourceLocation) -> Handle_String_ {
    UncheckedCast_String__JSPrimitiveWrapper(value)
}

#[inline]
pub unsafe fn Cast_String__Name_DirectHandle(value: DirectHandle_Name, loc: SourceLocation) -> DirectHandle_String_ {
    UncheckedCast_String__Name_DirectHandle_Name(value)
}

#[inline]
pub unsafe fn Cast_String__Name_Handle(value: Handle_Name, loc: SourceLocation) -> Handle_String_ {
    crate::src::handles::handles::UncheckedCast_String__Name(value)
}

#[inline]
pub unsafe fn Cast_String__Name_Tagged(value: Tagged_Name, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__Name(value)
}

#[inline]
pub unsafe fn Cast_String__Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_String_ {
    UncheckedCast_String__Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_String__Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_String_ {
    crate::src::handles::handles::UncheckedCast_String__Object(value)
}

#[inline]
pub unsafe fn Cast_String__Object_MaybeHandle(value: MaybeHandle_Object, loc: SourceLocation) -> MaybeHandle_String_ {
    crate::src::handles::maybe_handles::UncheckedCast_String__Object(value)
}

#[inline]
pub unsafe fn Cast_String__Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__Object(value)
}

#[inline]
pub unsafe fn Cast_String__8577(value: DirectHandle_PrimitiveHeapObject, loc: SourceLocation) -> DirectHandle_String_ {
    UncheckedCast_String__PrimitiveHeapObject_DirectHandle_PrimitiveHeapObject(value)
}

#[inline]
pub unsafe fn Cast_String__c411(value: DirectHandle_SeqOneByteString, loc: SourceLocation) -> DirectHandle_String_ {
    UncheckedCast_String__SeqOneByteString_DirectHandle_SeqOneByteString(value)
}

#[inline]
pub unsafe fn Cast_String__6423(value: DirectHandle_SeqTwoByteString, loc: SourceLocation) -> DirectHandle_String_ {
    UncheckedCast_String__SeqTwoByteString_DirectHandle_SeqTwoByteString(value)
}

#[inline]
pub unsafe fn Cast_String__String__DirectHandle(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_String_ {
    UncheckedCast_String__String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_String__String__Handle(value: Handle_String_, loc: SourceLocation) -> Handle_String_ {
    crate::src::handles::handles::UncheckedCast_String__String_(value)
}

#[inline]
pub unsafe fn Cast_String__String__Tagged(value: Tagged_String_, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__String_(value)
}

#[inline]
pub unsafe fn Cast_String__a408(value: Tagged_Union_ExceptionHole_String_, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__8459(value)
}

#[inline]
pub unsafe fn Cast_String__199b(value: Tagged_a5ac, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__7d6c(value)
}

#[inline]
pub unsafe fn Cast_String__JSAny_DirectHandle(value: DirectHandle_JSAny, loc: SourceLocation) -> DirectHandle_String_ {
    UncheckedCast_String__JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_String__JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_String_ {
    crate::src::handles::handles::UncheckedCast_String__JSAny(value)
}

#[inline]
pub unsafe fn Cast_String__JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__JSAny(value)
}

#[inline]
pub unsafe fn Cast_String__Union_Smi_String__Tagged(
    value: Tagged_Union_Smi_String_,
    loc: SourceLocation,
) -> Tagged_String_ {
    UncheckedCast_String__Union_Smi_String_(value)
}

#[inline]
pub unsafe fn Cast_String__c240(value: Tagged_Union_String__Undefined, loc: SourceLocation) -> Tagged_String_ {
    UncheckedCast_String__Union_String__Undefined(value)
}

#[inline]
pub unsafe fn Cast_StringSet_FixedArray_Handle(value: Handle_FixedArray, loc: SourceLocation) -> Handle_StringSet {
    UncheckedCast_StringSet_FixedArray(value)
}

#[inline]
pub unsafe fn Cast_StringSet_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_StringSet {
    UncheckedCast_StringSet_Object(value)
}

#[inline]
pub unsafe fn Cast_StringSet_99a6(value: Tagged_Union_TheHole_StringSet, loc: SourceLocation) -> Tagged_StringSet {
    UncheckedCast_StringSet_264a(value)
}

#[inline]
pub unsafe fn Cast_d3e4(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SwissNameDictionary {
    UncheckedCast_SwissNameDictionary_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_b6e5(value: Handle_Object, loc: SourceLocation) -> Handle_SwissNameDictionary {
    crate::src::handles::handles::UncheckedCast_SwissNameDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_9186(value: Tagged_Object, loc: SourceLocation) -> Tagged_SwissNameDictionary {
    UncheckedCast_SwissNameDictionary_Object(value)
}

#[inline]
pub unsafe fn Cast_Symbol_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Symbol {
    UncheckedCast_Symbol_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Symbol_Name_DirectHandle(value: DirectHandle_Name, loc: SourceLocation) -> DirectHandle_Symbol {
    UncheckedCast_Symbol_Name_DirectHandle_Name(value)
}

#[inline]
pub unsafe fn Cast_Symbol_Name_Tagged(value: Tagged_Name, loc: SourceLocation) -> Tagged_Symbol {
    UncheckedCast_Symbol_Name(value)
}

#[inline]
pub unsafe fn Cast_Symbol_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Symbol {
    UncheckedCast_Symbol_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Symbol_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Symbol {
    crate::src::handles::handles::UncheckedCast_Symbol_Object(value)
}

#[inline]
pub unsafe fn Cast_Symbol_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Symbol {
    UncheckedCast_Symbol_Object(value)
}

#[inline]
pub unsafe fn Cast_Symbol_Symbol_Tagged(value: Tagged_Symbol, loc: SourceLocation) -> Tagged_Symbol {
    UncheckedCast_Symbol_Symbol(value)
}

#[inline]
pub unsafe fn Cast_Symbol_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_Symbol {
    UncheckedCast_Symbol_JSAny(value)
}

#[inline]
pub unsafe fn Cast_SyntheticModule_995f(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_SyntheticModule {
    UncheckedCast_SyntheticModule_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SyntheticModule_c14b(
    value: DirectHandle_Module,
    loc: SourceLocation,
) -> DirectHandle_SyntheticModule {
    UncheckedCast_SyntheticModule_Module_DirectHandle_Module(value)
}

#[inline]
pub unsafe fn Cast_SyntheticModule_a7eb(
    value: Tagged_InState_Module_1_2,
    loc: SourceLocation,
) -> Tagged_SyntheticModule {
    UncheckedCast_SyntheticModule_f493(value)
}

#[inline]
pub unsafe fn Cast_TaggedIndex_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_TaggedIndex {
    UncheckedCast_TaggedIndex_Object(value)
}

#[inline]
pub unsafe fn Cast_TemplateInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_TemplateInfo {
    UncheckedCast_TemplateInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_947c(value: Handle_JSArray, loc: SourceLocation) -> Handle_TemplateLiteralObject {
    crate::src::handles::handles::UncheckedCast_TemplateLiteralObject_JSArray(value)
}

#[inline]
pub unsafe fn Cast_5902(value: Tagged_JSArray, loc: SourceLocation) -> Tagged_TemplateLiteralObject {
    UncheckedCast_TemplateLiteralObject_JSArray(value)
}

#[inline]
pub unsafe fn Cast_5987(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TemplateObjectDescription {
    UncheckedCast_4f26(value)
}

#[inline]
pub unsafe fn Cast_653c(value: Handle_Object, loc: SourceLocation) -> Handle_TemplateObjectDescription {
    UncheckedCast_TemplateObjectDescription_Object(value)
}

#[inline]
pub unsafe fn Cast_TheHole_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_TheHole {
    crate::src::handles::handles::UncheckedCast_TheHole_Object(value)
}

#[inline]
pub unsafe fn Cast_TheHole_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_TheHole {
    UncheckedCast_TheHole_Object(value)
}

#[inline]
pub unsafe fn Cast_ThinString_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ThinString {
    UncheckedCast_ThinString_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_ThinString_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_ThinString {
    UncheckedCast_ThinString_Object(value)
}

#[inline]
pub unsafe fn Cast_ThinString_String__DirectHandle(
    value: DirectHandle_String_,
    loc: SourceLocation,
) -> DirectHandle_ThinString {
    UncheckedCast_ThinString_String__DirectHandle_String_(value)
}

#[inline]
pub unsafe fn Cast_ThinString_String__Handle(value: Handle_String_, loc: SourceLocation) -> Handle_ThinString {
    crate::src::handles::handles::UncheckedCast_ThinString_String_(value)
}

#[inline]
pub unsafe fn Cast_ThinString_String__Tagged(value: Tagged_String_, loc: SourceLocation) -> Tagged_ThinString {
    UncheckedCast_ThinString_String_(value)
}

#[inline]
pub unsafe fn Cast_TransitionArray_76be(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TransitionArray {
    UncheckedCast_TransitionArray_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_TransitionArray_3cd3(value: Handle_WeakFixedArray, loc: SourceLocation) -> Handle_TransitionArray {
    UncheckedCast_TransitionArray_WeakFixedArray(value)
}

#[inline]
pub unsafe fn Cast_True_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_True {
    crate::src::handles::handles::UncheckedCast_True_Object(value)
}

#[inline]
pub unsafe fn Cast_Tuple2_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Tuple2 {
    UncheckedCast_Tuple2_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_Tuple2_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Tuple2 {
    UncheckedCast_Tuple2_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Tuple2_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Tuple2 {
    UncheckedCast_Tuple2_Object(value)
}

#[inline]
pub unsafe fn Cast_5d28(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurbofanBitsetType {
    UncheckedCast_TurbofanBitsetType_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_349e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurbofanHeapConstantType {
    UncheckedCast_a525(value)
}

#[inline]
pub unsafe fn Cast_9e0e(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurbofanOtherNumberConstantType {
    UncheckedCast_4fc4(value)
}

#[inline]
pub unsafe fn Cast_67cc(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurbofanRangeType {
    UncheckedCast_TurbofanRangeType_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_74b7(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurbofanUnionType {
    UncheckedCast_TurbofanUnionType_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_6ecd(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurboshaftFloat64RangeType {
    UncheckedCast_051e(value)
}

#[inline]
pub unsafe fn Cast_7749(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurboshaftFloat64SetType {
    UncheckedCast_a3c9(value)
}

#[inline]
pub unsafe fn Cast_dd32(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurboshaftWord32RangeType {
    UncheckedCast_c523(value)
}

#[inline]
pub unsafe fn Cast_bc27(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurboshaftWord32SetType {
    UncheckedCast_f23e(value)
}

#[inline]
pub unsafe fn Cast_4eeb(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurboshaftWord64RangeType {
    UncheckedCast_68d7(value)
}

#[inline]
pub unsafe fn Cast_fa34(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_TurboshaftWord64SetType {
    UncheckedCast_bde5(value)
}

#[inline]
pub unsafe fn Cast_Uint8JSTypedArray_JSAny_Handle(
    value: Handle_JSAny,
    loc: SourceLocation,
) -> Handle_Uint8JSTypedArray {
    UncheckedCast_Uint8JSTypedArray_JSAny(value)
}

#[inline]
pub unsafe fn Cast_UncompiledData_85cf(value: Tagged_UncompiledData, loc: SourceLocation) -> Tagged_UncompiledData {
    UncheckedCast_UncompiledData_UncompiledData(value)
}

#[inline]
pub unsafe fn Cast_Undefined_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Undefined {
    crate::src::handles::handles::UncheckedCast_Undefined_Object(value)
}

#[inline]
pub unsafe fn Cast_dc55(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_UninitializedHeapNumber {
    UncheckedCast_b681(value)
}

#[inline]
pub unsafe fn Cast_e94f(value: Tagged_e6f4, loc: SourceLocation) -> Tagged_UninitializedHeapNumber {
    UncheckedCast_b99e(value)
}

#[inline]
pub unsafe fn Cast_45a6(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_ByteArray_FixedArray {
    UncheckedCast_dd07(value)
}

#[inline]
pub unsafe fn Cast_6962(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_e6f4 { UncheckedCast_078e(value) }

#[inline]
pub unsafe fn Cast_4643(value: Tagged_Object, loc: SourceLocation) -> Tagged_HeapObjectReference {
    UncheckedCast_HeapObjectReference_Object(value)
}

#[inline]
pub unsafe fn Cast_925b(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_HeapObjectReference {
    UncheckedCast_HeapObjectReference_MaybeObject(value)
}

#[inline]
pub unsafe fn Cast_JSCallable_JSReceiver_Tagged(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_JSCallable {
    UncheckedCast_JSCallable_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSCallable_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSCallable {
    UncheckedCast_JSCallable_Object(value)
}

#[inline]
pub unsafe fn Cast_54d6(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_ea67 { UncheckedCast_8f5e(value) }

#[inline]
pub unsafe fn Cast_fc77(value: Handle_Object, loc: SourceLocation) -> Handle_3ca6 { UncheckedCast_6ff8(value) }

#[inline]
pub unsafe fn Cast_80ab(value: DirectHandle_JSReceiver, loc: SourceLocation) -> DirectHandle_Union_JSObject_JSProxy {
    UncheckedCast_38e4(value)
}

#[inline]
pub unsafe fn Cast_f455(value: DirectHandle_JSAny, loc: SourceLocation) -> DirectHandle_Union_JSObject_JSProxy {
    UncheckedCast_Union_JSObject_JSProxy_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_b84c(value: DirectHandle_JSAny, loc: SourceLocation) -> DirectHandle_JSObjectOrUndefined {
    UncheckedCast_JSObjectOrUndefined_JSAny_DirectHandle_JSAny(value)
}

#[inline]
pub unsafe fn Cast_3644(value: Handle_Object, loc: SourceLocation) -> Handle_7954 { UncheckedCast_881a(value) }

#[inline]
pub unsafe fn Cast_053e(value: Tagged_5e7b, loc: SourceLocation) -> Tagged_5e7b { UncheckedCast_02a0(value) }

#[inline]
pub unsafe fn Cast_JSPrototype_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_JSPrototype {
    UncheckedCast_JSPrototype_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_JSPrototype_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_JSPrototype {
    UncheckedCast_JSPrototype_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPrototype_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSPrototype {
    UncheckedCast_JSPrototype_Object(value)
}

#[inline]
pub unsafe fn Cast_JSPrototype_ac95(
    value: DirectHandle_Union_JSReceiver_Null_Hole,
    loc: SourceLocation,
) -> DirectHandle_JSPrototype {
    UncheckedCast_JSPrototype_dbbe(value)
}

#[inline]
pub unsafe fn Cast_JSPrototype_JSPrototype_Handle(
    value: Handle_JSPrototype,
    loc: SourceLocation,
) -> Handle_JSPrototype {
    crate::src::handles::handles::UncheckedCast_JSPrototype_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSPrototype_JSPrototype_Tagged(
    value: Tagged_JSPrototype,
    loc: SourceLocation,
) -> Tagged_JSPrototype {
    UncheckedCast_JSPrototype_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_Union_Name_Smi_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Name_Smi {
    UncheckedCast_Union_Name_Smi_Object(value)
}

#[inline]
pub unsafe fn Cast_026d(value: Tagged_487e, loc: SourceLocation) -> Tagged_Union_ScopeInfo_TheHole {
    UncheckedCast_84d1(value)
}

#[inline]
pub unsafe fn Cast_6041(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_ScopeInfo_Undefined {
    UncheckedCast_Union_ScopeInfo_Undefined_Object(value)
}

#[inline]
pub unsafe fn Cast_17bb(value: Tagged_MaybeObject, loc: SourceLocation) -> Tagged_ac1b { UncheckedCast_5fb7(value) }

#[inline]
pub unsafe fn Cast_6d92(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_CppGCManagedBase {
    UncheckedCast_01eb(value)
}

#[inline]
pub unsafe fn Cast_fc44(value: Handle_Object, loc: SourceLocation) -> Handle_abfe { UncheckedCast_2b51(value) }

#[inline]
pub unsafe fn Cast_JSAny_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_JSAny {
    UncheckedCast_JSAny_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSAny_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSAny {
    crate::src::handles::handles::UncheckedCast_JSAny_Object(value)
}

#[inline]
pub unsafe fn Cast_JSAny_Object_MaybeHandle(value: MaybeHandle_Object, loc: SourceLocation) -> MaybeHandle_JSAny {
    crate::src::handles::maybe_handles::UncheckedCast_JSAny_Object(value)
}

#[inline]
pub unsafe fn Cast_JSAny_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_JSAny {
    UncheckedCast_JSAny_Object(value)
}

#[inline]
pub unsafe fn Cast_JSAny_40ff(value: Tagged_4e56, loc: SourceLocation) -> Tagged_JSAny {
    UncheckedCast_JSAny_a5ef(value)
}

#[inline]
pub unsafe fn Cast_JSAny_38f3(value: Tagged_a5ac, loc: SourceLocation) -> Tagged_JSAny {
    UncheckedCast_JSAny_0050(value)
}

#[inline]
pub unsafe fn Cast_JSAny_ac83(value: Handle_fe3d, loc: SourceLocation) -> Handle_JSAny {
    UncheckedCast_JSAny_f5ce(value)
}

#[inline]
pub unsafe fn Cast_Number_JSPrimitiveWrapper_Handle(
    value: Handle_JSPrimitiveWrapper,
    loc: SourceLocation,
) -> Handle_Number {
    UncheckedCast_Number_JSPrimitiveWrapper(value)
}

#[inline]
pub unsafe fn Cast_Number_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Number {
    UncheckedCast_Number_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_Number_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_Number {
    crate::src::handles::handles::UncheckedCast_Number_Object(value)
}

#[inline]
pub unsafe fn Cast_Number_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Number {
    UncheckedCast_Number_Object(value)
}

#[inline]
pub unsafe fn Cast_Number_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_Number {
    UncheckedCast_Number_JSAny(value)
}

#[inline]
pub unsafe fn Cast_0b4f(value: Tagged_Object, loc: SourceLocation) -> Tagged_a697 { UncheckedCast_0306(value) }

#[inline]
pub unsafe fn Cast_b946(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Union_Smi_JSFunction {
    UncheckedCast_Union_Smi_JSFunction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_e67d(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_PromiseReaction {
    UncheckedCast_Union_Smi_PromiseReaction_Object(value)
}

#[inline]
pub unsafe fn Cast_6bac(value: Tagged_9f24, loc: SourceLocation) -> Tagged_b0e7 { UncheckedCast_396a(value) }

#[inline]
pub unsafe fn Cast_e807(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_SharedFunctionInfo {
    UncheckedCast_7b52(value)
}

#[inline]
pub unsafe fn Cast_Union_Smi_String__Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_Union_Smi_String_ {
    UncheckedCast_Union_Smi_String__Object(value)
}

#[inline]
pub unsafe fn Cast_3567(value: Tagged_Union_Smi_String__ScopeInfo, loc: SourceLocation) -> Tagged_Union_Smi_String_ {
    UncheckedCast_850e(value)
}

#[inline]
pub unsafe fn Cast_dbf9(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Smi_Undefined {
    UncheckedCast_Union_Smi_Undefined_Object(value)
}

#[inline]
pub unsafe fn Cast_95db(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_String__Undefined {
    UncheckedCast_Union_String__Undefined_Object(value)
}

#[inline]
pub unsafe fn Cast_9c00(value: Tagged_1f9b, loc: SourceLocation) -> Tagged_3308 { UncheckedCast_00dd(value) }

#[inline]
pub unsafe fn Cast_e616(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_TheHole_WeakFixedArray {
    UncheckedCast_5285(value)
}

#[inline]
pub unsafe fn Cast_7273(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Undefined_FixedDoubleArray {
    UncheckedCast_82fe(value)
}

#[inline]
pub unsafe fn Cast_b645(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Union_Undefined_JSReceiver {
    UncheckedCast_b5b4(value)
}

#[inline]
pub unsafe fn Cast_WasmArray_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmArray {
    UncheckedCast_WasmArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmArray_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmArray {
    UncheckedCast_WasmArray_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmArray_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmArray {
    UncheckedCast_WasmArray_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmCapiFunction_4a35(
    value: DirectHandle_JSFunction,
    loc: SourceLocation,
) -> DirectHandle_WasmCapiFunction {
    UncheckedCast_WasmCapiFunction_JSFunction_DirectHandle_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_WasmCapiFunction_1faa(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_WasmCapiFunction {
    UncheckedCast_WasmCapiFunction_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmCapiFunction_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmCapiFunction {
    UncheckedCast_WasmCapiFunction_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmCapiFunction_55ed(
    value: Tagged_Union_JSFunction_Undefined,
    loc: SourceLocation,
) -> Tagged_WasmCapiFunction {
    UncheckedCast_WasmCapiFunction_ffd8(value)
}

#[inline]
pub unsafe fn Cast_d596(value: Tagged_WasmCapiFunctionData, loc: SourceLocation) -> Tagged_WasmCapiFunctionData {
    UncheckedCast_f599(value)
}

#[inline]
pub unsafe fn Cast_b1b3(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmContinuationObject {
    UncheckedCast_9bbd(value)
}

#[inline]
pub unsafe fn Cast_e3cc(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmContinuationObject {
    UncheckedCast_WasmContinuationObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmCustomMap_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WasmCustomMap {
    UncheckedCast_WasmCustomMap_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmCustomMap_Map_DirectHandle(
    value: DirectHandle_Map,
    loc: SourceLocation,
) -> DirectHandle_WasmCustomMap {
    UncheckedCast_WasmCustomMap_Map_DirectHandle_Map(value)
}

#[inline]
pub unsafe fn Cast_WasmCustomMap_Map_Tagged(value: Tagged_Map, loc: SourceLocation) -> Tagged_WasmCustomMap {
    UncheckedCast_WasmCustomMap_Map(value)
}

#[inline]
pub unsafe fn Cast_WasmCustomMap_7917(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmCustomMap {
    UncheckedCast_WasmCustomMap_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmCustomMap_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmCustomMap {
    UncheckedCast_WasmCustomMap_Object(value)
}

#[inline]
pub unsafe fn Cast_d9d1(value: Handle_JSObject, loc: SourceLocation) -> Handle_WasmCustomMapWrapper {
    UncheckedCast_WasmCustomMapWrapper_JSObject(value)
}

#[inline]
pub unsafe fn Cast_cabd(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmCustomMapWrapper {
    UncheckedCast_WasmCustomMapWrapper_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_8521(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_WasmExceptionPackage {
    UncheckedCast_WasmExceptionPackage_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_bf95(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmExceptionPackage {
    UncheckedCast_WasmExceptionPackage_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_062c(value: Handle_Object, loc: SourceLocation) -> Handle_WasmExceptionPackage {
    crate::src::handles::handles::UncheckedCast_WasmExceptionPackage_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmExceptionTag_7fd9(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmExceptionTag {
    UncheckedCast_WasmExceptionTag_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmExceptionTag_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmExceptionTag {
    UncheckedCast_WasmExceptionTag_Object(value)
}

#[inline]
pub unsafe fn Cast_ac58(value: DirectHandle_JSFunction, loc: SourceLocation) -> DirectHandle_WasmExportedFunction {
    UncheckedCast_WasmExportedFunction_JSFunction_DirectHandle_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_eccc(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_WasmExportedFunction {
    UncheckedCast_WasmExportedFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_91e9(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmExportedFunction {
    UncheckedCast_WasmExportedFunction_Object(value)
}

#[inline]
pub unsafe fn Cast_43da(
    value: Tagged_WasmExportedFunctionData,
    loc: SourceLocation,
) -> Tagged_WasmExportedFunctionData {
    UncheckedCast_7695(value)
}

#[inline]
pub unsafe fn Cast_c5d4(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmExternalFunction {
    UncheckedCast_WasmExternalFunction_Object(value)
}

#[inline]
pub unsafe fn Cast_685a(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmFastApiCallData {
    UncheckedCast_WasmFastApiCallData_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmFuncRef_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmFuncRef {
    UncheckedCast_WasmFuncRef_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmFuncRef_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmFuncRef {
    UncheckedCast_WasmFuncRef_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmFuncRef_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmFuncRef {
    UncheckedCast_WasmFuncRef_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmFunctionData_3b8a(
    value: Tagged_WasmFunctionData,
    loc: SourceLocation,
) -> Tagged_WasmFunctionData {
    UncheckedCast_WasmFunctionData_7b75(value)
}

#[inline]
pub unsafe fn Cast_WasmGlobalObject_f125(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmGlobalObject {
    UncheckedCast_WasmGlobalObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmGlobalObject_7a96(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_WasmGlobalObject {
    UncheckedCast_WasmGlobalObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmGlobalObject_256b(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmGlobalObject {
    UncheckedCast_WasmGlobalObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_08a9(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_5e8f(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_31bc(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_1ad4(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmInstanceObject_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_WasmInstanceObject {
    crate::src::handles::handles::UncheckedCast_WasmInstanceObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmInstanceObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmInstanceObject_JSAny_Tagged(
    value: Tagged_JSAny,
    loc: SourceLocation,
) -> Tagged_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_JSAny(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_d1c2(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_bff3(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_d9f7(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_a17e(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_51c7(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmModuleObject {
    UncheckedCast_WasmModuleObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_b091(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_WasmModuleObject {
    UncheckedCast_WasmModuleObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_JSObject_Tagged(
    value: Tagged_JSObject,
    loc: SourceLocation,
) -> Tagged_WasmModuleObject {
    UncheckedCast_WasmModuleObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_9f83(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_WasmModuleObject {
    UncheckedCast_WasmModuleObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_fd85(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmModuleObject {
    UncheckedCast_WasmModuleObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_WasmModuleObject {
    crate::src::handles::handles::UncheckedCast_WasmModuleObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_WasmModuleObject {
    UncheckedCast_WasmModuleObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmNull_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmNull {
    UncheckedCast_WasmNull_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmNull_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_WasmNull {
    crate::src::handles::handles::UncheckedCast_WasmNull_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmObject_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmObject {
    UncheckedCast_WasmObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmResumeData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WasmResumeData {
    UncheckedCast_WasmResumeData_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmResumeData_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmResumeData {
    UncheckedCast_WasmResumeData_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmStackObject_5782(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmStackObject {
    UncheckedCast_WasmStackObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_1d15(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmStringViewIter {
    UncheckedCast_WasmStringViewIter_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmStruct_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmStruct {
    UncheckedCast_WasmStruct_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmStruct_Object_DirectHandle(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmStruct {
    UncheckedCast_WasmStruct_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmStruct_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmStruct {
    UncheckedCast_WasmStruct_Object(value)
}

#[inline]
pub unsafe fn Cast_97a8(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmSuspendingObject {
    UncheckedCast_WasmSuspendingObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_8497(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_WasmSuspendingObject {
    UncheckedCast_WasmSuspendingObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_3f5c(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_WasmSuspendingObject {
    UncheckedCast_WasmSuspendingObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmTableObject_eae8(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WasmTableObject {
    UncheckedCast_WasmTableObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmTableObject_20ca(
    value: DirectHandle_JSObject,
    loc: SourceLocation,
) -> DirectHandle_WasmTableObject {
    UncheckedCast_WasmTableObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmTableObject_f679(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_WasmTableObject {
    UncheckedCast_WasmTableObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmTableObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmTableObject {
    UncheckedCast_WasmTableObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmTagObject_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WasmTagObject {
    UncheckedCast_WasmTagObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmTagObject_03c3(value: DirectHandle_JSObject, loc: SourceLocation) -> DirectHandle_WasmTagObject {
    UncheckedCast_WasmTagObject_JSObject_DirectHandle_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmTagObject_JSObject_Tagged(value: Tagged_JSObject, loc: SourceLocation) -> Tagged_WasmTagObject {
    UncheckedCast_WasmTagObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmTagObject_5810(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmTagObject {
    UncheckedCast_WasmTagObject_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmTypeInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WasmTypeInfo {
    UncheckedCast_WasmTypeInfo_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WasmTypeInfo_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WasmTypeInfo {
    UncheckedCast_WasmTypeInfo_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmValueObject_JSObject_Handle(
    value: Handle_JSObject,
    loc: SourceLocation,
) -> Handle_WasmValueObject {
    UncheckedCast_WasmValueObject_JSObject(value)
}

#[inline]
pub unsafe fn Cast_WasmValueObject_22a1(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_WasmValueObject {
    UncheckedCast_WasmValueObject_JSReceiver_DirectHandle_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_WeakArrayList {
    crate::src::handles::handles::UncheckedCast_WeakArrayList_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_113e(
    value: Tagged_Union_Smi_WeakArrayList,
    loc: SourceLocation,
) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_7966(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_7436(
    value: Tagged_Union_WeakArrayList_Undefined,
    loc: SourceLocation,
) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_3dff(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_d4e8(value: Tagged_efc8, loc: SourceLocation) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_0a68(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_8f93(value: Handle_WeakArrayList, loc: SourceLocation) -> Handle_WeakArrayList {
    crate::src::handles::handles::UncheckedCast_WeakArrayList_WeakArrayList(value)
}

#[inline]
pub unsafe fn Cast_WeakArrayList_bf97(value: Tagged_WeakArrayList, loc: SourceLocation) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_WeakArrayList(value)
}

#[inline]
pub unsafe fn Cast_WeakCell_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WeakCell {
    UncheckedCast_WeakCell_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WeakCell_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_WeakCell {
    crate::src::handles::handles::UncheckedCast_WeakCell_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakCell_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WeakCell {
    UncheckedCast_WeakCell_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakCell_a225(value: Tagged_Union_Undefined_WeakCell, loc: SourceLocation) -> Tagged_WeakCell {
    UncheckedCast_WeakCell_2137(value)
}

#[inline]
pub unsafe fn Cast_WeakCell_38d4(value: Tagged_Union_WeakCell_Undefined, loc: SourceLocation) -> Tagged_WeakCell {
    UncheckedCast_WeakCell_cb46(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_46c2(
    value: DirectHandle_HeapObject,
    loc: SourceLocation,
) -> DirectHandle_WeakFixedArray {
    UncheckedCast_WeakFixedArray_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> Tagged_WeakFixedArray {
    UncheckedCast_WeakFixedArray_HeapObject_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_ff4f(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WeakFixedArray {
    UncheckedCast_WeakFixedArray_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_WeakFixedArray {
    crate::src::handles::handles::UncheckedCast_WeakFixedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_WeakFixedArray {
    UncheckedCast_WeakFixedArray_Object(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_daea(
    value: Tagged_Union_TheHole_WeakFixedArray,
    loc: SourceLocation,
) -> Tagged_WeakFixedArray {
    UncheckedCast_WeakFixedArray_9cb8(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_22fa(value: Tagged_efc8, loc: SourceLocation) -> Tagged_WeakFixedArray {
    UncheckedCast_WeakFixedArray_2fc3(value)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_b46a(value: Handle_WeakFixedArray, loc: SourceLocation) -> Handle_WeakFixedArray {
    UncheckedCast_WeakFixedArray_WeakFixedArray(value)
}

#[inline]
pub unsafe fn Cast_6132(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_WeakHomomorphicFixedArray {
    UncheckedCast_8110(value)
}

#[inline]
pub unsafe fn Cast_0a4e(
    value: Handle_WeakHomomorphicFixedArray,
    loc: SourceLocation,
) -> Handle_WeakHomomorphicFixedArray {
    UncheckedCast_e05c(value)
}

// TODO(leszeks): Figure out a way to make these cast to actual pointers rather
// than Tagged.
#[inline]
pub unsafe fn UncheckedCast_ArrayList_HeapObject(value: *const HeapObject) -> Tagged_ArrayList {
    UncheckedCast_ArrayList_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_BigInt_HeapObject(value: *const HeapObject) -> Tagged_BigInt {
    UncheckedCast_BigInt_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_ByteArray_HeapObject(value: *const HeapObject) -> Tagged_ByteArray {
    UncheckedCast_ByteArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_BytecodeArray_HeapObject(value: *const HeapObject) -> Tagged_BytecodeArray {
    UncheckedCast_BytecodeArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_bb0b(value: *const HeapObject) -> Tagged_ClosureFeedbackCellArray {
    UncheckedCast_67ec(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_Context_HeapObject(value: *const HeapObject) -> Tagged_Context {
    UncheckedCast_Context_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_CoverageInfo_HeapObject(value: *const HeapObject) -> Tagged_CoverageInfo {
    UncheckedCast_CoverageInfo_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_DescriptorArray_HeapObject(value: *const HeapObject) -> Tagged_DescriptorArray {
    UncheckedCast_DescriptorArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_DoubleStringCache_HeapObject(value: *const HeapObject) -> Tagged_DoubleStringCache {
    UncheckedCast_DoubleStringCache_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_EmbedderDataArray_HeapObject(value: *const HeapObject) -> Tagged_EmbedderDataArray {
    UncheckedCast_EmbedderDataArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_ExtendedMap_Map(value: *const Map) -> Tagged_ExtendedMap {
    UncheckedCast_ExtendedMap_Map_Tagged_Map(Tagged_Map::new_Map_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackMetadata_HeapObject(value: *const HeapObject) -> Tagged_FeedbackMetadata {
    UncheckedCast_FeedbackMetadata_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackVector_HeapObject(value: *const HeapObject) -> Tagged_FeedbackVector {
    UncheckedCast_FeedbackVector_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_FixedArray_HeapObject(value: *const HeapObject) -> Tagged_FixedArray {
    UncheckedCast_FixedArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_FixedDoubleArray_HeapObject(value: *const HeapObject) -> Tagged_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_FreeSpace_HeapObject(value: *const HeapObject) -> Tagged_FreeSpace {
    UncheckedCast_FreeSpace_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_InstructionStream_HeapObject(value: *const HeapObject) -> Tagged_InstructionStream {
    UncheckedCast_InstructionStream_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_IrRegExpData_RegExpData(value: *const RegExpData) -> Tagged_IrRegExpData {
    UncheckedCast_IrRegExpData_RegExpData_Tagged_RegExpData(Tagged_RegExpData::new_RegExpData_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_Map_HeapObject(value: *const HeapObject) -> Tagged_Map {
    UncheckedCast_Map_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_aa00(value: *const HeapObject) -> Tagged_ObjectBoilerplateDescription {
    UncheckedCast_3716(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_PreparseData_HeapObject(value: *const HeapObject) -> Tagged_PreparseData {
    UncheckedCast_PreparseData_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_PropertyArray_HeapObject(value: *const HeapObject) -> Tagged_PropertyArray {
    UncheckedCast_PropertyArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_ProtectedFixedArray_HeapObject(value: *const HeapObject) -> Tagged_ProtectedFixedArray {
    UncheckedCast_ProtectedFixedArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_f7e0(value: *const HeapObject) -> Tagged_ProtectedWeakFixedArray {
    UncheckedCast_1d40(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_RegExpMatchInfo_HeapObject(value: *const HeapObject) -> Tagged_RegExpMatchInfo {
    UncheckedCast_RegExpMatchInfo_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_ScopeInfo_HeapObject(value: *const HeapObject) -> Tagged_ScopeInfo {
    UncheckedCast_ScopeInfo_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_ScriptContextTable_HeapObject(value: *const HeapObject) -> Tagged_ScriptContextTable {
    UncheckedCast_ScriptContextTable_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_HeapObject(value: *const HeapObject) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_SeqTwoByteString_HeapObject(value: *const HeapObject) -> Tagged_SeqTwoByteString {
    UncheckedCast_SeqTwoByteString_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_8177(value: *const HeapObject) -> Tagged_SloppyArgumentsElements {
    UncheckedCast_1f1d(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_SmallOrderedHashMap_HeapObject(value: *const HeapObject) -> Tagged_SmallOrderedHashMap {
    UncheckedCast_SmallOrderedHashMap_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_SmallOrderedHashSet_HeapObject(value: *const HeapObject) -> Tagged_SmallOrderedHashSet {
    UncheckedCast_SmallOrderedHashSet_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_bed5(value: *const HeapObject) -> Tagged_SmallOrderedNameDictionary {
    UncheckedCast_f532(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_SwissNameDictionary_HeapObject(value: *const HeapObject) -> Tagged_SwissNameDictionary {
    UncheckedCast_SwissNameDictionary_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_HeapObject(value: *const HeapObject) -> Tagged_TrustedByteArray {
    UncheckedCast_TrustedByteArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_TrustedFixedArray_HeapObject(value: *const HeapObject) -> Tagged_TrustedFixedArray {
    UncheckedCast_TrustedFixedArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_TrustedWeakFixedArray_HeapObject(value: *const HeapObject) -> Tagged_TrustedWeakFixedArray {
    UncheckedCast_TrustedWeakFixedArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_0737(value: *const HeapObject) -> Tagged_TurboshaftFloat64SetType {
    UncheckedCast_a3c9(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_7fe2(value: *const HeapObject) -> Tagged_TurboshaftWord32SetType {
    UncheckedCast_f23e(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_2846(value: *const HeapObject) -> Tagged_TurboshaftWord64SetType {
    UncheckedCast_bde5(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_WasmArray_HeapObject(value: *const HeapObject) -> Tagged_WasmArray {
    UncheckedCast_WasmArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_WasmDispatchTable_HeapObject(value: *const HeapObject) -> Tagged_WasmDispatchTable {
    UncheckedCast_WasmDispatchTable_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_f1a2(value: *const HeapObject) -> Tagged_WasmDispatchTableForImports {
    UncheckedCast_61b5(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_WasmTypeInfo_HeapObject(value: *const HeapObject) -> Tagged_WasmTypeInfo {
    UncheckedCast_WasmTypeInfo_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_WeakArrayList_HeapObject(value: *const HeapObject) -> Tagged_WeakArrayList {
    UncheckedCast_WeakArrayList_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_WeakFixedArray_HeapObject(value: *const HeapObject) -> Tagged_WeakFixedArray {
    UncheckedCast_WeakFixedArray_HeapObject_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_b4f8(value: *const HeapObject) -> Tagged_WeakHomomorphicFixedArray {
    UncheckedCast_8110(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn TrustedCast_BytecodeArray_HeapObject(value: *const HeapObject) -> Tagged_BytecodeArray {
    TrustedCast_BytecodeArray_HeapObject_Tagged(
        Tagged_HeapObject::new_HeapObject_ptr(value),
        SourceLocation::CurrentIfDebug(),
    )
}

#[inline]
pub unsafe fn TrustedCast_Code_HeapObject(value: *const HeapObject) -> Tagged_Code {
    TrustedCast_Code_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_InstructionStream_HeapObject(value: *const HeapObject) -> Tagged_InstructionStream {
    TrustedCast_d4f4(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_IrRegExpData_RegExpData(value: *const RegExpData) -> Tagged_IrRegExpData {
    TrustedCast_IrRegExpData_RegExpData_Tagged(
        Tagged_RegExpData::new_RegExpData_ptr(value),
        SourceLocation::CurrentIfDebug(),
    )
}

#[inline]
pub unsafe fn TrustedCast_ProtectedFixedArray_HeapObject(value: *const HeapObject) -> Tagged_ProtectedFixedArray {
    TrustedCast_cd3d(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_63c8(value: *const HeapObject) -> Tagged_ProtectedWeakFixedArray {
    TrustedCast_5572(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_TrustedFixedArray_HeapObject(value: *const HeapObject) -> Tagged_TrustedFixedArray {
    TrustedCast_b60e(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_TrustedObject_AbstractCode(value: *const AbstractCode) -> Tagged_TrustedObject {
    TrustedCast_TrustedObject_8e23(Tagged_AbstractCode::new_AbstractCode_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_TrustedWeakFixedArray_HeapObject(value: *const HeapObject) -> Tagged_TrustedWeakFixedArray {
    TrustedCast_ffaf(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_c33b(value: *const HeapObject) -> Tagged_UncompiledDataWithPreparseData {
    TrustedCast_b4a2(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_8f57(value: *const HeapObject) -> Tagged_b477 {
    TrustedCast_8258(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_be84(value: *const AbstractCode) -> Tagged_Union_Code_BytecodeArray {
    TrustedCast_0076(Tagged_AbstractCode::new_AbstractCode_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_WasmDispatchTable_HeapObject(value: *const HeapObject) -> Tagged_WasmDispatchTable {
    TrustedCast_2110(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast_a221(value: *const HeapObject) -> Tagged_WasmDispatchTableForImports {
    TrustedCast_5059(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn Cast_AccessCheckInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_AccessCheckInfo {
    Cast_AccessCheckInfo_b8ae(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_AccessorInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_AccessorInfo {
    Cast_AccessorInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_AccessorPair_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_AccessorPair {
    Cast_AccessorPair_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_AliasedArgumentsEntry_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_AliasedArgumentsEntry {
    Cast_755d(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_e79b(value: *const HeapObject, loc: SourceLocation) -> Tagged_ArrayBoilerplateDescription {
    Cast_068c(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ArrayList_5ae0(
    value: *const TaggedArrayBase_ArrayList_Object_HeapObject,
    loc: SourceLocation,
) -> Tagged_ArrayList {
    Cast_ArrayList_d651(Tagged_137b::new(value), loc)
}

#[inline]
pub unsafe fn Cast_AsyncGeneratorRequest_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_AsyncGeneratorRequest {
    Cast_ee4a(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_AsyncResumeTask_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_AsyncResumeTask {
    Cast_AsyncResumeTask_ebbe(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_BigInt_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_BigInt {
    Cast_BigInt_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_BreakPoint_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_BreakPoint {
    Cast_BreakPoint_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_BreakPointInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_BreakPointInfo {
    Cast_BreakPointInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ByteArray_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ByteArray {
    Cast_ByteArray_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_BytecodeWrapper_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_BytecodeWrapper {
    Cast_BytecodeWrapper_b4cf(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_CallSiteInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_CallSiteInfo {
    Cast_CallSiteInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_CallableTask_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_CallableTask {
    Cast_CallableTask_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_CallbackTask_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_CallbackTask {
    Cast_CallbackTask_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Cell_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Cell {
    Cast_Cell_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ClassBoilerplate_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_ClassBoilerplate {
    Cast_ClassBoilerplate_973a(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ClassPositions_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ClassPositions {
    Cast_ClassPositions_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_98d9(value: *const HeapObject, loc: SourceLocation) -> Tagged_ClosureFeedbackCellArray {
    Cast_4524(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_CodeWrapper_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_CodeWrapper {
    Cast_CodeWrapper_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ConsString_String_(value: *const String_, loc: SourceLocation) -> Tagged_ConsString {
    Cast_ConsString_String__Tagged(Tagged_String_::new_String__ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Context_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Context {
    Cast_Context_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ContextCell_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ContextCell {
    Cast_ContextCell_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_DebugScriptScopeInfo_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_DebugScriptScopeInfo {
    Cast_7fee(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_DescriptorArray_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_DescriptorArray {
    Cast_DescriptorArray_69b7(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_EnumCache_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_EnumCache {
    Cast_EnumCache_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ErrorStackData_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ErrorStackData {
    Cast_ErrorStackData_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ExternalOneByteString_String_(
    value: *const String_,
    loc: SourceLocation,
) -> Tagged_ExternalOneByteString {
    Cast_5bac(Tagged_String_::new_String__ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ExternalTwoByteString_String_(
    value: *const String_,
    loc: SourceLocation,
) -> Tagged_ExternalTwoByteString {
    Cast_a7d1(Tagged_String_::new_String__ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_FeedbackVector_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_FeedbackVector {
    Cast_FeedbackVector_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_FixedArray_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_FixedArray {
    Cast_FixedArray_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_FixedArray_1fa8(
    value: *const TaggedArrayBase_FixedArray_Object,
    loc: SourceLocation,
) -> Tagged_FixedArray {
    Cast_FixedArray_383f(Tagged_d38a::new(value), loc)
}

#[inline]
pub unsafe fn Cast_FixedDoubleArray_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_FixedDoubleArray {
    Cast_FixedDoubleArray_3b88(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ForInEnumeratorHolder_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_ForInEnumeratorHolder {
    Cast_8cdd(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_FreeSpace_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_FreeSpace {
    Cast_FreeSpace_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_FunctionTemplateInfo_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_FunctionTemplateInfo {
    Cast_26ba(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_bcee(value: *const HeapObject, loc: SourceLocation) -> Tagged_FunctionTemplateRareData {
    Cast_11b0(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_fcb1(
    value: *const Dictionary_GlobalDictionary_84a6,
    loc: SourceLocation,
) -> Tagged_GlobalDictionary {
    Cast_GlobalDictionary_859c(Tagged_99a5::new(value), loc)
}

#[inline]
pub unsafe fn Cast_GlobalDictionary_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_GlobalDictionary {
    Cast_GlobalDictionary_5f84(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_HeapNumber_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_HeapNumber {
    Cast_HeapNumber_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSArray_JSObject(value: *const JSObject, loc: SourceLocation) -> Tagged_JSArray {
    Cast_JSArray_JSObject_Tagged(Tagged_JSObject::new_JSObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSArrayBuffer_JSReceiver(value: *const JSReceiver, loc: SourceLocation) -> Tagged_JSArrayBuffer {
    Cast_JSArrayBuffer_JSReceiver_Tagged(Tagged_JSReceiver::new_JSReceiver_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_JSObject(value: *const JSObject, loc: SourceLocation) -> Tagged_JSBoundFunction {
    Cast_JSBoundFunction_JSObject_Tagged(Tagged_JSObject::new_JSObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSObject(value: *const JSObject, loc: SourceLocation) -> Tagged_JSFunction {
    Cast_JSFunction_JSObject_Tagged(Tagged_JSObject::new_JSObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_17f8(value: *const JSFunction, loc: SourceLocation) -> Tagged_JSFunctionWithPrototype {
    Cast_b314(Tagged_JSFunction::new_JSFunction_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_JSObject(value: *const JSObject, loc: SourceLocation) -> Tagged_JSGlobalObject {
    Cast_JSGlobalObject_JSObject_Tagged(Tagged_JSObject::new_JSObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSMap_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_JSMap {
    Cast_JSMap_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSObject_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_JSObject {
    Cast_JSObject_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSPrimitiveWrapper_JSObject(
    value: *const JSObject,
    loc: SourceLocation,
) -> Tagged_JSPrimitiveWrapper {
    Cast_ba99(Tagged_JSObject::new_JSObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSPrimitiveWrapper_JSReceiver(
    value: *const JSReceiver,
    loc: SourceLocation,
) -> Tagged_JSPrimitiveWrapper {
    Cast_9ffb(Tagged_JSReceiver::new_JSReceiver_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSRegExp_JSObject(value: *const JSObject, loc: SourceLocation) -> Tagged_JSRegExp {
    Cast_JSRegExp_JSObject_Tagged(Tagged_JSObject::new_JSObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_JSSet_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_JSSet {
    Cast_JSSet_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Map_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Map {
    Cast_Map_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ModuleRequest_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ModuleRequest {
    Cast_ModuleRequest_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_NameDictionary_f268(
    value: *const Dictionary_NameDictionary_67b6,
    loc: SourceLocation,
) -> Tagged_NameDictionary {
    Cast_NameDictionary_1a80(Tagged_ca7e::new(value), loc)
}

#[inline]
pub unsafe fn Cast_NameDictionary_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_NameDictionary {
    Cast_NameDictionary_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_NameToIndexHashTable_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_NameToIndexHashTable {
    Cast_82d4(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_8590(
    value: *const Dictionary_NumberDictionary_34b2,
    loc: SourceLocation,
) -> Tagged_NumberDictionary {
    Cast_NumberDictionary_5415(Tagged_0ec5::new(value), loc)
}

#[inline]
pub unsafe fn Cast_NumberDictionary_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_NumberDictionary {
    Cast_NumberDictionary_5dc2(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_0ac9(value: *const HeapObject, loc: SourceLocation) -> Tagged_ObjectBoilerplateDescription {
    Cast_4329(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ObjectHashTable_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ObjectHashTable {
    Cast_ObjectHashTable_85d3(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Oddball_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Oddball {
    Cast_Oddball_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_PreparseData_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_PreparseData {
    Cast_PreparseData_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_PromiseCapability_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_PromiseCapability {
    Cast_4b16(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_c4fb(value: *const HeapObject, loc: SourceLocation) -> Tagged_PromiseFulfillReactionJobTask {
    Cast_2d9f(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_PromiseReaction_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_PromiseReaction {
    Cast_PromiseReaction_a5ce(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_1bd4(value: *const HeapObject, loc: SourceLocation) -> Tagged_PromiseRejectReactionJobTask {
    Cast_6f1c(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_0be7(value: *const HeapObject, loc: SourceLocation) -> Tagged_PromiseResolveThenableJobTask {
    Cast_e73e(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_PropertyArray_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_PropertyArray {
    Cast_PropertyArray_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_PropertyCell_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_PropertyCell {
    Cast_PropertyCell_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_5a01(value: *const HeapObject, loc: SourceLocation) -> Tagged_PropertyDescriptorObject {
    Cast_6d18(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_PrototypeInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_PrototypeInfo {
    Cast_PrototypeInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_8f6b(value: *const HeapObject, loc: SourceLocation) -> Tagged_PrototypeSharedClosureInfo {
    Cast_1b6f(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_d073(value: *const HeapObject, loc: SourceLocation) -> Tagged_RegExpBoilerplateDescription {
    Cast_22b1(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_RegExpDataWrapper_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_RegExpDataWrapper {
    Cast_179f(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_RegisteredSymbolTable_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_RegisteredSymbolTable {
    Cast_492a(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ScopeInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ScopeInfo {
    Cast_ScopeInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Script_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Script {
    Cast_Script_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ScriptContextTable_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_ScriptContextTable {
    Cast_0644(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ScriptOrModule_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_ScriptOrModule {
    Cast_ScriptOrModule_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_SeqString(value: *const SeqString, loc: SourceLocation) -> Tagged_SeqOneByteString {
    Cast_SeqOneByteString_4225(Tagged_SeqString::new_SeqString_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_String_(value: *const String_, loc: SourceLocation) -> Tagged_SeqOneByteString {
    Cast_SeqOneByteString_String__Tagged(Tagged_String_::new_String__ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_SeqString(value: *const SeqString, loc: SourceLocation) -> Tagged_SeqTwoByteString {
    Cast_SeqTwoByteString_8d08(Tagged_SeqString::new_SeqString_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SeqTwoByteString_String_(value: *const String_, loc: SourceLocation) -> Tagged_SeqTwoByteString {
    Cast_SeqTwoByteString_String__Tagged(Tagged_String_::new_String__ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SharedFunctionInfo_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_SharedFunctionInfo {
    Cast_d483(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_d8bd(value: *const Dictionary_0d07, loc: SourceLocation) -> Tagged_SimpleNameDictionary {
    Cast_ba53(Tagged_19df::new(value), loc)
}

#[inline]
pub unsafe fn Cast_SimpleNameDictionary_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_SimpleNameDictionary {
    Cast_57f8(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_aa71(value: *const Dictionary_ffec, loc: SourceLocation) -> Tagged_SimpleNumberDictionary {
    Cast_7938(Tagged_318a::new(value), loc)
}

#[inline]
pub unsafe fn Cast_2001(value: *const HeapObject, loc: SourceLocation) -> Tagged_SimpleNumberDictionary {
    Cast_d529(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SmallOrderedHashMap_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_SmallOrderedHashMap {
    Cast_8078(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ba7e(value: *const HeapObject, loc: SourceLocation) -> Tagged_SmallOrderedNameDictionary {
    Cast_a416(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SourceTextModule_Module(value: *const Module, loc: SourceLocation) -> Tagged_SourceTextModule {
    Cast_SourceTextModule_Module_Tagged(Tagged_Module::new_Module_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_29ce(value: *const HeapObject, loc: SourceLocation) -> Tagged_SourceTextModuleInfoEntry {
    Cast_fdcd(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_StackFrameInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_StackFrameInfo {
    Cast_StackFrameInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_StackTraceInfo_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_StackTraceInfo {
    Cast_StackTraceInfo_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_String__ConsString(value: *const ConsString, loc: SourceLocation) -> Tagged_String_ {
    Cast_String__ConsString_Tagged(Tagged_ConsString::new_ConsString_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_String__HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_String_ {
    Cast_String__HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_String__Name(value: *const Name, loc: SourceLocation) -> Tagged_String_ {
    Cast_String__Name_Tagged(Tagged_Name::new_Name_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_SwissNameDictionary_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_SwissNameDictionary {
    Cast_d3e4(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Symbol_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Symbol {
    Cast_Symbol_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Symbol_Name(value: *const Name, loc: SourceLocation) -> Tagged_Symbol {
    Cast_Symbol_Name_Tagged(Tagged_Name::new_Name_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_39c9(value: *const HeapObject, loc: SourceLocation) -> Tagged_TemplateObjectDescription {
    Cast_5987(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_ThinString_String_(value: *const String_, loc: SourceLocation) -> Tagged_ThinString {
    Cast_ThinString_String__Tagged(Tagged_String_::new_String__ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_TransitionArray_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_TransitionArray {
    Cast_TransitionArray_76be(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_Tuple2_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_Tuple2 {
    Cast_Tuple2_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_WasmCustomMap_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_WasmCustomMap {
    Cast_WasmCustomMap_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_WasmExceptionTag_HeapObject(
    value: *const HeapObject,
    loc: SourceLocation,
) -> Tagged_WasmExceptionTag {
    Cast_WasmExceptionTag_7fd9(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_WeakFixedArray_HeapObject(value: *const HeapObject, loc: SourceLocation) -> Tagged_WeakFixedArray {
    Cast_WeakFixedArray_HeapObject_Tagged(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_b370 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_Union_Code_BytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_JSAny {
    pub _empty: u8,
}

impl CastTraitsImpl_b370 {
    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        Is_BytecodeArray_5092(value)
            || (Is_InterpreterData_ad4c(value) || (Is_Code_Union_Smi_TrustedObject(value) || Is_5996(value)))
    }
}

impl CastTraitsImpl_Union_Code_BytecodeArray {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool {
        Is_Code_Object(value) || Is_BytecodeArray_Object(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_83d3(value: internal_Tagged_f805_8f805) -> bool {
        Is_Code_d6d3(value) || Is_BytecodeArray_f754(value)
    }
}

impl CastTraitsImpl_JSPrototype {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool {
        Is_JSReceiver_Object(value) || Is_Null_Object(value)
    }
}

impl CastTraitsImpl_JSAny {
    #[inline]
    pub unsafe fn AllowFrom_Object(value: Tagged_Object) -> bool {
        Is_Smi_Object(value)
            || (Is_HeapNumber_Object(value)
                || (Is_BigInt_Object(value)
                    || (Is_String__Object(value)
                        || (Is_Symbol_Object(value)
                            || (Is_Boolean_Object(value)
                                || (Is_Null_Object(value)
                                    || (Is_Undefined_Object(value) || Is_JSReceiver_Object(value))))))))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ClearedWeakValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Object {
    pub _empty: u8,
}

impl CastTraits_Object {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Smi {
    pub _empty: u8,
}

impl CastTraits_Smi {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { value.base.IsSmi() }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_HeapObject {
    pub _empty: u8,
}

impl CastTraits_HeapObject {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { value.base.IsHeapObject() }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { true }
}
