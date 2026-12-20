// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::gen_::torque_generated::class_debug_readers::{
    TqAccessCheckInfo, TqAccessCheckInfo_vtable, TqAccessorInfo, TqAccessorInfo_vtable, TqAliasedArgumentsEntry,
    TqAliasedArgumentsEntry_vtable, TqArrayBoilerplateDescription, TqArrayBoilerplateDescription_vtable, TqArrayList,
    TqArrayList_vtable, TqAsyncGeneratorRequest, TqAsyncGeneratorRequest_vtable, TqAsyncResumeTask,
    TqAsyncResumeTask_vtable, TqAtomRegExpData, TqAtomRegExpData_vtable, TqBreakPoint, TqBreakPointInfo,
    TqBreakPointInfo_vtable, TqBreakPoint_vtable, TqByteArray, TqByteArray_vtable, TqBytecodeArray,
    TqBytecodeArray_vtable, TqBytecodeWrapper, TqBytecodeWrapper_vtable, TqCallSiteInfo, TqCallSiteInfo_vtable,
    TqCallableTask, TqCallableTask_vtable, TqCallbackTask, TqCallbackTask_vtable, TqCell, TqCell_vtable,
    TqClassBoilerplate, TqClassBoilerplate_vtable, TqClosureFeedbackCellArray, TqClosureFeedbackCellArray_vtable,
    TqConsString, TqConsString_vtable, TqContext, TqContextCell, TqContextCell_vtable, TqContext_vtable,
    TqCoverageInfo, TqCoverageInfo_vtable, TqCppGCManagedBase, TqCppGCManagedBase_vtable, TqCppHeapExternalObject,
    TqCppHeapExternalObject_vtable, TqDataHandler, TqDataHandler_vtable, TqDebugInfo, TqDebugInfo_vtable,
    TqDebugScriptScopeInfo, TqDebugScriptScopeInfo_vtable, TqDescriptorArray, TqDescriptorArray_vtable,
    TqDictionaryTemplateInfo, TqDictionaryTemplateInfo_vtable, TqEmbedderDataArray, TqEmbedderDataArray_vtable,
    TqEnumCache, TqEnumCache_vtable, TqErrorStackData, TqErrorStackData_vtable, TqExposedTrustedObject,
    TqExposedTrustedObject_vtable, TqExternalOneByteString, TqExternalOneByteString_vtable, TqExternalTwoByteString,
    TqExternalTwoByteString_vtable, TqFeedbackCell, TqFeedbackCell_vtable, TqFeedbackMetadata,
    TqFeedbackMetadata_vtable, TqFeedbackVector, TqFeedbackVector_vtable, TqFixedArray, TqFixedArrayBase,
    TqFixedArrayBase_vtable, TqFixedArray_vtable, TqFixedDoubleArray, TqFixedDoubleArray_vtable,
    TqForInEnumeratorHolder, TqForInEnumeratorHolder_vtable, TqForeign, TqForeign_vtable, TqFunctionTemplateInfo,
    TqFunctionTemplateInfo_vtable, TqFunctionTemplateRareData, TqFunctionTemplateRareData_vtable, TqHeapNumber,
    TqHeapNumber_vtable, TqHeapObject, TqHeapObject_vtable, TqInterceptorInfo, TqInterceptorInfo_vtable,
    TqInterpreterData, TqInterpreterData_vtable, TqIrRegExpData, TqIrRegExpData_vtable, TqJSAPIObjectWithEmbedderSlots,
    TqJSAPIObjectWithEmbedderSlots_vtable, TqJSArgumentsObject, TqJSArgumentsObject_vtable, TqJSArray, TqJSArrayBuffer,
    TqJSArrayBufferView, TqJSArrayBufferView_vtable, TqJSArrayBuffer_vtable, TqJSArrayIterator,
    TqJSArrayIterator_vtable, TqJSArray_vtable, TqJSAsyncDisposableStack, TqJSAsyncDisposableStack_vtable,
    TqJSAsyncFromSyncIterator, TqJSAsyncFromSyncIterator_vtable, TqJSAsyncFunctionObject,
    TqJSAsyncFunctionObject_vtable, TqJSAsyncGeneratorObject, TqJSAsyncGeneratorObject_vtable, TqJSBoundFunction,
    TqJSBoundFunction_vtable, TqJSCollator, TqJSCollator_vtable, TqJSCollection, TqJSCollectionIterator,
    TqJSCollectionIterator_vtable, TqJSCollection_vtable, TqJSCustomElementsObject, TqJSCustomElementsObject_vtable,
    TqJSDataView, TqJSDataViewOrRabGsabDataView, TqJSDataViewOrRabGsabDataView_vtable, TqJSDataView_vtable, TqJSDate,
    TqJSDateTimeFormat, TqJSDateTimeFormat_vtable, TqJSDate_vtable, TqJSDeferredModuleNamespace,
    TqJSDeferredModuleNamespace_vtable, TqJSDetachedTypedArray, TqJSDetachedTypedArray_vtable, TqJSDisplayNames,
    TqJSDisplayNames_vtable, TqJSDisposableStackBase, TqJSDisposableStackBase_vtable, TqJSDurationFormat,
    TqJSDurationFormat_vtable, TqJSExternalObject, TqJSExternalObject_vtable, TqJSFinalizationRegistry,
    TqJSFinalizationRegistry_vtable, TqJSFunction, TqJSFunctionOrBoundFunctionOrWrappedFunction,
    TqJSFunctionOrBoundFunctionOrWrappedFunction_vtable, TqJSFunctionWithPrototype, TqJSFunctionWithPrototype_vtable,
    TqJSFunctionWithoutPrototype, TqJSFunctionWithoutPrototype_vtable, TqJSFunction_vtable, TqJSGeneratorObject,
    TqJSGeneratorObject_vtable, TqJSGlobalObject, TqJSGlobalObject_vtable, TqJSGlobalProxy, TqJSGlobalProxy_vtable,
    TqJSIteratorConcatHelper, TqJSIteratorConcatHelper_vtable, TqJSIteratorDropHelper, TqJSIteratorDropHelper_vtable,
    TqJSIteratorFilterHelper, TqJSIteratorFilterHelper_vtable, TqJSIteratorFlatMapHelper,
    TqJSIteratorFlatMapHelper_vtable, TqJSIteratorHelper, TqJSIteratorHelperSimple, TqJSIteratorHelperSimple_vtable,
    TqJSIteratorHelper_vtable, TqJSIteratorMapHelper, TqJSIteratorMapHelper_vtable, TqJSIteratorTakeHelper,
    TqJSIteratorTakeHelper_vtable, TqJSIteratorZipHelper, TqJSIteratorZipHelper_vtable, TqJSIteratorZipKeyedHelper,
    TqJSIteratorZipKeyedHelper_vtable, TqJSListFormat, TqJSListFormat_vtable, TqJSLocale, TqJSLocale_vtable, TqJSMap,
    TqJSMapIterator, TqJSMapIterator_vtable, TqJSMap_vtable, TqJSMessageObject, TqJSMessageObject_vtable,
    TqJSModuleNamespace, TqJSModuleNamespace_vtable, TqJSNumberFormat, TqJSNumberFormat_vtable, TqJSObject,
    TqJSObjectWithEmbedderSlots, TqJSObjectWithEmbedderSlots_vtable, TqJSObject_vtable, TqJSPluralRules,
    TqJSPluralRules_vtable, TqJSPrimitiveWrapper, TqJSPrimitiveWrapper_vtable, TqJSPromise, TqJSPromise_vtable,
    TqJSProxy, TqJSProxy_vtable, TqJSRabGsabDataView, TqJSRabGsabDataView_vtable, TqJSRawJson, TqJSRawJson_vtable,
    TqJSReceiver, TqJSReceiver_vtable, TqJSRegExp, TqJSRegExpStringIterator, TqJSRegExpStringIterator_vtable,
    TqJSRegExp_vtable, TqJSRelativeTimeFormat, TqJSRelativeTimeFormat_vtable, TqJSSegmentIterator,
    TqJSSegmentIterator_vtable, TqJSSegmenter, TqJSSegmenter_vtable, TqJSSegments, TqJSSegments_vtable, TqJSSet,
    TqJSSetIterator, TqJSSetIterator_vtable, TqJSSet_vtable, TqJSShadowRealm, TqJSShadowRealm_vtable,
    TqJSSpecialObject, TqJSSpecialObject_vtable, TqJSStringIterator, TqJSStringIterator_vtable,
    TqJSSyncDisposableStack, TqJSSyncDisposableStack_vtable, TqJSTemporalDuration, TqJSTemporalDuration_vtable,
    TqJSTemporalInstant, TqJSTemporalInstant_vtable, TqJSTemporalPlainDate, TqJSTemporalPlainDateTime,
    TqJSTemporalPlainDateTime_vtable, TqJSTemporalPlainDate_vtable, TqJSTemporalPlainMonthDay,
    TqJSTemporalPlainMonthDay_vtable, TqJSTemporalPlainTime, TqJSTemporalPlainTime_vtable, TqJSTemporalPlainYearMonth,
    TqJSTemporalPlainYearMonth_vtable, TqJSTemporalZonedDateTime, TqJSTemporalZonedDateTime_vtable, TqJSTypedArray,
    TqJSTypedArray_vtable, TqJSV8BreakIterator, TqJSV8BreakIterator_vtable, TqJSValidIteratorWrapper,
    TqJSValidIteratorWrapper_vtable, TqJSWeakCollection, TqJSWeakCollection_vtable, TqJSWeakMap, TqJSWeakMap_vtable,
    TqJSWeakRef, TqJSWeakRef_vtable, TqJSWeakSet, TqJSWeakSet_vtable, TqJSWrappedFunction, TqJSWrappedFunction_vtable,
    TqMap, TqMap_vtable, TqMegaDomHandler, TqMegaDomHandler_vtable, TqMicrotask, TqMicrotask_vtable, TqModule,
    TqModuleRequest, TqModuleRequest_vtable, TqModule_vtable, TqName, TqName_vtable, TqObjectBoilerplateDescription,
    TqObjectBoilerplateDescription_vtable, TqObjectTemplateInfo, TqObjectTemplateInfo_vtable, TqOddball,
    TqOddball_vtable, TqOnHeapBasicBlockProfilerData, TqOnHeapBasicBlockProfilerData_vtable, TqPreparseData,
    TqPreparseData_vtable, TqPrimitiveHeapObject, TqPrimitiveHeapObject_vtable, TqPromiseCapability,
    TqPromiseCapability_vtable, TqPromiseFulfillReactionJobTask, TqPromiseFulfillReactionJobTask_vtable,
    TqPromiseReaction, TqPromiseReactionJobTask, TqPromiseReactionJobTask_vtable, TqPromiseReaction_vtable,
    TqPromiseRejectReactionJobTask, TqPromiseRejectReactionJobTask_vtable, TqPromiseResolveThenableJobTask,
    TqPromiseResolveThenableJobTask_vtable, TqPropertyArray, TqPropertyArray_vtable, TqPropertyCell,
    TqPropertyCell_vtable, TqPropertyDescriptorObject, TqPropertyDescriptorObject_vtable, TqProtectedFixedArray,
    TqProtectedFixedArray_vtable, TqProtectedWeakFixedArray, TqProtectedWeakFixedArray_vtable, TqPrototypeInfo,
    TqPrototypeInfo_vtable, TqPrototypeSharedClosureInfo, TqPrototypeSharedClosureInfo_vtable,
    TqRegExpBoilerplateDescription, TqRegExpBoilerplateDescription_vtable, TqRegExpData, TqRegExpDataWrapper,
    TqRegExpDataWrapper_vtable, TqRegExpData_vtable, TqRegExpMatchInfo, TqRegExpMatchInfo_vtable, TqScopeInfo,
    TqScopeInfo_vtable, TqScript, TqScriptContextTable, TqScriptContextTable_vtable, TqScriptOrModule,
    TqScriptOrModule_vtable, TqScript_vtable, TqSeqOneByteString, TqSeqOneByteString_vtable, TqSeqTwoByteString,
    TqSeqTwoByteString_vtable, TqSharedFunctionInfo, TqSharedFunctionInfoWrapper, TqSharedFunctionInfoWrapper_vtable,
    TqSharedFunctionInfo_vtable, TqSlicedString, TqSlicedString_vtable, TqSloppyArgumentsElements,
    TqSloppyArgumentsElements_vtable, TqSmallOrderedHashMap, TqSmallOrderedHashMap_vtable, TqSmallOrderedHashSet,
    TqSmallOrderedHashSet_vtable, TqSmallOrderedHashTable, TqSmallOrderedHashTable_vtable,
    TqSmallOrderedNameDictionary, TqSmallOrderedNameDictionary_vtable, TqSortState, TqSortState_vtable,
    TqSourceTextModule, TqSourceTextModuleInfoEntry, TqSourceTextModuleInfoEntry_vtable, TqSourceTextModule_vtable,
    TqStackFrameInfo, TqStackFrameInfo_vtable, TqStackTraceInfo, TqStackTraceInfo_vtable, TqString, TqString_vtable,
    TqStruct, TqStruct_vtable, TqSwissNameDictionary, TqSwissNameDictionary_vtable, TqSymbol, TqSymbol_vtable,
    TqSyntheticModule, TqSyntheticModule_vtable, TqTemplateInfo, TqTemplateInfoWithProperties,
    TqTemplateInfoWithProperties_vtable, TqTemplateInfo_vtable, TqTemplateObjectDescription,
    TqTemplateObjectDescription_vtable, TqThinString, TqThinString_vtable, TqTrustedByteArray,
    TqTrustedByteArray_vtable, TqTrustedFixedArray, TqTrustedFixedArrayBase, TqTrustedFixedArrayBase_vtable,
    TqTrustedFixedArray_vtable, TqTrustedForeign, TqTrustedForeign_vtable, TqTrustedObject, TqTrustedObject_vtable,
    TqTrustedWeakFixedArray, TqTrustedWeakFixedArray_vtable, TqTurbofanBitsetType, TqTurbofanBitsetType_vtable,
    TqTurbofanHeapConstantType, TqTurbofanHeapConstantType_vtable, TqTurbofanOtherNumberConstantType,
    TqTurbofanOtherNumberConstantType_vtable, TqTurbofanRangeType, TqTurbofanRangeType_vtable, TqTurbofanType,
    TqTurbofanType_vtable, TqTurbofanUnionType, TqTurbofanUnionType_vtable, TqTurboshaftFloat64RangeType,
    TqTurboshaftFloat64RangeType_vtable, TqTurboshaftFloat64SetType, TqTurboshaftFloat64SetType_vtable,
    TqTurboshaftFloat64Type, TqTurboshaftFloat64Type_vtable, TqTurboshaftType, TqTurboshaftType_vtable,
    TqTurboshaftWord32RangeType, TqTurboshaftWord32RangeType_vtable, TqTurboshaftWord32SetType,
    TqTurboshaftWord32SetType_vtable, TqTurboshaftWord32Type, TqTurboshaftWord32Type_vtable,
    TqTurboshaftWord64RangeType, TqTurboshaftWord64RangeType_vtable, TqTurboshaftWord64SetType,
    TqTurboshaftWord64SetType_vtable, TqTurboshaftWord64Type, TqTurboshaftWord64Type_vtable, TqUncompiledData,
    TqUncompiledDataWithPreparseData, TqUncompiledDataWithPreparseDataAndJob,
    TqUncompiledDataWithPreparseDataAndJob_vtable, TqUncompiledDataWithPreparseData_vtable,
    TqUncompiledDataWithoutPreparseData, TqUncompiledDataWithoutPreparseDataWithJob,
    TqUncompiledDataWithoutPreparseDataWithJob_vtable, TqUncompiledDataWithoutPreparseData_vtable,
    TqUncompiledData_vtable, TqUninitializedHeapNumber, TqUninitializedHeapNumber_vtable, TqWasmArray,
    TqWasmArray_vtable, TqWasmCapiFunctionData, TqWasmCapiFunctionData_vtable, TqWasmContinuationObject,
    TqWasmContinuationObject_vtable, TqWasmCustomMap, TqWasmCustomMapWrapper, TqWasmCustomMapWrapper_vtable,
    TqWasmCustomMap_vtable, TqWasmExceptionTag, TqWasmExceptionTag_vtable, TqWasmExportedFunctionData,
    TqWasmExportedFunctionData_vtable, TqWasmFastApiCallData, TqWasmFastApiCallData_vtable, TqWasmFuncRef,
    TqWasmFuncRef_vtable, TqWasmFunctionData, TqWasmFunctionData_vtable, TqWasmGlobalObject, TqWasmGlobalObject_vtable,
    TqWasmImportData, TqWasmImportData_vtable, TqWasmInstanceObject, TqWasmInstanceObject_vtable,
    TqWasmInternalFunction, TqWasmInternalFunction_vtable, TqWasmMemoryObject, TqWasmMemoryObject_vtable,
    TqWasmModuleObject, TqWasmModuleObject_vtable, TqWasmObject, TqWasmObject_vtable, TqWasmResumeData,
    TqWasmResumeData_vtable, TqWasmStackObject, TqWasmStackObject_vtable, TqWasmStringViewIter,
    TqWasmStringViewIter_vtable, TqWasmStruct, TqWasmStruct_vtable, TqWasmSuspenderObject,
    TqWasmSuspenderObject_vtable, TqWasmSuspendingObject, TqWasmSuspendingObject_vtable, TqWasmTableObject,
    TqWasmTableObject_vtable, TqWasmTagObject, TqWasmTagObject_vtable, TqWasmTypeInfo, TqWasmTypeInfo_vtable,
    TqWeakArrayList, TqWeakArrayList_vtable, TqWeakCell, TqWeakCell_vtable, TqWeakFixedArray, TqWeakFixedArray_vtable,
    TqWeakHomomorphicFixedArray, TqWeakHomomorphicFixedArray_vtable,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_0e67_a0e67, __Cr_unique_ptr_30c3_c30c3, unique_ptr_5d6f,
    unique_ptr_ObjectPropertiesResult, unique_ptr_ObjectProperty, unique_ptr_StackFrameResult,
    unique_ptr_StructProperty, unique_ptr_TqAccessCheckInfo, unique_ptr_TqAccessorInfo,
    unique_ptr_TqAliasedArgumentsEntry, unique_ptr_TqArrayBoilerplateDescription, unique_ptr_TqArrayList,
    unique_ptr_TqAsyncGeneratorRequest, unique_ptr_TqAsyncResumeTask, unique_ptr_TqAtomRegExpData,
    unique_ptr_TqBreakPoint, unique_ptr_TqBreakPointInfo, unique_ptr_TqByteArray, unique_ptr_TqBytecodeArray,
    unique_ptr_TqBytecodeWrapper, unique_ptr_TqCallSiteInfo, unique_ptr_TqCallableTask, unique_ptr_TqCallbackTask,
    unique_ptr_TqCell, unique_ptr_TqClassBoilerplate, unique_ptr_TqClosureFeedbackCellArray, unique_ptr_TqConsString,
    unique_ptr_TqContext, unique_ptr_TqContextCell, unique_ptr_TqCoverageInfo, unique_ptr_TqCppGCManagedBase,
    unique_ptr_TqCppHeapExternalObject, unique_ptr_TqDataHandler, unique_ptr_TqDebugInfo,
    unique_ptr_TqDebugScriptScopeInfo, unique_ptr_TqDescriptorArray, unique_ptr_TqDictionaryTemplateInfo,
    unique_ptr_TqEmbedderDataArray, unique_ptr_TqEnumCache, unique_ptr_TqErrorStackData,
    unique_ptr_TqExposedTrustedObject, unique_ptr_TqExternalOneByteString, unique_ptr_TqExternalTwoByteString,
    unique_ptr_TqFeedbackCell, unique_ptr_TqFeedbackMetadata, unique_ptr_TqFeedbackVector, unique_ptr_TqFixedArray,
    unique_ptr_TqFixedArrayBase, unique_ptr_TqFixedDoubleArray, unique_ptr_TqForInEnumeratorHolder,
    unique_ptr_TqForeign, unique_ptr_TqFunctionTemplateInfo, unique_ptr_TqFunctionTemplateRareData,
    unique_ptr_TqHeapNumber, unique_ptr_TqHeapObject, unique_ptr_TqInterceptorInfo, unique_ptr_TqInterpreterData,
    unique_ptr_TqIrRegExpData, unique_ptr_TqJSAPIObjectWithEmbedderSlots, unique_ptr_TqJSArgumentsObject,
    unique_ptr_TqJSArray, unique_ptr_TqJSArrayBuffer, unique_ptr_TqJSArrayBufferView, unique_ptr_TqJSArrayIterator,
    unique_ptr_TqJSAsyncDisposableStack, unique_ptr_TqJSAsyncFromSyncIterator, unique_ptr_TqJSAsyncFunctionObject,
    unique_ptr_TqJSAsyncGeneratorObject, unique_ptr_TqJSBoundFunction, unique_ptr_TqJSCollator,
    unique_ptr_TqJSCollection, unique_ptr_TqJSCollectionIterator, unique_ptr_TqJSCustomElementsObject,
    unique_ptr_TqJSDataView, unique_ptr_TqJSDataViewOrRabGsabDataView, unique_ptr_TqJSDate,
    unique_ptr_TqJSDateTimeFormat, unique_ptr_TqJSDeferredModuleNamespace, unique_ptr_TqJSDetachedTypedArray,
    unique_ptr_TqJSDisplayNames, unique_ptr_TqJSDisposableStackBase, unique_ptr_TqJSDurationFormat,
    unique_ptr_TqJSExternalObject, unique_ptr_TqJSFinalizationRegistry, unique_ptr_TqJSFunction,
    unique_ptr_TqJSFunctionWithPrototype, unique_ptr_TqJSFunctionWithoutPrototype, unique_ptr_TqJSGeneratorObject,
    unique_ptr_TqJSGlobalObject, unique_ptr_TqJSGlobalProxy, unique_ptr_TqJSIteratorConcatHelper,
    unique_ptr_TqJSIteratorDropHelper, unique_ptr_TqJSIteratorFilterHelper, unique_ptr_TqJSIteratorFlatMapHelper,
    unique_ptr_TqJSIteratorHelper, unique_ptr_TqJSIteratorHelperSimple, unique_ptr_TqJSIteratorMapHelper,
    unique_ptr_TqJSIteratorTakeHelper, unique_ptr_TqJSIteratorZipHelper, unique_ptr_TqJSIteratorZipKeyedHelper,
    unique_ptr_TqJSListFormat, unique_ptr_TqJSLocale, unique_ptr_TqJSMap, unique_ptr_TqJSMapIterator,
    unique_ptr_TqJSMessageObject, unique_ptr_TqJSModuleNamespace, unique_ptr_TqJSNumberFormat, unique_ptr_TqJSObject,
    unique_ptr_TqJSObjectWithEmbedderSlots, unique_ptr_TqJSPluralRules, unique_ptr_TqJSPrimitiveWrapper,
    unique_ptr_TqJSPromise, unique_ptr_TqJSProxy, unique_ptr_TqJSRabGsabDataView, unique_ptr_TqJSRawJson,
    unique_ptr_TqJSReceiver, unique_ptr_TqJSRegExp, unique_ptr_TqJSRegExpStringIterator,
    unique_ptr_TqJSRelativeTimeFormat, unique_ptr_TqJSSegmentIterator, unique_ptr_TqJSSegmenter,
    unique_ptr_TqJSSegments, unique_ptr_TqJSSet, unique_ptr_TqJSSetIterator, unique_ptr_TqJSShadowRealm,
    unique_ptr_TqJSSpecialObject, unique_ptr_TqJSStringIterator, unique_ptr_TqJSSyncDisposableStack,
    unique_ptr_TqJSTemporalDuration, unique_ptr_TqJSTemporalInstant, unique_ptr_TqJSTemporalPlainDate,
    unique_ptr_TqJSTemporalPlainDateTime, unique_ptr_TqJSTemporalPlainMonthDay, unique_ptr_TqJSTemporalPlainTime,
    unique_ptr_TqJSTemporalPlainYearMonth, unique_ptr_TqJSTemporalZonedDateTime, unique_ptr_TqJSTypedArray,
    unique_ptr_TqJSV8BreakIterator, unique_ptr_TqJSValidIteratorWrapper, unique_ptr_TqJSWeakCollection,
    unique_ptr_TqJSWeakMap, unique_ptr_TqJSWeakRef, unique_ptr_TqJSWeakSet, unique_ptr_TqJSWrappedFunction,
    unique_ptr_TqMap, unique_ptr_TqMegaDomHandler, unique_ptr_TqMicrotask, unique_ptr_TqModule,
    unique_ptr_TqModuleRequest, unique_ptr_TqName, unique_ptr_TqObject, unique_ptr_TqObjectBoilerplateDescription,
    unique_ptr_TqObjectTemplateInfo, unique_ptr_TqOddball, unique_ptr_TqOnHeapBasicBlockProfilerData,
    unique_ptr_TqPreparseData, unique_ptr_TqPrimitiveHeapObject, unique_ptr_TqPromiseCapability,
    unique_ptr_TqPromiseFulfillReactionJobTask, unique_ptr_TqPromiseReaction, unique_ptr_TqPromiseReactionJobTask,
    unique_ptr_TqPromiseRejectReactionJobTask, unique_ptr_TqPromiseResolveThenableJobTask, unique_ptr_TqPropertyArray,
    unique_ptr_TqPropertyCell, unique_ptr_TqPropertyDescriptorObject, unique_ptr_TqProtectedFixedArray,
    unique_ptr_TqProtectedWeakFixedArray, unique_ptr_TqPrototypeInfo, unique_ptr_TqPrototypeSharedClosureInfo,
    unique_ptr_TqRegExpBoilerplateDescription, unique_ptr_TqRegExpData, unique_ptr_TqRegExpDataWrapper,
    unique_ptr_TqRegExpMatchInfo, unique_ptr_TqScopeInfo, unique_ptr_TqScript, unique_ptr_TqScriptContextTable,
    unique_ptr_TqScriptOrModule, unique_ptr_TqSeqOneByteString, unique_ptr_TqSeqTwoByteString,
    unique_ptr_TqSharedFunctionInfo, unique_ptr_TqSharedFunctionInfoWrapper, unique_ptr_TqSlicedString,
    unique_ptr_TqSloppyArgumentsElements, unique_ptr_TqSmallOrderedHashMap, unique_ptr_TqSmallOrderedHashSet,
    unique_ptr_TqSmallOrderedHashTable, unique_ptr_TqSmallOrderedNameDictionary, unique_ptr_TqSortState,
    unique_ptr_TqSourceTextModule, unique_ptr_TqSourceTextModuleInfoEntry, unique_ptr_TqStackFrameInfo,
    unique_ptr_TqStackTraceInfo, unique_ptr_TqString, unique_ptr_TqStruct, unique_ptr_TqSwissNameDictionary,
    unique_ptr_TqSymbol, unique_ptr_TqSyntheticModule, unique_ptr_TqTemplateInfo,
    unique_ptr_TqTemplateInfoWithProperties, unique_ptr_TqTemplateObjectDescription, unique_ptr_TqThinString,
    unique_ptr_TqTrustedByteArray, unique_ptr_TqTrustedFixedArray, unique_ptr_TqTrustedFixedArrayBase,
    unique_ptr_TqTrustedForeign, unique_ptr_TqTrustedObject, unique_ptr_TqTrustedWeakFixedArray,
    unique_ptr_TqTurbofanBitsetType, unique_ptr_TqTurbofanHeapConstantType, unique_ptr_TqTurbofanRangeType,
    unique_ptr_TqTurbofanType, unique_ptr_TqTurbofanUnionType, unique_ptr_TqTurboshaftFloat64RangeType,
    unique_ptr_TqTurboshaftFloat64SetType, unique_ptr_TqTurboshaftFloat64Type, unique_ptr_TqTurboshaftType,
    unique_ptr_TqTurboshaftWord32RangeType, unique_ptr_TqTurboshaftWord32SetType, unique_ptr_TqTurboshaftWord32Type,
    unique_ptr_TqTurboshaftWord64RangeType, unique_ptr_TqTurboshaftWord64SetType, unique_ptr_TqTurboshaftWord64Type,
    unique_ptr_TqUncompiledData, unique_ptr_TqUncompiledDataWithPreparseData, unique_ptr_TqUninitializedHeapNumber,
    unique_ptr_TqWasmArray, unique_ptr_TqWasmCapiFunctionData, unique_ptr_TqWasmContinuationObject,
    unique_ptr_TqWasmCustomMap, unique_ptr_TqWasmCustomMapWrapper, unique_ptr_TqWasmExceptionTag,
    unique_ptr_TqWasmExportedFunctionData, unique_ptr_TqWasmFastApiCallData, unique_ptr_TqWasmFuncRef,
    unique_ptr_TqWasmFunctionData, unique_ptr_TqWasmGlobalObject, unique_ptr_TqWasmImportData,
    unique_ptr_TqWasmInstanceObject, unique_ptr_TqWasmInternalFunction, unique_ptr_TqWasmMemoryObject,
    unique_ptr_TqWasmModuleObject, unique_ptr_TqWasmObject, unique_ptr_TqWasmResumeData, unique_ptr_TqWasmStackObject,
    unique_ptr_TqWasmStringViewIter, unique_ptr_TqWasmStruct, unique_ptr_TqWasmSuspenderObject,
    unique_ptr_TqWasmSuspendingObject, unique_ptr_TqWasmTableObject, unique_ptr_TqWasmTagObject,
    unique_ptr_TqWasmTypeInfo, unique_ptr_TqWeakArrayList, unique_ptr_TqWeakCell, unique_ptr_TqWeakFixedArray,
    unique_ptr_TqWeakHomomorphicFixedArray, unique_ptr_b927, unique_ptr_cfa2,
};
use crate::lib::__vector::vector::{vector_string, vector_unique_ptr_ObjectProperty, vector_unique_ptr_StructProperty};
use crate::lib::string::basic_string;
use crate::tools::debug_helper::debug_helper::{PropertyKind, TypeCheckResult};
use crate::tools::debug_helper::debug_helper_internal::{
    ObjectPropertiesResult, ObjectProperty, StackFrameResult, StructProperty, TqObject, TqObject_vtable,
};

impl __Cr_default_delete_b7b17<ObjectPropertiesResult> {
    #[inline]
    pub unsafe fn call_ObjectPropertiesResult_ptr(self, __ptr: *mut ObjectPropertiesResult) {
        if !__ptr.is_null() {
            ObjectPropertiesResult::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<ObjectProperty> {
    #[inline]
    pub unsafe fn call_ObjectProperty_ptr(self, __ptr: *mut ObjectProperty) {
        if !__ptr.is_null() {
            ObjectProperty::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StackFrameResult> {
    #[inline]
    pub unsafe fn call_StackFrameResult_ptr(self, __ptr: *mut StackFrameResult) {
        if !__ptr.is_null() {
            StackFrameResult::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StructProperty> {
    #[inline]
    pub unsafe fn call_StructProperty_ptr(self, __ptr: *mut StructProperty) {
        if !__ptr.is_null() {
            StructProperty::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TqAccessCheckInfo> {
    #[inline]
    pub unsafe fn call_TqAccessCheckInfo_ptr(self, __ptr: *mut TqAccessCheckInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAccessCheckInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqAccessorInfo> {
    #[inline]
    pub unsafe fn call_TqAccessorInfo_ptr(self, __ptr: *mut TqAccessorInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAccessorInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqAliasedArgumentsEntry> {
    #[inline]
    pub unsafe fn call_TqAliasedArgumentsEntry_ptr(self, __ptr: *mut TqAliasedArgumentsEntry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAliasedArgumentsEntry_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqArrayBoilerplateDescription> {
    #[inline]
    pub unsafe fn call_TqArrayBoilerplateDescription_ptr(self, __ptr: *mut TqArrayBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqArrayBoilerplateDescription_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqArrayList> {
    #[inline]
    pub unsafe fn call_TqArrayList_ptr(self, __ptr: *mut TqArrayList) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqArrayList_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqAsyncGeneratorRequest> {
    #[inline]
    pub unsafe fn call_TqAsyncGeneratorRequest_ptr(self, __ptr: *mut TqAsyncGeneratorRequest) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAsyncGeneratorRequest_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqAsyncResumeTask> {
    #[inline]
    pub unsafe fn call_TqAsyncResumeTask_ptr(self, __ptr: *mut TqAsyncResumeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAsyncResumeTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqAtomRegExpData> {
    #[inline]
    pub unsafe fn call_TqAtomRegExpData_ptr(self, __ptr: *mut TqAtomRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAtomRegExpData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqBreakPoint> {
    #[inline]
    pub unsafe fn call_TqBreakPoint_ptr(self, __ptr: *mut TqBreakPoint) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBreakPoint_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqBreakPointInfo> {
    #[inline]
    pub unsafe fn call_TqBreakPointInfo_ptr(self, __ptr: *mut TqBreakPointInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBreakPointInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqByteArray> {
    #[inline]
    pub unsafe fn call_TqByteArray_ptr(self, __ptr: *mut TqByteArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqByteArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqBytecodeArray> {
    #[inline]
    pub unsafe fn call_TqBytecodeArray_ptr(self, __ptr: *mut TqBytecodeArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBytecodeArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqBytecodeWrapper> {
    #[inline]
    pub unsafe fn call_TqBytecodeWrapper_ptr(self, __ptr: *mut TqBytecodeWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBytecodeWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCallSiteInfo> {
    #[inline]
    pub unsafe fn call_TqCallSiteInfo_ptr(self, __ptr: *mut TqCallSiteInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallSiteInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCallableTask> {
    #[inline]
    pub unsafe fn call_TqCallableTask_ptr(self, __ptr: *mut TqCallableTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallableTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCallbackTask> {
    #[inline]
    pub unsafe fn call_TqCallbackTask_ptr(self, __ptr: *mut TqCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallbackTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCell> {
    #[inline]
    pub unsafe fn call_TqCell_ptr(self, __ptr: *mut TqCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCell_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqClassBoilerplate> {
    #[inline]
    pub unsafe fn call_TqClassBoilerplate_ptr(self, __ptr: *mut TqClassBoilerplate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqClassBoilerplate_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqClosureFeedbackCellArray> {
    #[inline]
    pub unsafe fn call_TqClosureFeedbackCellArray_ptr(self, __ptr: *mut TqClosureFeedbackCellArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqClosureFeedbackCellArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqConsString> {
    #[inline]
    pub unsafe fn call_TqConsString_ptr(self, __ptr: *mut TqConsString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqConsString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqContext> {
    #[inline]
    pub unsafe fn call_TqContext_ptr(self, __ptr: *mut TqContext) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqContext_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqContextCell> {
    #[inline]
    pub unsafe fn call_TqContextCell_ptr(self, __ptr: *mut TqContextCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqContextCell_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCoverageInfo> {
    #[inline]
    pub unsafe fn call_TqCoverageInfo_ptr(self, __ptr: *mut TqCoverageInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCoverageInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCppGCManagedBase> {
    #[inline]
    pub unsafe fn call_TqCppGCManagedBase_ptr(self, __ptr: *mut TqCppGCManagedBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCppGCManagedBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqCppHeapExternalObject> {
    #[inline]
    pub unsafe fn call_TqCppHeapExternalObject_ptr(self, __ptr: *mut TqCppHeapExternalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCppHeapExternalObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqDataHandler> {
    #[inline]
    pub unsafe fn call_TqDataHandler_ptr(self, __ptr: *mut TqDataHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDataHandler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqDebugInfo> {
    #[inline]
    pub unsafe fn call_TqDebugInfo_ptr(self, __ptr: *mut TqDebugInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDebugInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqDebugScriptScopeInfo> {
    #[inline]
    pub unsafe fn call_TqDebugScriptScopeInfo_ptr(self, __ptr: *mut TqDebugScriptScopeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDebugScriptScopeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqDescriptorArray> {
    #[inline]
    pub unsafe fn call_TqDescriptorArray_ptr(self, __ptr: *mut TqDescriptorArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDescriptorArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqDictionaryTemplateInfo> {
    #[inline]
    pub unsafe fn call_TqDictionaryTemplateInfo_ptr(self, __ptr: *mut TqDictionaryTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDictionaryTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqEmbedderDataArray> {
    #[inline]
    pub unsafe fn call_TqEmbedderDataArray_ptr(self, __ptr: *mut TqEmbedderDataArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqEmbedderDataArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqEnumCache> {
    #[inline]
    pub unsafe fn call_TqEnumCache_ptr(self, __ptr: *mut TqEnumCache) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqEnumCache_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqErrorStackData> {
    #[inline]
    pub unsafe fn call_TqErrorStackData_ptr(self, __ptr: *mut TqErrorStackData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqErrorStackData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqExposedTrustedObject> {
    #[inline]
    pub unsafe fn call_TqExposedTrustedObject_ptr(self, __ptr: *mut TqExposedTrustedObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExposedTrustedObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqExternalOneByteString> {
    #[inline]
    pub unsafe fn call_TqExternalOneByteString_ptr(self, __ptr: *mut TqExternalOneByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExternalOneByteString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqExternalTwoByteString> {
    #[inline]
    pub unsafe fn call_TqExternalTwoByteString_ptr(self, __ptr: *mut TqExternalTwoByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExternalTwoByteString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFeedbackCell> {
    #[inline]
    pub unsafe fn call_TqFeedbackCell_ptr(self, __ptr: *mut TqFeedbackCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackCell_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFeedbackMetadata> {
    #[inline]
    pub unsafe fn call_TqFeedbackMetadata_ptr(self, __ptr: *mut TqFeedbackMetadata) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackMetadata_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFeedbackVector> {
    #[inline]
    pub unsafe fn call_TqFeedbackVector_ptr(self, __ptr: *mut TqFeedbackVector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackVector_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFixedArray> {
    #[inline]
    pub unsafe fn call_TqFixedArray_ptr(self, __ptr: *mut TqFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFixedArrayBase> {
    #[inline]
    pub unsafe fn call_TqFixedArrayBase_ptr(self, __ptr: *mut TqFixedArrayBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedArrayBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFixedDoubleArray> {
    #[inline]
    pub unsafe fn call_TqFixedDoubleArray_ptr(self, __ptr: *mut TqFixedDoubleArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedDoubleArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqForInEnumeratorHolder> {
    #[inline]
    pub unsafe fn call_TqForInEnumeratorHolder_ptr(self, __ptr: *mut TqForInEnumeratorHolder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqForInEnumeratorHolder_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqForeign> {
    #[inline]
    pub unsafe fn call_TqForeign_ptr(self, __ptr: *mut TqForeign) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqForeign_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFunctionTemplateInfo> {
    #[inline]
    pub unsafe fn call_TqFunctionTemplateInfo_ptr(self, __ptr: *mut TqFunctionTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFunctionTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqFunctionTemplateRareData> {
    #[inline]
    pub unsafe fn call_TqFunctionTemplateRareData_ptr(self, __ptr: *mut TqFunctionTemplateRareData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFunctionTemplateRareData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqHeapNumber> {
    #[inline]
    pub unsafe fn call_TqHeapNumber_ptr(self, __ptr: *mut TqHeapNumber) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqHeapNumber_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqHeapObject> {
    #[inline]
    pub unsafe fn call_TqHeapObject_ptr(self, __ptr: *mut TqHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqHeapObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqInterceptorInfo> {
    #[inline]
    pub unsafe fn call_TqInterceptorInfo_ptr(self, __ptr: *mut TqInterceptorInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqInterceptorInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqInterpreterData> {
    #[inline]
    pub unsafe fn call_TqInterpreterData_ptr(self, __ptr: *mut TqInterpreterData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqInterpreterData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqIrRegExpData> {
    #[inline]
    pub unsafe fn call_TqIrRegExpData_ptr(self, __ptr: *mut TqIrRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqIrRegExpData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSAPIObjectWithEmbedderSlots> {
    #[inline]
    pub unsafe fn call_TqJSAPIObjectWithEmbedderSlots_ptr(self, __ptr: *mut TqJSAPIObjectWithEmbedderSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAPIObjectWithEmbedderSlots_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSArgumentsObject> {
    #[inline]
    pub unsafe fn call_TqJSArgumentsObject_ptr(self, __ptr: *mut TqJSArgumentsObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArgumentsObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSArray> {
    #[inline]
    pub unsafe fn call_TqJSArray_ptr(self, __ptr: *mut TqJSArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSArrayBuffer> {
    #[inline]
    pub unsafe fn call_TqJSArrayBuffer_ptr(self, __ptr: *mut TqJSArrayBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSArrayBufferView> {
    #[inline]
    pub unsafe fn call_TqJSArrayBufferView_ptr(self, __ptr: *mut TqJSArrayBufferView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayBufferView_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSArrayIterator> {
    #[inline]
    pub unsafe fn call_TqJSArrayIterator_ptr(self, __ptr: *mut TqJSArrayIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSAsyncDisposableStack> {
    #[inline]
    pub unsafe fn call_TqJSAsyncDisposableStack_ptr(self, __ptr: *mut TqJSAsyncDisposableStack) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncDisposableStack_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSAsyncFromSyncIterator> {
    #[inline]
    pub unsafe fn call_TqJSAsyncFromSyncIterator_ptr(self, __ptr: *mut TqJSAsyncFromSyncIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncFromSyncIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSAsyncFunctionObject> {
    #[inline]
    pub unsafe fn call_TqJSAsyncFunctionObject_ptr(self, __ptr: *mut TqJSAsyncFunctionObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncFunctionObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSAsyncGeneratorObject> {
    #[inline]
    pub unsafe fn call_TqJSAsyncGeneratorObject_ptr(self, __ptr: *mut TqJSAsyncGeneratorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncGeneratorObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSBoundFunction> {
    #[inline]
    pub unsafe fn call_TqJSBoundFunction_ptr(self, __ptr: *mut TqJSBoundFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSBoundFunction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSCollator> {
    #[inline]
    pub unsafe fn call_TqJSCollator_ptr(self, __ptr: *mut TqJSCollator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSCollection> {
    #[inline]
    pub unsafe fn call_TqJSCollection_ptr(self, __ptr: *mut TqJSCollection) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollection_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSCollectionIterator> {
    #[inline]
    pub unsafe fn call_TqJSCollectionIterator_ptr(self, __ptr: *mut TqJSCollectionIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollectionIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSCustomElementsObject> {
    #[inline]
    pub unsafe fn call_TqJSCustomElementsObject_ptr(self, __ptr: *mut TqJSCustomElementsObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCustomElementsObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDataView> {
    #[inline]
    pub unsafe fn call_TqJSDataView_ptr(self, __ptr: *mut TqJSDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDataView_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDataViewOrRabGsabDataView> {
    #[inline]
    pub unsafe fn call_TqJSDataViewOrRabGsabDataView_ptr(self, __ptr: *mut TqJSDataViewOrRabGsabDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDataViewOrRabGsabDataView_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDate> {
    #[inline]
    pub unsafe fn call_TqJSDate_ptr(self, __ptr: *mut TqJSDate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDate_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDateTimeFormat> {
    #[inline]
    pub unsafe fn call_TqJSDateTimeFormat_ptr(self, __ptr: *mut TqJSDateTimeFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDateTimeFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDeferredModuleNamespace> {
    #[inline]
    pub unsafe fn call_TqJSDeferredModuleNamespace_ptr(self, __ptr: *mut TqJSDeferredModuleNamespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDeferredModuleNamespace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDetachedTypedArray> {
    #[inline]
    pub unsafe fn call_TqJSDetachedTypedArray_ptr(self, __ptr: *mut TqJSDetachedTypedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDetachedTypedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDisplayNames> {
    #[inline]
    pub unsafe fn call_TqJSDisplayNames_ptr(self, __ptr: *mut TqJSDisplayNames) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDisplayNames_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDisposableStackBase> {
    #[inline]
    pub unsafe fn call_TqJSDisposableStackBase_ptr(self, __ptr: *mut TqJSDisposableStackBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDisposableStackBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSDurationFormat> {
    #[inline]
    pub unsafe fn call_TqJSDurationFormat_ptr(self, __ptr: *mut TqJSDurationFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDurationFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSExternalObject> {
    #[inline]
    pub unsafe fn call_TqJSExternalObject_ptr(self, __ptr: *mut TqJSExternalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSExternalObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSFinalizationRegistry> {
    #[inline]
    pub unsafe fn call_TqJSFinalizationRegistry_ptr(self, __ptr: *mut TqJSFinalizationRegistry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFinalizationRegistry_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSFunction> {
    #[inline]
    pub unsafe fn call_TqJSFunction_ptr(self, __ptr: *mut TqJSFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline]
    pub unsafe fn call_TqJSFunctionOrBoundFunctionOrWrappedFunction_ptr(
        self,
        __ptr: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionOrBoundFunctionOrWrappedFunction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSFunctionWithPrototype> {
    #[inline]
    pub unsafe fn call_TqJSFunctionWithPrototype_ptr(self, __ptr: *mut TqJSFunctionWithPrototype) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionWithPrototype_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSFunctionWithoutPrototype> {
    #[inline]
    pub unsafe fn call_TqJSFunctionWithoutPrototype_ptr(self, __ptr: *mut TqJSFunctionWithoutPrototype) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionWithoutPrototype_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSGeneratorObject> {
    #[inline]
    pub unsafe fn call_TqJSGeneratorObject_ptr(self, __ptr: *mut TqJSGeneratorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGeneratorObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSGlobalObject> {
    #[inline]
    pub unsafe fn call_TqJSGlobalObject_ptr(self, __ptr: *mut TqJSGlobalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGlobalObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSGlobalProxy> {
    #[inline]
    pub unsafe fn call_TqJSGlobalProxy_ptr(self, __ptr: *mut TqJSGlobalProxy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGlobalProxy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorConcatHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorConcatHelper_ptr(self, __ptr: *mut TqJSIteratorConcatHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorConcatHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorDropHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorDropHelper_ptr(self, __ptr: *mut TqJSIteratorDropHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorDropHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorFilterHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorFilterHelper_ptr(self, __ptr: *mut TqJSIteratorFilterHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorFilterHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorFlatMapHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorFlatMapHelper_ptr(self, __ptr: *mut TqJSIteratorFlatMapHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorFlatMapHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorHelper_ptr(self, __ptr: *mut TqJSIteratorHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorHelperSimple> {
    #[inline]
    pub unsafe fn call_TqJSIteratorHelperSimple_ptr(self, __ptr: *mut TqJSIteratorHelperSimple) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorHelperSimple_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorMapHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorMapHelper_ptr(self, __ptr: *mut TqJSIteratorMapHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorMapHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorTakeHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorTakeHelper_ptr(self, __ptr: *mut TqJSIteratorTakeHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorTakeHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorZipHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorZipHelper_ptr(self, __ptr: *mut TqJSIteratorZipHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorZipHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSIteratorZipKeyedHelper> {
    #[inline]
    pub unsafe fn call_TqJSIteratorZipKeyedHelper_ptr(self, __ptr: *mut TqJSIteratorZipKeyedHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorZipKeyedHelper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSListFormat> {
    #[inline]
    pub unsafe fn call_TqJSListFormat_ptr(self, __ptr: *mut TqJSListFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSListFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSLocale> {
    #[inline]
    pub unsafe fn call_TqJSLocale_ptr(self, __ptr: *mut TqJSLocale) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSLocale_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSMap> {
    #[inline]
    pub unsafe fn call_TqJSMap_ptr(self, __ptr: *mut TqJSMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSMapIterator> {
    #[inline]
    pub unsafe fn call_TqJSMapIterator_ptr(self, __ptr: *mut TqJSMapIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMapIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSMessageObject> {
    #[inline]
    pub unsafe fn call_TqJSMessageObject_ptr(self, __ptr: *mut TqJSMessageObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMessageObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSModuleNamespace> {
    #[inline]
    pub unsafe fn call_TqJSModuleNamespace_ptr(self, __ptr: *mut TqJSModuleNamespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSModuleNamespace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSNumberFormat> {
    #[inline]
    pub unsafe fn call_TqJSNumberFormat_ptr(self, __ptr: *mut TqJSNumberFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSNumberFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSObject> {
    #[inline]
    pub unsafe fn call_TqJSObject_ptr(self, __ptr: *mut TqJSObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSObjectWithEmbedderSlots> {
    #[inline]
    pub unsafe fn call_TqJSObjectWithEmbedderSlots_ptr(self, __ptr: *mut TqJSObjectWithEmbedderSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSObjectWithEmbedderSlots_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSPluralRules> {
    #[inline]
    pub unsafe fn call_TqJSPluralRules_ptr(self, __ptr: *mut TqJSPluralRules) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPluralRules_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSPrimitiveWrapper> {
    #[inline]
    pub unsafe fn call_TqJSPrimitiveWrapper_ptr(self, __ptr: *mut TqJSPrimitiveWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPrimitiveWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSPromise> {
    #[inline]
    pub unsafe fn call_TqJSPromise_ptr(self, __ptr: *mut TqJSPromise) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPromise_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSProxy> {
    #[inline]
    pub unsafe fn call_TqJSProxy_ptr(self, __ptr: *mut TqJSProxy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSProxy_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSRabGsabDataView> {
    #[inline]
    pub unsafe fn call_TqJSRabGsabDataView_ptr(self, __ptr: *mut TqJSRabGsabDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRabGsabDataView_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSRawJson> {
    #[inline]
    pub unsafe fn call_TqJSRawJson_ptr(self, __ptr: *mut TqJSRawJson) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRawJson_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSReceiver> {
    #[inline]
    pub unsafe fn call_TqJSReceiver_ptr(self, __ptr: *mut TqJSReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSReceiver_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSRegExp> {
    #[inline]
    pub unsafe fn call_TqJSRegExp_ptr(self, __ptr: *mut TqJSRegExp) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRegExp_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSRegExpStringIterator> {
    #[inline]
    pub unsafe fn call_TqJSRegExpStringIterator_ptr(self, __ptr: *mut TqJSRegExpStringIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRegExpStringIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSRelativeTimeFormat> {
    #[inline]
    pub unsafe fn call_TqJSRelativeTimeFormat_ptr(self, __ptr: *mut TqJSRelativeTimeFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRelativeTimeFormat_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSegmentIterator> {
    #[inline]
    pub unsafe fn call_TqJSSegmentIterator_ptr(self, __ptr: *mut TqJSSegmentIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmentIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSegmenter> {
    #[inline]
    pub unsafe fn call_TqJSSegmenter_ptr(self, __ptr: *mut TqJSSegmenter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmenter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSegments> {
    #[inline]
    pub unsafe fn call_TqJSSegments_ptr(self, __ptr: *mut TqJSSegments) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegments_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSet> {
    #[inline]
    pub unsafe fn call_TqJSSet_ptr(self, __ptr: *mut TqJSSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSet_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSetIterator> {
    #[inline]
    pub unsafe fn call_TqJSSetIterator_ptr(self, __ptr: *mut TqJSSetIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSetIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSShadowRealm> {
    #[inline]
    pub unsafe fn call_TqJSShadowRealm_ptr(self, __ptr: *mut TqJSShadowRealm) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSShadowRealm_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSpecialObject> {
    #[inline]
    pub unsafe fn call_TqJSSpecialObject_ptr(self, __ptr: *mut TqJSSpecialObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSpecialObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSStringIterator> {
    #[inline]
    pub unsafe fn call_TqJSStringIterator_ptr(self, __ptr: *mut TqJSStringIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSStringIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSSyncDisposableStack> {
    #[inline]
    pub unsafe fn call_TqJSSyncDisposableStack_ptr(self, __ptr: *mut TqJSSyncDisposableStack) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSyncDisposableStack_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalDuration> {
    #[inline]
    pub unsafe fn call_TqJSTemporalDuration_ptr(self, __ptr: *mut TqJSTemporalDuration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalDuration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalInstant> {
    #[inline]
    pub unsafe fn call_TqJSTemporalInstant_ptr(self, __ptr: *mut TqJSTemporalInstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalInstant_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalPlainDate> {
    #[inline]
    pub unsafe fn call_TqJSTemporalPlainDate_ptr(self, __ptr: *mut TqJSTemporalPlainDate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainDate_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalPlainDateTime> {
    #[inline]
    pub unsafe fn call_TqJSTemporalPlainDateTime_ptr(self, __ptr: *mut TqJSTemporalPlainDateTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainDateTime_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalPlainMonthDay> {
    #[inline]
    pub unsafe fn call_TqJSTemporalPlainMonthDay_ptr(self, __ptr: *mut TqJSTemporalPlainMonthDay) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainMonthDay_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalPlainTime> {
    #[inline]
    pub unsafe fn call_TqJSTemporalPlainTime_ptr(self, __ptr: *mut TqJSTemporalPlainTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainTime_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalPlainYearMonth> {
    #[inline]
    pub unsafe fn call_TqJSTemporalPlainYearMonth_ptr(self, __ptr: *mut TqJSTemporalPlainYearMonth) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainYearMonth_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTemporalZonedDateTime> {
    #[inline]
    pub unsafe fn call_TqJSTemporalZonedDateTime_ptr(self, __ptr: *mut TqJSTemporalZonedDateTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalZonedDateTime_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSTypedArray> {
    #[inline]
    pub unsafe fn call_TqJSTypedArray_ptr(self, __ptr: *mut TqJSTypedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTypedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSV8BreakIterator> {
    #[inline]
    pub unsafe fn call_TqJSV8BreakIterator_ptr(self, __ptr: *mut TqJSV8BreakIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSV8BreakIterator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSValidIteratorWrapper> {
    #[inline]
    pub unsafe fn call_TqJSValidIteratorWrapper_ptr(self, __ptr: *mut TqJSValidIteratorWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSValidIteratorWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSWeakCollection> {
    #[inline]
    pub unsafe fn call_TqJSWeakCollection_ptr(self, __ptr: *mut TqJSWeakCollection) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakCollection_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSWeakMap> {
    #[inline]
    pub unsafe fn call_TqJSWeakMap_ptr(self, __ptr: *mut TqJSWeakMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSWeakRef> {
    #[inline]
    pub unsafe fn call_TqJSWeakRef_ptr(self, __ptr: *mut TqJSWeakRef) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakRef_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSWeakSet> {
    #[inline]
    pub unsafe fn call_TqJSWeakSet_ptr(self, __ptr: *mut TqJSWeakSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakSet_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqJSWrappedFunction> {
    #[inline]
    pub unsafe fn call_TqJSWrappedFunction_ptr(self, __ptr: *mut TqJSWrappedFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWrappedFunction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqMap> {
    #[inline]
    pub unsafe fn call_TqMap_ptr(self, __ptr: *mut TqMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqMegaDomHandler> {
    #[inline]
    pub unsafe fn call_TqMegaDomHandler_ptr(self, __ptr: *mut TqMegaDomHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMegaDomHandler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqMicrotask> {
    #[inline]
    pub unsafe fn call_TqMicrotask_ptr(self, __ptr: *mut TqMicrotask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMicrotask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqModule> {
    #[inline]
    pub unsafe fn call_TqModule_ptr(self, __ptr: *mut TqModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqModule_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqModuleRequest> {
    #[inline]
    pub unsafe fn call_TqModuleRequest_ptr(self, __ptr: *mut TqModuleRequest) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqModuleRequest_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqName> {
    #[inline]
    pub unsafe fn call_TqName_ptr(self, __ptr: *mut TqName) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqName_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqObject> {
    #[inline]
    pub unsafe fn call_TqObject_ptr(self, __ptr: *mut TqObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqObjectBoilerplateDescription> {
    #[inline]
    pub unsafe fn call_TqObjectBoilerplateDescription_ptr(self, __ptr: *mut TqObjectBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectBoilerplateDescription_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqObjectTemplateInfo> {
    #[inline]
    pub unsafe fn call_TqObjectTemplateInfo_ptr(self, __ptr: *mut TqObjectTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqOddball> {
    #[inline]
    pub unsafe fn call_TqOddball_ptr(self, __ptr: *mut TqOddball) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqOddball_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqOnHeapBasicBlockProfilerData> {
    #[inline]
    pub unsafe fn call_TqOnHeapBasicBlockProfilerData_ptr(self, __ptr: *mut TqOnHeapBasicBlockProfilerData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqOnHeapBasicBlockProfilerData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPreparseData> {
    #[inline]
    pub unsafe fn call_TqPreparseData_ptr(self, __ptr: *mut TqPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPrimitiveHeapObject> {
    #[inline]
    pub unsafe fn call_TqPrimitiveHeapObject_ptr(self, __ptr: *mut TqPrimitiveHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrimitiveHeapObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPromiseCapability> {
    #[inline]
    pub unsafe fn call_TqPromiseCapability_ptr(self, __ptr: *mut TqPromiseCapability) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseCapability_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPromiseFulfillReactionJobTask> {
    #[inline]
    pub unsafe fn call_TqPromiseFulfillReactionJobTask_ptr(self, __ptr: *mut TqPromiseFulfillReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseFulfillReactionJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPromiseReaction> {
    #[inline]
    pub unsafe fn call_TqPromiseReaction_ptr(self, __ptr: *mut TqPromiseReaction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseReaction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPromiseReactionJobTask> {
    #[inline]
    pub unsafe fn call_TqPromiseReactionJobTask_ptr(self, __ptr: *mut TqPromiseReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseReactionJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPromiseRejectReactionJobTask> {
    #[inline]
    pub unsafe fn call_TqPromiseRejectReactionJobTask_ptr(self, __ptr: *mut TqPromiseRejectReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseRejectReactionJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPromiseResolveThenableJobTask> {
    #[inline]
    pub unsafe fn call_TqPromiseResolveThenableJobTask_ptr(self, __ptr: *mut TqPromiseResolveThenableJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseResolveThenableJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPropertyArray> {
    #[inline]
    pub unsafe fn call_TqPropertyArray_ptr(self, __ptr: *mut TqPropertyArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPropertyCell> {
    #[inline]
    pub unsafe fn call_TqPropertyCell_ptr(self, __ptr: *mut TqPropertyCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyCell_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPropertyDescriptorObject> {
    #[inline]
    pub unsafe fn call_TqPropertyDescriptorObject_ptr(self, __ptr: *mut TqPropertyDescriptorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyDescriptorObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqProtectedFixedArray> {
    #[inline]
    pub unsafe fn call_TqProtectedFixedArray_ptr(self, __ptr: *mut TqProtectedFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqProtectedFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqProtectedWeakFixedArray> {
    #[inline]
    pub unsafe fn call_TqProtectedWeakFixedArray_ptr(self, __ptr: *mut TqProtectedWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqProtectedWeakFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPrototypeInfo> {
    #[inline]
    pub unsafe fn call_TqPrototypeInfo_ptr(self, __ptr: *mut TqPrototypeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrototypeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqPrototypeSharedClosureInfo> {
    #[inline]
    pub unsafe fn call_TqPrototypeSharedClosureInfo_ptr(self, __ptr: *mut TqPrototypeSharedClosureInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrototypeSharedClosureInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqRegExpBoilerplateDescription> {
    #[inline]
    pub unsafe fn call_TqRegExpBoilerplateDescription_ptr(self, __ptr: *mut TqRegExpBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpBoilerplateDescription_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqRegExpData> {
    #[inline]
    pub unsafe fn call_TqRegExpData_ptr(self, __ptr: *mut TqRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqRegExpDataWrapper> {
    #[inline]
    pub unsafe fn call_TqRegExpDataWrapper_ptr(self, __ptr: *mut TqRegExpDataWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpDataWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqRegExpMatchInfo> {
    #[inline]
    pub unsafe fn call_TqRegExpMatchInfo_ptr(self, __ptr: *mut TqRegExpMatchInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpMatchInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqScopeInfo> {
    #[inline]
    pub unsafe fn call_TqScopeInfo_ptr(self, __ptr: *mut TqScopeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScopeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqScript> {
    #[inline]
    pub unsafe fn call_TqScript_ptr(self, __ptr: *mut TqScript) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScript_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqScriptContextTable> {
    #[inline]
    pub unsafe fn call_TqScriptContextTable_ptr(self, __ptr: *mut TqScriptContextTable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptContextTable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqScriptOrModule> {
    #[inline]
    pub unsafe fn call_TqScriptOrModule_ptr(self, __ptr: *mut TqScriptOrModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptOrModule_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSeqOneByteString> {
    #[inline]
    pub unsafe fn call_TqSeqOneByteString_ptr(self, __ptr: *mut TqSeqOneByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSeqOneByteString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSeqTwoByteString> {
    #[inline]
    pub unsafe fn call_TqSeqTwoByteString_ptr(self, __ptr: *mut TqSeqTwoByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSeqTwoByteString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSharedFunctionInfo> {
    #[inline]
    pub unsafe fn call_TqSharedFunctionInfo_ptr(self, __ptr: *mut TqSharedFunctionInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSharedFunctionInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSharedFunctionInfoWrapper> {
    #[inline]
    pub unsafe fn call_TqSharedFunctionInfoWrapper_ptr(self, __ptr: *mut TqSharedFunctionInfoWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSharedFunctionInfoWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSlicedString> {
    #[inline]
    pub unsafe fn call_TqSlicedString_ptr(self, __ptr: *mut TqSlicedString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSlicedString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSloppyArgumentsElements> {
    #[inline]
    pub unsafe fn call_TqSloppyArgumentsElements_ptr(self, __ptr: *mut TqSloppyArgumentsElements) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSloppyArgumentsElements_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSmallOrderedHashMap> {
    #[inline]
    pub unsafe fn call_TqSmallOrderedHashMap_ptr(self, __ptr: *mut TqSmallOrderedHashMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSmallOrderedHashSet> {
    #[inline]
    pub unsafe fn call_TqSmallOrderedHashSet_ptr(self, __ptr: *mut TqSmallOrderedHashSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashSet_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSmallOrderedHashTable> {
    #[inline]
    pub unsafe fn call_TqSmallOrderedHashTable_ptr(self, __ptr: *mut TqSmallOrderedHashTable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashTable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSmallOrderedNameDictionary> {
    #[inline]
    pub unsafe fn call_TqSmallOrderedNameDictionary_ptr(self, __ptr: *mut TqSmallOrderedNameDictionary) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedNameDictionary_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSortState> {
    #[inline]
    pub unsafe fn call_TqSortState_ptr(self, __ptr: *mut TqSortState) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSortState_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSourceTextModule> {
    #[inline]
    pub unsafe fn call_TqSourceTextModule_ptr(self, __ptr: *mut TqSourceTextModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSourceTextModule_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSourceTextModuleInfoEntry> {
    #[inline]
    pub unsafe fn call_TqSourceTextModuleInfoEntry_ptr(self, __ptr: *mut TqSourceTextModuleInfoEntry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSourceTextModuleInfoEntry_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqStackFrameInfo> {
    #[inline]
    pub unsafe fn call_TqStackFrameInfo_ptr(self, __ptr: *mut TqStackFrameInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStackFrameInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqStackTraceInfo> {
    #[inline]
    pub unsafe fn call_TqStackTraceInfo_ptr(self, __ptr: *mut TqStackTraceInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStackTraceInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqString> {
    #[inline]
    pub unsafe fn call_TqString_ptr(self, __ptr: *mut TqString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqStruct> {
    #[inline]
    pub unsafe fn call_TqStruct_ptr(self, __ptr: *mut TqStruct) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStruct_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSwissNameDictionary> {
    #[inline]
    pub unsafe fn call_TqSwissNameDictionary_ptr(self, __ptr: *mut TqSwissNameDictionary) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSwissNameDictionary_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSymbol> {
    #[inline]
    pub unsafe fn call_TqSymbol_ptr(self, __ptr: *mut TqSymbol) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSymbol_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqSyntheticModule> {
    #[inline]
    pub unsafe fn call_TqSyntheticModule_ptr(self, __ptr: *mut TqSyntheticModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSyntheticModule_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTemplateInfo> {
    #[inline]
    pub unsafe fn call_TqTemplateInfo_ptr(self, __ptr: *mut TqTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTemplateInfoWithProperties> {
    #[inline]
    pub unsafe fn call_TqTemplateInfoWithProperties_ptr(self, __ptr: *mut TqTemplateInfoWithProperties) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateInfoWithProperties_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTemplateObjectDescription> {
    #[inline]
    pub unsafe fn call_TqTemplateObjectDescription_ptr(self, __ptr: *mut TqTemplateObjectDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateObjectDescription_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqThinString> {
    #[inline]
    pub unsafe fn call_TqThinString_ptr(self, __ptr: *mut TqThinString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqThinString_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTrustedByteArray> {
    #[inline]
    pub unsafe fn call_TqTrustedByteArray_ptr(self, __ptr: *mut TqTrustedByteArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedByteArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTrustedFixedArray> {
    #[inline]
    pub unsafe fn call_TqTrustedFixedArray_ptr(self, __ptr: *mut TqTrustedFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn call_TqTrustedFixedArrayBase_ptr(self, __ptr: *mut TqTrustedFixedArrayBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedFixedArrayBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTrustedForeign> {
    #[inline]
    pub unsafe fn call_TqTrustedForeign_ptr(self, __ptr: *mut TqTrustedForeign) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedForeign_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTrustedObject> {
    #[inline]
    pub unsafe fn call_TqTrustedObject_ptr(self, __ptr: *mut TqTrustedObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTrustedWeakFixedArray> {
    #[inline]
    pub unsafe fn call_TqTrustedWeakFixedArray_ptr(self, __ptr: *mut TqTrustedWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedWeakFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurbofanBitsetType> {
    #[inline]
    pub unsafe fn call_TqTurbofanBitsetType_ptr(self, __ptr: *mut TqTurbofanBitsetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanBitsetType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurbofanHeapConstantType> {
    #[inline]
    pub unsafe fn call_TqTurbofanHeapConstantType_ptr(self, __ptr: *mut TqTurbofanHeapConstantType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanHeapConstantType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurbofanOtherNumberConstantType> {
    #[inline]
    pub unsafe fn call_TqTurbofanOtherNumberConstantType_ptr(self, __ptr: *mut TqTurbofanOtherNumberConstantType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanOtherNumberConstantType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurbofanRangeType> {
    #[inline]
    pub unsafe fn call_TqTurbofanRangeType_ptr(self, __ptr: *mut TqTurbofanRangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanRangeType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurbofanType> {
    #[inline]
    pub unsafe fn call_TqTurbofanType_ptr(self, __ptr: *mut TqTurbofanType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurbofanUnionType> {
    #[inline]
    pub unsafe fn call_TqTurbofanUnionType_ptr(self, __ptr: *mut TqTurbofanUnionType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanUnionType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftFloat64RangeType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftFloat64RangeType_ptr(self, __ptr: *mut TqTurboshaftFloat64RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64RangeType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftFloat64SetType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftFloat64SetType_ptr(self, __ptr: *mut TqTurboshaftFloat64SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64SetType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftFloat64Type> {
    #[inline]
    pub unsafe fn call_TqTurboshaftFloat64Type_ptr(self, __ptr: *mut TqTurboshaftFloat64Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64Type_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftType_ptr(self, __ptr: *mut TqTurboshaftType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftWord32RangeType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftWord32RangeType_ptr(self, __ptr: *mut TqTurboshaftWord32RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32RangeType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftWord32SetType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftWord32SetType_ptr(self, __ptr: *mut TqTurboshaftWord32SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32SetType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftWord32Type> {
    #[inline]
    pub unsafe fn call_TqTurboshaftWord32Type_ptr(self, __ptr: *mut TqTurboshaftWord32Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32Type_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftWord64RangeType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftWord64RangeType_ptr(self, __ptr: *mut TqTurboshaftWord64RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64RangeType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftWord64SetType> {
    #[inline]
    pub unsafe fn call_TqTurboshaftWord64SetType_ptr(self, __ptr: *mut TqTurboshaftWord64SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64SetType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqTurboshaftWord64Type> {
    #[inline]
    pub unsafe fn call_TqTurboshaftWord64Type_ptr(self, __ptr: *mut TqTurboshaftWord64Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64Type_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqUncompiledData> {
    #[inline]
    pub unsafe fn call_TqUncompiledData_ptr(self, __ptr: *mut TqUncompiledData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqUncompiledDataWithPreparseData> {
    #[inline]
    pub unsafe fn call_TqUncompiledDataWithPreparseData_ptr(self, __ptr: *mut TqUncompiledDataWithPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqUncompiledDataWithPreparseDataAndJob> {
    #[inline]
    pub unsafe fn call_TqUncompiledDataWithPreparseDataAndJob_ptr(
        self,
        __ptr: *mut TqUncompiledDataWithPreparseDataAndJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithPreparseDataAndJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqUncompiledDataWithoutPreparseData> {
    #[inline]
    pub unsafe fn call_TqUncompiledDataWithoutPreparseData_ptr(self, __ptr: *mut TqUncompiledDataWithoutPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithoutPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqUncompiledDataWithoutPreparseDataWithJob> {
    #[inline]
    pub unsafe fn call_TqUncompiledDataWithoutPreparseDataWithJob_ptr(
        self,
        __ptr: *mut TqUncompiledDataWithoutPreparseDataWithJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithoutPreparseDataWithJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqUninitializedHeapNumber> {
    #[inline]
    pub unsafe fn call_TqUninitializedHeapNumber_ptr(self, __ptr: *mut TqUninitializedHeapNumber) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUninitializedHeapNumber_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmArray> {
    #[inline]
    pub unsafe fn call_TqWasmArray_ptr(self, __ptr: *mut TqWasmArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmCapiFunctionData> {
    #[inline]
    pub unsafe fn call_TqWasmCapiFunctionData_ptr(self, __ptr: *mut TqWasmCapiFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCapiFunctionData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmContinuationObject> {
    #[inline]
    pub unsafe fn call_TqWasmContinuationObject_ptr(self, __ptr: *mut TqWasmContinuationObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmContinuationObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmCustomMap> {
    #[inline]
    pub unsafe fn call_TqWasmCustomMap_ptr(self, __ptr: *mut TqWasmCustomMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCustomMap_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmCustomMapWrapper> {
    #[inline]
    pub unsafe fn call_TqWasmCustomMapWrapper_ptr(self, __ptr: *mut TqWasmCustomMapWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCustomMapWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmExceptionTag> {
    #[inline]
    pub unsafe fn call_TqWasmExceptionTag_ptr(self, __ptr: *mut TqWasmExceptionTag) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmExceptionTag_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmExportedFunctionData> {
    #[inline]
    pub unsafe fn call_TqWasmExportedFunctionData_ptr(self, __ptr: *mut TqWasmExportedFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmExportedFunctionData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmFastApiCallData> {
    #[inline]
    pub unsafe fn call_TqWasmFastApiCallData_ptr(self, __ptr: *mut TqWasmFastApiCallData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFastApiCallData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmFuncRef> {
    #[inline]
    pub unsafe fn call_TqWasmFuncRef_ptr(self, __ptr: *mut TqWasmFuncRef) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFuncRef_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmFunctionData> {
    #[inline]
    pub unsafe fn call_TqWasmFunctionData_ptr(self, __ptr: *mut TqWasmFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFunctionData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmGlobalObject> {
    #[inline]
    pub unsafe fn call_TqWasmGlobalObject_ptr(self, __ptr: *mut TqWasmGlobalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmGlobalObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmImportData> {
    #[inline]
    pub unsafe fn call_TqWasmImportData_ptr(self, __ptr: *mut TqWasmImportData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmImportData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmInstanceObject> {
    #[inline]
    pub unsafe fn call_TqWasmInstanceObject_ptr(self, __ptr: *mut TqWasmInstanceObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmInstanceObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmInternalFunction> {
    #[inline]
    pub unsafe fn call_TqWasmInternalFunction_ptr(self, __ptr: *mut TqWasmInternalFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmInternalFunction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmMemoryObject> {
    #[inline]
    pub unsafe fn call_TqWasmMemoryObject_ptr(self, __ptr: *mut TqWasmMemoryObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmMemoryObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmModuleObject> {
    #[inline]
    pub unsafe fn call_TqWasmModuleObject_ptr(self, __ptr: *mut TqWasmModuleObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmModuleObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmObject> {
    #[inline]
    pub unsafe fn call_TqWasmObject_ptr(self, __ptr: *mut TqWasmObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmResumeData> {
    #[inline]
    pub unsafe fn call_TqWasmResumeData_ptr(self, __ptr: *mut TqWasmResumeData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmResumeData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmStackObject> {
    #[inline]
    pub unsafe fn call_TqWasmStackObject_ptr(self, __ptr: *mut TqWasmStackObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStackObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmStringViewIter> {
    #[inline]
    pub unsafe fn call_TqWasmStringViewIter_ptr(self, __ptr: *mut TqWasmStringViewIter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStringViewIter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmStruct> {
    #[inline]
    pub unsafe fn call_TqWasmStruct_ptr(self, __ptr: *mut TqWasmStruct) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStruct_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmSuspenderObject> {
    #[inline]
    pub unsafe fn call_TqWasmSuspenderObject_ptr(self, __ptr: *mut TqWasmSuspenderObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmSuspenderObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmSuspendingObject> {
    #[inline]
    pub unsafe fn call_TqWasmSuspendingObject_ptr(self, __ptr: *mut TqWasmSuspendingObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmSuspendingObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmTableObject> {
    #[inline]
    pub unsafe fn call_TqWasmTableObject_ptr(self, __ptr: *mut TqWasmTableObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTableObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmTagObject> {
    #[inline]
    pub unsafe fn call_TqWasmTagObject_ptr(self, __ptr: *mut TqWasmTagObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTagObject_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWasmTypeInfo> {
    #[inline]
    pub unsafe fn call_TqWasmTypeInfo_ptr(self, __ptr: *mut TqWasmTypeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTypeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWeakArrayList> {
    #[inline]
    pub unsafe fn call_TqWeakArrayList_ptr(self, __ptr: *mut TqWeakArrayList) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakArrayList_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWeakCell> {
    #[inline]
    pub unsafe fn call_TqWeakCell_ptr(self, __ptr: *mut TqWeakCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakCell_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWeakFixedArray> {
    #[inline]
    pub unsafe fn call_TqWeakFixedArray_ptr(self, __ptr: *mut TqWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TqWeakHomomorphicFixedArray> {
    #[inline]
    pub unsafe fn call_TqWeakHomomorphicFixedArray_ptr(self, __ptr: *mut TqWeakHomomorphicFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakHomomorphicFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl rt::Destroy for unique_ptr_ObjectPropertiesResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectPropertiesResult) {
        unique_ptr_ObjectPropertiesResult::__Cr_dtor_68286(this)
    }
}

impl rt::Destroy for unique_ptr_ObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectProperty) { unique_ptr_ObjectProperty::__Cr_dtor_6b4ec(this) }
}

impl rt::Destroy for unique_ptr_StackFrameResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StackFrameResult) { unique_ptr_StackFrameResult::__Cr_dtor_c4385(this) }
}

impl rt::Destroy for unique_ptr_StructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructProperty) { unique_ptr_StructProperty::__Cr_dtor_bc153(this) }
}

impl rt::Destroy for unique_ptr_TqAccessCheckInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAccessCheckInfo) { unique_ptr_TqAccessCheckInfo::__Cr_dtor_2005b(this) }
}

impl rt::Destroy for unique_ptr_TqAccessorInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAccessorInfo) { unique_ptr_TqAccessorInfo::__Cr_dtor_0fc08(this) }
}

impl rt::Destroy for unique_ptr_TqAliasedArgumentsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAliasedArgumentsEntry) {
        unique_ptr_TqAliasedArgumentsEntry::__Cr_dtor_f2c67(this)
    }
}

impl rt::Destroy for unique_ptr_TqArrayBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqArrayBoilerplateDescription) {
        unique_ptr_TqArrayBoilerplateDescription::__Cr_dtor_b447c(this)
    }
}

impl rt::Destroy for unique_ptr_TqArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqArrayList) { unique_ptr_TqArrayList::__Cr_dtor_b760e(this) }
}

impl rt::Destroy for unique_ptr_TqAsyncGeneratorRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAsyncGeneratorRequest) {
        unique_ptr_TqAsyncGeneratorRequest::__Cr_dtor_9d945(this)
    }
}

impl rt::Destroy for unique_ptr_TqAsyncResumeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAsyncResumeTask) { unique_ptr_TqAsyncResumeTask::__Cr_dtor_dcd9b(this) }
}

impl rt::Destroy for unique_ptr_TqAtomRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAtomRegExpData) { unique_ptr_TqAtomRegExpData::__Cr_dtor_85b88(this) }
}

impl rt::Destroy for unique_ptr_TqBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBreakPoint) { unique_ptr_TqBreakPoint::__Cr_dtor_5ec5f(this) }
}

impl rt::Destroy for unique_ptr_TqBreakPointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBreakPointInfo) { unique_ptr_TqBreakPointInfo::__Cr_dtor_4bb1f(this) }
}

impl rt::Destroy for unique_ptr_TqByteArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqByteArray) { unique_ptr_TqByteArray::__Cr_dtor_9e9b4(this) }
}

impl rt::Destroy for unique_ptr_TqBytecodeArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBytecodeArray) { unique_ptr_TqBytecodeArray::__Cr_dtor_a851d(this) }
}

impl rt::Destroy for unique_ptr_TqBytecodeWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBytecodeWrapper) { unique_ptr_TqBytecodeWrapper::__Cr_dtor_9c09e(this) }
}

impl rt::Destroy for unique_ptr_TqCallSiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCallSiteInfo) { unique_ptr_TqCallSiteInfo::__Cr_dtor_ff758(this) }
}

impl rt::Destroy for unique_ptr_TqCallableTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCallableTask) { unique_ptr_TqCallableTask::__Cr_dtor_f733e(this) }
}

impl rt::Destroy for unique_ptr_TqCallbackTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCallbackTask) { unique_ptr_TqCallbackTask::__Cr_dtor_7fb6f(this) }
}

impl rt::Destroy for unique_ptr_TqCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCell) { unique_ptr_TqCell::__Cr_dtor_90046(this) }
}

impl rt::Destroy for unique_ptr_TqClassBoilerplate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqClassBoilerplate) { unique_ptr_TqClassBoilerplate::__Cr_dtor_c3feb(this) }
}

impl rt::Destroy for unique_ptr_TqClosureFeedbackCellArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqClosureFeedbackCellArray) {
        unique_ptr_TqClosureFeedbackCellArray::__Cr_dtor_10cce(this)
    }
}

impl rt::Destroy for unique_ptr_TqConsString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqConsString) { unique_ptr_TqConsString::__Cr_dtor_1d632(this) }
}

impl rt::Destroy for unique_ptr_TqContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqContext) { unique_ptr_TqContext::__Cr_dtor_5bb0a(this) }
}

impl rt::Destroy for unique_ptr_TqContextCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqContextCell) { unique_ptr_TqContextCell::__Cr_dtor_17fc8(this) }
}

impl rt::Destroy for unique_ptr_TqCoverageInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCoverageInfo) { unique_ptr_TqCoverageInfo::__Cr_dtor_21f5b(this) }
}

impl rt::Destroy for unique_ptr_TqCppGCManagedBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCppGCManagedBase) { unique_ptr_TqCppGCManagedBase::__Cr_dtor_3eca3(this) }
}

impl rt::Destroy for unique_ptr_TqCppHeapExternalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCppHeapExternalObject) {
        unique_ptr_TqCppHeapExternalObject::__Cr_dtor_61fd0(this)
    }
}

impl rt::Destroy for unique_ptr_TqDataHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDataHandler) { unique_ptr_TqDataHandler::__Cr_dtor_87632(this) }
}

impl rt::Destroy for unique_ptr_TqDebugInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDebugInfo) { unique_ptr_TqDebugInfo::__Cr_dtor_f9b0b(this) }
}

impl rt::Destroy for unique_ptr_TqDebugScriptScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDebugScriptScopeInfo) {
        unique_ptr_TqDebugScriptScopeInfo::__Cr_dtor_ea8e9(this)
    }
}

impl rt::Destroy for unique_ptr_TqDescriptorArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDescriptorArray) { unique_ptr_TqDescriptorArray::__Cr_dtor_79d07(this) }
}

impl rt::Destroy for unique_ptr_TqDictionaryTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDictionaryTemplateInfo) {
        unique_ptr_TqDictionaryTemplateInfo::__Cr_dtor_5c3c8(this)
    }
}

impl rt::Destroy for unique_ptr_TqEmbedderDataArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqEmbedderDataArray) {
        unique_ptr_TqEmbedderDataArray::__Cr_dtor_f533a(this)
    }
}

impl rt::Destroy for unique_ptr_TqEnumCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqEnumCache) { unique_ptr_TqEnumCache::__Cr_dtor_65866(this) }
}

impl rt::Destroy for unique_ptr_TqErrorStackData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqErrorStackData) { unique_ptr_TqErrorStackData::__Cr_dtor_30d99(this) }
}

impl rt::Destroy for unique_ptr_TqExposedTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqExposedTrustedObject) {
        unique_ptr_TqExposedTrustedObject::__Cr_dtor_48016(this)
    }
}

impl rt::Destroy for unique_ptr_TqExternalOneByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqExternalOneByteString) {
        unique_ptr_TqExternalOneByteString::__Cr_dtor_29097(this)
    }
}

impl rt::Destroy for unique_ptr_TqExternalTwoByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqExternalTwoByteString) {
        unique_ptr_TqExternalTwoByteString::__Cr_dtor_7f3d0(this)
    }
}

impl rt::Destroy for unique_ptr_TqFeedbackCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFeedbackCell) { unique_ptr_TqFeedbackCell::__Cr_dtor_a55bf(this) }
}

impl rt::Destroy for unique_ptr_TqFeedbackMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFeedbackMetadata) { unique_ptr_TqFeedbackMetadata::__Cr_dtor_e867a(this) }
}

impl rt::Destroy for unique_ptr_TqFeedbackVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFeedbackVector) { unique_ptr_TqFeedbackVector::__Cr_dtor_60d2f(this) }
}

impl rt::Destroy for unique_ptr_TqFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFixedArray) { unique_ptr_TqFixedArray::__Cr_dtor_41a22(this) }
}

impl rt::Destroy for unique_ptr_TqFixedArrayBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFixedArrayBase) { unique_ptr_TqFixedArrayBase::__Cr_dtor_12f48(this) }
}

impl rt::Destroy for unique_ptr_TqFixedDoubleArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFixedDoubleArray) { unique_ptr_TqFixedDoubleArray::__Cr_dtor_ed045(this) }
}

impl rt::Destroy for unique_ptr_TqForInEnumeratorHolder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqForInEnumeratorHolder) {
        unique_ptr_TqForInEnumeratorHolder::__Cr_dtor_e8eeb(this)
    }
}

impl rt::Destroy for unique_ptr_TqForeign {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqForeign) { unique_ptr_TqForeign::__Cr_dtor_0cc69(this) }
}

impl rt::Destroy for unique_ptr_TqFunctionTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFunctionTemplateInfo) {
        unique_ptr_TqFunctionTemplateInfo::__Cr_dtor_97bc8(this)
    }
}

impl rt::Destroy for unique_ptr_TqFunctionTemplateRareData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFunctionTemplateRareData) {
        unique_ptr_TqFunctionTemplateRareData::__Cr_dtor_f53ba(this)
    }
}

impl rt::Destroy for unique_ptr_TqHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqHeapNumber) { unique_ptr_TqHeapNumber::__Cr_dtor_5dc99(this) }
}

impl rt::Destroy for unique_ptr_TqHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqHeapObject) { unique_ptr_TqHeapObject::__Cr_dtor_c27ac(this) }
}

impl rt::Destroy for unique_ptr_TqInterceptorInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqInterceptorInfo) { unique_ptr_TqInterceptorInfo::__Cr_dtor_494ad(this) }
}

impl rt::Destroy for unique_ptr_TqInterpreterData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqInterpreterData) { unique_ptr_TqInterpreterData::__Cr_dtor_bd6b3(this) }
}

impl rt::Destroy for unique_ptr_TqIrRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqIrRegExpData) { unique_ptr_TqIrRegExpData::__Cr_dtor_27fb8(this) }
}

impl rt::Destroy for unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAPIObjectWithEmbedderSlots) {
        unique_ptr_TqJSAPIObjectWithEmbedderSlots::__Cr_dtor_94b57(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSArgumentsObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArgumentsObject) {
        unique_ptr_TqJSArgumentsObject::__Cr_dtor_f5574(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArray) { unique_ptr_TqJSArray::__Cr_dtor_9d26b(this) }
}

impl rt::Destroy for unique_ptr_TqJSArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArrayBuffer) { unique_ptr_TqJSArrayBuffer::__Cr_dtor_9d6ac(this) }
}

impl rt::Destroy for unique_ptr_TqJSArrayBufferView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArrayBufferView) {
        unique_ptr_TqJSArrayBufferView::__Cr_dtor_a68c2(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSArrayIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArrayIterator) { unique_ptr_TqJSArrayIterator::__Cr_dtor_d8348(this) }
}

impl rt::Destroy for unique_ptr_TqJSAsyncDisposableStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncDisposableStack) {
        unique_ptr_TqJSAsyncDisposableStack::__Cr_dtor_d685c(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncFromSyncIterator) {
        unique_ptr_TqJSAsyncFromSyncIterator::__Cr_dtor_e9da1(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSAsyncFunctionObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncFunctionObject) {
        unique_ptr_TqJSAsyncFunctionObject::__Cr_dtor_5040f(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSAsyncGeneratorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncGeneratorObject) {
        unique_ptr_TqJSAsyncGeneratorObject::__Cr_dtor_29119(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSBoundFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSBoundFunction) { unique_ptr_TqJSBoundFunction::__Cr_dtor_02b68(this) }
}

impl rt::Destroy for unique_ptr_TqJSCollator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCollator) { unique_ptr_TqJSCollator::__Cr_dtor_07e96(this) }
}

impl rt::Destroy for unique_ptr_TqJSCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCollection) { unique_ptr_TqJSCollection::__Cr_dtor_1d051(this) }
}

impl rt::Destroy for unique_ptr_TqJSCollectionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCollectionIterator) {
        unique_ptr_TqJSCollectionIterator::__Cr_dtor_4f2ad(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSCustomElementsObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCustomElementsObject) {
        unique_ptr_TqJSCustomElementsObject::__Cr_dtor_fb1d5(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDataView) { unique_ptr_TqJSDataView::__Cr_dtor_5f5c9(this) }
}

impl rt::Destroy for unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDataViewOrRabGsabDataView) {
        unique_ptr_TqJSDataViewOrRabGsabDataView::__Cr_dtor_0b9cb(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDate) { unique_ptr_TqJSDate::__Cr_dtor_39da7(this) }
}

impl rt::Destroy for unique_ptr_TqJSDateTimeFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDateTimeFormat) { unique_ptr_TqJSDateTimeFormat::__Cr_dtor_433c0(this) }
}

impl rt::Destroy for unique_ptr_TqJSDeferredModuleNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDeferredModuleNamespace) {
        unique_ptr_TqJSDeferredModuleNamespace::__Cr_dtor_ab6c9(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSDetachedTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDetachedTypedArray) {
        unique_ptr_TqJSDetachedTypedArray::__Cr_dtor_836ed(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSDisplayNames {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDisplayNames) { unique_ptr_TqJSDisplayNames::__Cr_dtor_7a116(this) }
}

impl rt::Destroy for unique_ptr_TqJSDisposableStackBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDisposableStackBase) {
        unique_ptr_TqJSDisposableStackBase::__Cr_dtor_755a1(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSDurationFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDurationFormat) { unique_ptr_TqJSDurationFormat::__Cr_dtor_2115f(this) }
}

impl rt::Destroy for unique_ptr_TqJSExternalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSExternalObject) { unique_ptr_TqJSExternalObject::__Cr_dtor_dd933(this) }
}

impl rt::Destroy for unique_ptr_TqJSFinalizationRegistry {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFinalizationRegistry) {
        unique_ptr_TqJSFinalizationRegistry::__Cr_dtor_a755b(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFunction) { unique_ptr_TqJSFunction::__Cr_dtor_0cdb5(this) }
}

impl rt::Destroy for __Cr_unique_ptr_30c3_c30c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_30c3_c30c3) { __Cr_unique_ptr_30c3_c30c3::__Cr_dtor_aacaf(this) }
}

impl rt::Destroy for unique_ptr_TqJSFunctionWithPrototype {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFunctionWithPrototype) {
        unique_ptr_TqJSFunctionWithPrototype::__Cr_dtor_ec2b8(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFunctionWithoutPrototype) {
        unique_ptr_TqJSFunctionWithoutPrototype::__Cr_dtor_73f2d(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSGeneratorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSGeneratorObject) {
        unique_ptr_TqJSGeneratorObject::__Cr_dtor_19aec(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSGlobalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSGlobalObject) { unique_ptr_TqJSGlobalObject::__Cr_dtor_f323d(this) }
}

impl rt::Destroy for unique_ptr_TqJSGlobalProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSGlobalProxy) { unique_ptr_TqJSGlobalProxy::__Cr_dtor_cf986(this) }
}

impl rt::Destroy for unique_ptr_TqJSIteratorConcatHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorConcatHelper) {
        unique_ptr_TqJSIteratorConcatHelper::__Cr_dtor_9e4d9(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorDropHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorDropHelper) {
        unique_ptr_TqJSIteratorDropHelper::__Cr_dtor_fc56d(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorFilterHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorFilterHelper) {
        unique_ptr_TqJSIteratorFilterHelper::__Cr_dtor_c23a0(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorFlatMapHelper) {
        unique_ptr_TqJSIteratorFlatMapHelper::__Cr_dtor_14a0f(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorHelper) { unique_ptr_TqJSIteratorHelper::__Cr_dtor_d27dc(this) }
}

impl rt::Destroy for unique_ptr_TqJSIteratorHelperSimple {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorHelperSimple) {
        unique_ptr_TqJSIteratorHelperSimple::__Cr_dtor_f9cd6(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorMapHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorMapHelper) {
        unique_ptr_TqJSIteratorMapHelper::__Cr_dtor_da6e8(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorTakeHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorTakeHelper) {
        unique_ptr_TqJSIteratorTakeHelper::__Cr_dtor_89615(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorZipHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorZipHelper) {
        unique_ptr_TqJSIteratorZipHelper::__Cr_dtor_5cc56(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorZipKeyedHelper) {
        unique_ptr_TqJSIteratorZipKeyedHelper::__Cr_dtor_e13a2(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSListFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSListFormat) { unique_ptr_TqJSListFormat::__Cr_dtor_4b4a6(this) }
}

impl rt::Destroy for unique_ptr_TqJSLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSLocale) { unique_ptr_TqJSLocale::__Cr_dtor_7540c(this) }
}

impl rt::Destroy for unique_ptr_TqJSMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSMap) { unique_ptr_TqJSMap::__Cr_dtor_8afe4(this) }
}

impl rt::Destroy for unique_ptr_TqJSMapIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSMapIterator) { unique_ptr_TqJSMapIterator::__Cr_dtor_39a04(this) }
}

impl rt::Destroy for unique_ptr_TqJSMessageObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSMessageObject) { unique_ptr_TqJSMessageObject::__Cr_dtor_599f4(this) }
}

impl rt::Destroy for unique_ptr_TqJSModuleNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSModuleNamespace) {
        unique_ptr_TqJSModuleNamespace::__Cr_dtor_b4ac7(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSNumberFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSNumberFormat) { unique_ptr_TqJSNumberFormat::__Cr_dtor_752a2(this) }
}

impl rt::Destroy for unique_ptr_TqJSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSObject) { unique_ptr_TqJSObject::__Cr_dtor_acfa6(this) }
}

impl rt::Destroy for unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSObjectWithEmbedderSlots) {
        unique_ptr_TqJSObjectWithEmbedderSlots::__Cr_dtor_6352b(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSPluralRules {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSPluralRules) { unique_ptr_TqJSPluralRules::__Cr_dtor_d617c(this) }
}

impl rt::Destroy for unique_ptr_TqJSPrimitiveWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSPrimitiveWrapper) {
        unique_ptr_TqJSPrimitiveWrapper::__Cr_dtor_bbfd0(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSPromise {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSPromise) { unique_ptr_TqJSPromise::__Cr_dtor_162f0(this) }
}

impl rt::Destroy for unique_ptr_TqJSProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSProxy) { unique_ptr_TqJSProxy::__Cr_dtor_7ffc4(this) }
}

impl rt::Destroy for unique_ptr_TqJSRabGsabDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRabGsabDataView) {
        unique_ptr_TqJSRabGsabDataView::__Cr_dtor_6eb84(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSRawJson {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRawJson) { unique_ptr_TqJSRawJson::__Cr_dtor_40b58(this) }
}

impl rt::Destroy for unique_ptr_TqJSReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSReceiver) { unique_ptr_TqJSReceiver::__Cr_dtor_8ccff(this) }
}

impl rt::Destroy for unique_ptr_TqJSRegExp {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRegExp) { unique_ptr_TqJSRegExp::__Cr_dtor_44689(this) }
}

impl rt::Destroy for unique_ptr_TqJSRegExpStringIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRegExpStringIterator) {
        unique_ptr_TqJSRegExpStringIterator::__Cr_dtor_b5464(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSRelativeTimeFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRelativeTimeFormat) {
        unique_ptr_TqJSRelativeTimeFormat::__Cr_dtor_7136e(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSSegmentIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSegmentIterator) {
        unique_ptr_TqJSSegmentIterator::__Cr_dtor_20542(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSSegmenter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSegmenter) { unique_ptr_TqJSSegmenter::__Cr_dtor_11422(this) }
}

impl rt::Destroy for unique_ptr_TqJSSegments {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSegments) { unique_ptr_TqJSSegments::__Cr_dtor_32161(this) }
}

impl rt::Destroy for unique_ptr_TqJSSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSet) { unique_ptr_TqJSSet::__Cr_dtor_4df0b(this) }
}

impl rt::Destroy for unique_ptr_TqJSSetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSetIterator) { unique_ptr_TqJSSetIterator::__Cr_dtor_409b6(this) }
}

impl rt::Destroy for unique_ptr_TqJSShadowRealm {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSShadowRealm) { unique_ptr_TqJSShadowRealm::__Cr_dtor_d31f4(this) }
}

impl rt::Destroy for unique_ptr_TqJSSpecialObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSpecialObject) { unique_ptr_TqJSSpecialObject::__Cr_dtor_ba3f2(this) }
}

impl rt::Destroy for unique_ptr_TqJSStringIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSStringIterator) { unique_ptr_TqJSStringIterator::__Cr_dtor_02f8b(this) }
}

impl rt::Destroy for unique_ptr_TqJSSyncDisposableStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSyncDisposableStack) {
        unique_ptr_TqJSSyncDisposableStack::__Cr_dtor_39e40(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalDuration) {
        unique_ptr_TqJSTemporalDuration::__Cr_dtor_3935a(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalInstant) {
        unique_ptr_TqJSTemporalInstant::__Cr_dtor_acb2b(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainDate) {
        unique_ptr_TqJSTemporalPlainDate::__Cr_dtor_f391b(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainDateTime) {
        unique_ptr_TqJSTemporalPlainDateTime::__Cr_dtor_704b1(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainMonthDay) {
        unique_ptr_TqJSTemporalPlainMonthDay::__Cr_dtor_ce839(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainTime) {
        unique_ptr_TqJSTemporalPlainTime::__Cr_dtor_fa978(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainYearMonth) {
        unique_ptr_TqJSTemporalPlainYearMonth::__Cr_dtor_bc2f6(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTemporalZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalZonedDateTime) {
        unique_ptr_TqJSTemporalZonedDateTime::__Cr_dtor_86214(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTypedArray) { unique_ptr_TqJSTypedArray::__Cr_dtor_06482(this) }
}

impl rt::Destroy for unique_ptr_TqJSV8BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSV8BreakIterator) {
        unique_ptr_TqJSV8BreakIterator::__Cr_dtor_f7e03(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSValidIteratorWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSValidIteratorWrapper) {
        unique_ptr_TqJSValidIteratorWrapper::__Cr_dtor_22ec0(this)
    }
}

impl rt::Destroy for unique_ptr_TqJSWeakCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakCollection) { unique_ptr_TqJSWeakCollection::__Cr_dtor_e0655(this) }
}

impl rt::Destroy for unique_ptr_TqJSWeakMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakMap) { unique_ptr_TqJSWeakMap::__Cr_dtor_d1196(this) }
}

impl rt::Destroy for unique_ptr_TqJSWeakRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakRef) { unique_ptr_TqJSWeakRef::__Cr_dtor_ae7c1(this) }
}

impl rt::Destroy for unique_ptr_TqJSWeakSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakSet) { unique_ptr_TqJSWeakSet::__Cr_dtor_9b731(this) }
}

impl rt::Destroy for unique_ptr_TqJSWrappedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWrappedFunction) {
        unique_ptr_TqJSWrappedFunction::__Cr_dtor_dac65(this)
    }
}

impl rt::Destroy for unique_ptr_TqMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqMap) { unique_ptr_TqMap::__Cr_dtor_db404(this) }
}

impl rt::Destroy for unique_ptr_TqMegaDomHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqMegaDomHandler) { unique_ptr_TqMegaDomHandler::__Cr_dtor_88740(this) }
}

impl rt::Destroy for unique_ptr_TqMicrotask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqMicrotask) { unique_ptr_TqMicrotask::__Cr_dtor_8953e(this) }
}

impl rt::Destroy for unique_ptr_TqModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqModule) { unique_ptr_TqModule::__Cr_dtor_99cee(this) }
}

impl rt::Destroy for unique_ptr_TqModuleRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqModuleRequest) { unique_ptr_TqModuleRequest::__Cr_dtor_cf9a2(this) }
}

impl rt::Destroy for unique_ptr_TqName {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqName) { unique_ptr_TqName::__Cr_dtor_c7fcc(this) }
}

impl rt::Destroy for unique_ptr_TqObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqObject) { unique_ptr_TqObject::__Cr_dtor_4779c(this) }
}

impl rt::Destroy for unique_ptr_TqObjectBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqObjectBoilerplateDescription) {
        unique_ptr_TqObjectBoilerplateDescription::__Cr_dtor_0a19c(this)
    }
}

impl rt::Destroy for unique_ptr_TqObjectTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqObjectTemplateInfo) {
        unique_ptr_TqObjectTemplateInfo::__Cr_dtor_38ddb(this)
    }
}

impl rt::Destroy for unique_ptr_TqOddball {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqOddball) { unique_ptr_TqOddball::__Cr_dtor_93631(this) }
}

impl rt::Destroy for unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqOnHeapBasicBlockProfilerData) {
        unique_ptr_TqOnHeapBasicBlockProfilerData::__Cr_dtor_b345f(this)
    }
}

impl rt::Destroy for unique_ptr_TqPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPreparseData) { unique_ptr_TqPreparseData::__Cr_dtor_beb4f(this) }
}

impl rt::Destroy for unique_ptr_TqPrimitiveHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPrimitiveHeapObject) {
        unique_ptr_TqPrimitiveHeapObject::__Cr_dtor_d0a8d(this)
    }
}

impl rt::Destroy for unique_ptr_TqPromiseCapability {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseCapability) {
        unique_ptr_TqPromiseCapability::__Cr_dtor_5cd9c(this)
    }
}

impl rt::Destroy for unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseFulfillReactionJobTask) {
        unique_ptr_TqPromiseFulfillReactionJobTask::__Cr_dtor_9d477(this)
    }
}

impl rt::Destroy for unique_ptr_TqPromiseReaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseReaction) { unique_ptr_TqPromiseReaction::__Cr_dtor_b4d72(this) }
}

impl rt::Destroy for unique_ptr_TqPromiseReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseReactionJobTask) {
        unique_ptr_TqPromiseReactionJobTask::__Cr_dtor_1206d(this)
    }
}

impl rt::Destroy for unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseRejectReactionJobTask) {
        unique_ptr_TqPromiseRejectReactionJobTask::__Cr_dtor_ed3f7(this)
    }
}

impl rt::Destroy for unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseResolveThenableJobTask) {
        unique_ptr_TqPromiseResolveThenableJobTask::__Cr_dtor_9f28b(this)
    }
}

impl rt::Destroy for unique_ptr_TqPropertyArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPropertyArray) { unique_ptr_TqPropertyArray::__Cr_dtor_f8baa(this) }
}

impl rt::Destroy for unique_ptr_TqPropertyCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPropertyCell) { unique_ptr_TqPropertyCell::__Cr_dtor_2a6de(this) }
}

impl rt::Destroy for unique_ptr_TqPropertyDescriptorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPropertyDescriptorObject) {
        unique_ptr_TqPropertyDescriptorObject::__Cr_dtor_740b2(this)
    }
}

impl rt::Destroy for unique_ptr_TqProtectedFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqProtectedFixedArray) {
        unique_ptr_TqProtectedFixedArray::__Cr_dtor_26544(this)
    }
}

impl rt::Destroy for unique_ptr_TqProtectedWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqProtectedWeakFixedArray) {
        unique_ptr_TqProtectedWeakFixedArray::__Cr_dtor_af7bd(this)
    }
}

impl rt::Destroy for unique_ptr_TqPrototypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPrototypeInfo) { unique_ptr_TqPrototypeInfo::__Cr_dtor_9427c(this) }
}

impl rt::Destroy for unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPrototypeSharedClosureInfo) {
        unique_ptr_TqPrototypeSharedClosureInfo::__Cr_dtor_40e2a(this)
    }
}

impl rt::Destroy for unique_ptr_TqRegExpBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpBoilerplateDescription) {
        unique_ptr_TqRegExpBoilerplateDescription::__Cr_dtor_e0905(this)
    }
}

impl rt::Destroy for unique_ptr_TqRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpData) { unique_ptr_TqRegExpData::__Cr_dtor_2772f(this) }
}

impl rt::Destroy for unique_ptr_TqRegExpDataWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpDataWrapper) {
        unique_ptr_TqRegExpDataWrapper::__Cr_dtor_9bfae(this)
    }
}

impl rt::Destroy for unique_ptr_TqRegExpMatchInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpMatchInfo) { unique_ptr_TqRegExpMatchInfo::__Cr_dtor_edf67(this) }
}

impl rt::Destroy for unique_ptr_TqScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScopeInfo) { unique_ptr_TqScopeInfo::__Cr_dtor_ea269(this) }
}

impl rt::Destroy for unique_ptr_TqScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScript) { unique_ptr_TqScript::__Cr_dtor_7daf0(this) }
}

impl rt::Destroy for unique_ptr_TqScriptContextTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScriptContextTable) {
        unique_ptr_TqScriptContextTable::__Cr_dtor_e05fe(this)
    }
}

impl rt::Destroy for unique_ptr_TqScriptOrModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScriptOrModule) { unique_ptr_TqScriptOrModule::__Cr_dtor_32e7a(this) }
}

impl rt::Destroy for unique_ptr_TqSeqOneByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSeqOneByteString) { unique_ptr_TqSeqOneByteString::__Cr_dtor_988b0(this) }
}

impl rt::Destroy for unique_ptr_TqSeqTwoByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSeqTwoByteString) { unique_ptr_TqSeqTwoByteString::__Cr_dtor_7e39e(this) }
}

impl rt::Destroy for unique_ptr_TqSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSharedFunctionInfo) {
        unique_ptr_TqSharedFunctionInfo::__Cr_dtor_34621(this)
    }
}

impl rt::Destroy for unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSharedFunctionInfoWrapper) {
        unique_ptr_TqSharedFunctionInfoWrapper::__Cr_dtor_c6605(this)
    }
}

impl rt::Destroy for unique_ptr_TqSlicedString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSlicedString) { unique_ptr_TqSlicedString::__Cr_dtor_be28d(this) }
}

impl rt::Destroy for unique_ptr_TqSloppyArgumentsElements {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSloppyArgumentsElements) {
        unique_ptr_TqSloppyArgumentsElements::__Cr_dtor_8e9ed(this)
    }
}

impl rt::Destroy for unique_ptr_TqSmallOrderedHashMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedHashMap) {
        unique_ptr_TqSmallOrderedHashMap::__Cr_dtor_ec1e0(this)
    }
}

impl rt::Destroy for unique_ptr_TqSmallOrderedHashSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedHashSet) {
        unique_ptr_TqSmallOrderedHashSet::__Cr_dtor_29032(this)
    }
}

impl rt::Destroy for unique_ptr_TqSmallOrderedHashTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedHashTable) {
        unique_ptr_TqSmallOrderedHashTable::__Cr_dtor_b544f(this)
    }
}

impl rt::Destroy for unique_ptr_TqSmallOrderedNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedNameDictionary) {
        unique_ptr_TqSmallOrderedNameDictionary::__Cr_dtor_a5945(this)
    }
}

impl rt::Destroy for unique_ptr_TqSortState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSortState) { unique_ptr_TqSortState::__Cr_dtor_b796f(this) }
}

impl rt::Destroy for unique_ptr_TqSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSourceTextModule) { unique_ptr_TqSourceTextModule::__Cr_dtor_40d61(this) }
}

impl rt::Destroy for unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSourceTextModuleInfoEntry) {
        unique_ptr_TqSourceTextModuleInfoEntry::__Cr_dtor_1018a(this)
    }
}

impl rt::Destroy for unique_ptr_TqStackFrameInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqStackFrameInfo) { unique_ptr_TqStackFrameInfo::__Cr_dtor_8fc8e(this) }
}

impl rt::Destroy for unique_ptr_TqStackTraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqStackTraceInfo) { unique_ptr_TqStackTraceInfo::__Cr_dtor_597eb(this) }
}

impl rt::Destroy for unique_ptr_TqString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqString) { unique_ptr_TqString::__Cr_dtor_4f6e5(this) }
}

impl rt::Destroy for unique_ptr_TqStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqStruct) { unique_ptr_TqStruct::__Cr_dtor_f9023(this) }
}

impl rt::Destroy for unique_ptr_TqSwissNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSwissNameDictionary) {
        unique_ptr_TqSwissNameDictionary::__Cr_dtor_32146(this)
    }
}

impl rt::Destroy for unique_ptr_TqSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSymbol) { unique_ptr_TqSymbol::__Cr_dtor_9a399(this) }
}

impl rt::Destroy for unique_ptr_TqSyntheticModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSyntheticModule) { unique_ptr_TqSyntheticModule::__Cr_dtor_0e8c8(this) }
}

impl rt::Destroy for unique_ptr_TqTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTemplateInfo) { unique_ptr_TqTemplateInfo::__Cr_dtor_ee1d9(this) }
}

impl rt::Destroy for unique_ptr_TqTemplateInfoWithProperties {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTemplateInfoWithProperties) {
        unique_ptr_TqTemplateInfoWithProperties::__Cr_dtor_ecce1(this)
    }
}

impl rt::Destroy for unique_ptr_TqTemplateObjectDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTemplateObjectDescription) {
        unique_ptr_TqTemplateObjectDescription::__Cr_dtor_a5ab9(this)
    }
}

impl rt::Destroy for unique_ptr_TqThinString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqThinString) { unique_ptr_TqThinString::__Cr_dtor_7d259(this) }
}

impl rt::Destroy for unique_ptr_TqTrustedByteArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedByteArray) { unique_ptr_TqTrustedByteArray::__Cr_dtor_d224a(this) }
}

impl rt::Destroy for unique_ptr_TqTrustedFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedFixedArray) {
        unique_ptr_TqTrustedFixedArray::__Cr_dtor_97674(this)
    }
}

impl rt::Destroy for unique_ptr_TqTrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedFixedArrayBase) {
        unique_ptr_TqTrustedFixedArrayBase::__Cr_dtor_16b20(this)
    }
}

impl rt::Destroy for unique_ptr_TqTrustedForeign {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedForeign) { unique_ptr_TqTrustedForeign::__Cr_dtor_9899a(this) }
}

impl rt::Destroy for unique_ptr_TqTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedObject) { unique_ptr_TqTrustedObject::__Cr_dtor_28382(this) }
}

impl rt::Destroy for unique_ptr_TqTrustedWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedWeakFixedArray) {
        unique_ptr_TqTrustedWeakFixedArray::__Cr_dtor_721bd(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurbofanBitsetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanBitsetType) {
        unique_ptr_TqTurbofanBitsetType::__Cr_dtor_7baf6(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurbofanHeapConstantType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanHeapConstantType) {
        unique_ptr_TqTurbofanHeapConstantType::__Cr_dtor_d1a32(this)
    }
}

impl rt::Destroy for unique_ptr_cfa2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cfa2) { unique_ptr_cfa2::__Cr_dtor_31b12(this) }
}

impl rt::Destroy for unique_ptr_TqTurbofanRangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanRangeType) {
        unique_ptr_TqTurbofanRangeType::__Cr_dtor_7aad2(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurbofanType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanType) { unique_ptr_TqTurbofanType::__Cr_dtor_b853f(this) }
}

impl rt::Destroy for unique_ptr_TqTurbofanUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanUnionType) {
        unique_ptr_TqTurbofanUnionType::__Cr_dtor_802aa(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftFloat64RangeType) {
        unique_ptr_TqTurboshaftFloat64RangeType::__Cr_dtor_7904b(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftFloat64SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftFloat64SetType) {
        unique_ptr_TqTurboshaftFloat64SetType::__Cr_dtor_a42db(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftFloat64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftFloat64Type) {
        unique_ptr_TqTurboshaftFloat64Type::__Cr_dtor_111eb(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftType) { unique_ptr_TqTurboshaftType::__Cr_dtor_13847(this) }
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord32RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord32RangeType) {
        unique_ptr_TqTurboshaftWord32RangeType::__Cr_dtor_7a58c(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord32SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord32SetType) {
        unique_ptr_TqTurboshaftWord32SetType::__Cr_dtor_8606a(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord32Type) {
        unique_ptr_TqTurboshaftWord32Type::__Cr_dtor_70cb2(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord64RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord64RangeType) {
        unique_ptr_TqTurboshaftWord64RangeType::__Cr_dtor_75ddb(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord64SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord64SetType) {
        unique_ptr_TqTurboshaftWord64SetType::__Cr_dtor_c1d01(this)
    }
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord64Type) {
        unique_ptr_TqTurboshaftWord64Type::__Cr_dtor_a246e(this)
    }
}

impl rt::Destroy for unique_ptr_TqUncompiledData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqUncompiledData) { unique_ptr_TqUncompiledData::__Cr_dtor_18a38(this) }
}

impl rt::Destroy for unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqUncompiledDataWithPreparseData) {
        unique_ptr_TqUncompiledDataWithPreparseData::__Cr_dtor_61fd6(this)
    }
}

impl rt::Destroy for unique_ptr_b927 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b927) { unique_ptr_b927::__Cr_dtor_84277(this) }
}

impl rt::Destroy for unique_ptr_5d6f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5d6f) { unique_ptr_5d6f::__Cr_dtor_190cb(this) }
}

impl rt::Destroy for __Cr_unique_ptr_0e67_a0e67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_0e67_a0e67) { __Cr_unique_ptr_0e67_a0e67::__Cr_dtor_810b7(this) }
}

impl rt::Destroy for unique_ptr_TqUninitializedHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqUninitializedHeapNumber) {
        unique_ptr_TqUninitializedHeapNumber::__Cr_dtor_c1a21(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmArray) { unique_ptr_TqWasmArray::__Cr_dtor_a8c40(this) }
}

impl rt::Destroy for unique_ptr_TqWasmCapiFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmCapiFunctionData) {
        unique_ptr_TqWasmCapiFunctionData::__Cr_dtor_09c66(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmContinuationObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmContinuationObject) {
        unique_ptr_TqWasmContinuationObject::__Cr_dtor_f1be5(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmCustomMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmCustomMap) { unique_ptr_TqWasmCustomMap::__Cr_dtor_3ad6d(this) }
}

impl rt::Destroy for unique_ptr_TqWasmCustomMapWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmCustomMapWrapper) {
        unique_ptr_TqWasmCustomMapWrapper::__Cr_dtor_cba0d(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmExceptionTag {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmExceptionTag) { unique_ptr_TqWasmExceptionTag::__Cr_dtor_aeb7c(this) }
}

impl rt::Destroy for unique_ptr_TqWasmExportedFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmExportedFunctionData) {
        unique_ptr_TqWasmExportedFunctionData::__Cr_dtor_d0c36(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmFastApiCallData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmFastApiCallData) {
        unique_ptr_TqWasmFastApiCallData::__Cr_dtor_a8a5d(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmFuncRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmFuncRef) { unique_ptr_TqWasmFuncRef::__Cr_dtor_5c927(this) }
}

impl rt::Destroy for unique_ptr_TqWasmFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmFunctionData) { unique_ptr_TqWasmFunctionData::__Cr_dtor_1d5d2(this) }
}

impl rt::Destroy for unique_ptr_TqWasmGlobalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmGlobalObject) { unique_ptr_TqWasmGlobalObject::__Cr_dtor_5b6d2(this) }
}

impl rt::Destroy for unique_ptr_TqWasmImportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmImportData) { unique_ptr_TqWasmImportData::__Cr_dtor_7bde1(this) }
}

impl rt::Destroy for unique_ptr_TqWasmInstanceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmInstanceObject) {
        unique_ptr_TqWasmInstanceObject::__Cr_dtor_7e326(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmInternalFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmInternalFunction) {
        unique_ptr_TqWasmInternalFunction::__Cr_dtor_9ac8f(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmMemoryObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmMemoryObject) { unique_ptr_TqWasmMemoryObject::__Cr_dtor_364b5(this) }
}

impl rt::Destroy for unique_ptr_TqWasmModuleObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmModuleObject) { unique_ptr_TqWasmModuleObject::__Cr_dtor_c563c(this) }
}

impl rt::Destroy for unique_ptr_TqWasmObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmObject) { unique_ptr_TqWasmObject::__Cr_dtor_65aca(this) }
}

impl rt::Destroy for unique_ptr_TqWasmResumeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmResumeData) { unique_ptr_TqWasmResumeData::__Cr_dtor_35f2e(this) }
}

impl rt::Destroy for unique_ptr_TqWasmStackObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmStackObject) { unique_ptr_TqWasmStackObject::__Cr_dtor_75507(this) }
}

impl rt::Destroy for unique_ptr_TqWasmStringViewIter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmStringViewIter) {
        unique_ptr_TqWasmStringViewIter::__Cr_dtor_d7696(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmStruct) { unique_ptr_TqWasmStruct::__Cr_dtor_55fdc(this) }
}

impl rt::Destroy for unique_ptr_TqWasmSuspenderObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmSuspenderObject) {
        unique_ptr_TqWasmSuspenderObject::__Cr_dtor_a9b97(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmSuspendingObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmSuspendingObject) {
        unique_ptr_TqWasmSuspendingObject::__Cr_dtor_4395c(this)
    }
}

impl rt::Destroy for unique_ptr_TqWasmTableObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmTableObject) { unique_ptr_TqWasmTableObject::__Cr_dtor_74a78(this) }
}

impl rt::Destroy for unique_ptr_TqWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmTagObject) { unique_ptr_TqWasmTagObject::__Cr_dtor_0e7eb(this) }
}

impl rt::Destroy for unique_ptr_TqWasmTypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmTypeInfo) { unique_ptr_TqWasmTypeInfo::__Cr_dtor_dcae6(this) }
}

impl rt::Destroy for unique_ptr_TqWeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakArrayList) { unique_ptr_TqWeakArrayList::__Cr_dtor_e7543(this) }
}

impl rt::Destroy for unique_ptr_TqWeakCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakCell) { unique_ptr_TqWeakCell::__Cr_dtor_6c588(this) }
}

impl rt::Destroy for unique_ptr_TqWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakFixedArray) { unique_ptr_TqWeakFixedArray::__Cr_dtor_0e23c(this) }
}

impl rt::Destroy for unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakHomomorphicFixedArray) {
        unique_ptr_TqWeakHomomorphicFixedArray::__Cr_dtor_fb400(this)
    }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn new_0aa7(__u: *mut unique_ptr_TqAccessCheckInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqAccessCheckInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqAccessCheckInfo>(
            *unique_ptr_TqAccessCheckInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqAccessorInfo_295c(__u: *mut unique_ptr_TqAccessorInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqAccessorInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqAccessorInfo>(*unique_ptr_TqAccessorInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7b15(__u: *mut unique_ptr_TqAliasedArgumentsEntry) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqAliasedArgumentsEntry::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqAliasedArgumentsEntry>(
            *unique_ptr_TqAliasedArgumentsEntry::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f112(__u: *mut unique_ptr_TqArrayBoilerplateDescription) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqArrayBoilerplateDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqArrayBoilerplateDescription>(
            *unique_ptr_TqArrayBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqArrayList_00a2(__u: *mut unique_ptr_TqArrayList) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqArrayList::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqArrayList>(*unique_ptr_TqArrayList::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f9e3(__u: *mut unique_ptr_TqAsyncGeneratorRequest) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqAsyncGeneratorRequest::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqAsyncGeneratorRequest>(
            *unique_ptr_TqAsyncGeneratorRequest::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_01a3(__u: *mut unique_ptr_TqAsyncResumeTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqAsyncResumeTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqAsyncResumeTask>(
            *unique_ptr_TqAsyncResumeTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqAtomRegExpData_6281(__u: *mut unique_ptr_TqAtomRegExpData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqAtomRegExpData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqAtomRegExpData>(*unique_ptr_TqAtomRegExpData::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqBreakPoint_7e2a(__u: *mut unique_ptr_TqBreakPoint) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqBreakPoint::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqBreakPoint>(*unique_ptr_TqBreakPoint::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqBreakPointInfo_9198(__u: *mut unique_ptr_TqBreakPointInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqBreakPointInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqBreakPointInfo>(*unique_ptr_TqBreakPointInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqByteArray_46ed(__u: *mut unique_ptr_TqByteArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqByteArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqByteArray>(*unique_ptr_TqByteArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqBytecodeArray_0acc(__u: *mut unique_ptr_TqBytecodeArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqBytecodeArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqBytecodeArray>(*unique_ptr_TqBytecodeArray::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_c341(__u: *mut unique_ptr_TqBytecodeWrapper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqBytecodeWrapper::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqBytecodeWrapper>(
            *unique_ptr_TqBytecodeWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqCallSiteInfo_38a0(__u: *mut unique_ptr_TqCallSiteInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqCallSiteInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCallSiteInfo>(*unique_ptr_TqCallSiteInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCallableTask_31a7(__u: *mut unique_ptr_TqCallableTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqCallableTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCallableTask>(*unique_ptr_TqCallableTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCallbackTask_fbcd(__u: *mut unique_ptr_TqCallbackTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqCallbackTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCallbackTask>(*unique_ptr_TqCallbackTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCell_18d8(__u: *mut unique_ptr_TqCell) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqCell::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCell>(*unique_ptr_TqCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7194(__u: *mut unique_ptr_TqClassBoilerplate) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqClassBoilerplate::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqClassBoilerplate>(
            *unique_ptr_TqClassBoilerplate::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3948(__u: *mut unique_ptr_TqClosureFeedbackCellArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqClosureFeedbackCellArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqClosureFeedbackCellArray>(
            *unique_ptr_TqClosureFeedbackCellArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqConsString_7b4d(__u: *mut unique_ptr_TqConsString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqConsString::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqConsString>(*unique_ptr_TqConsString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqContext_b663(__u: *mut unique_ptr_TqContext) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqContext::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqContext>(*unique_ptr_TqContext::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqContextCell_de91(__u: *mut unique_ptr_TqContextCell) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqContextCell::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqContextCell>(*unique_ptr_TqContextCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCoverageInfo_5813(__u: *mut unique_ptr_TqCoverageInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqCoverageInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCoverageInfo>(*unique_ptr_TqCoverageInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_209e(__u: *mut unique_ptr_TqCppGCManagedBase) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqCppGCManagedBase::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCppGCManagedBase>(
            *unique_ptr_TqCppGCManagedBase::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_11e9(__u: *mut unique_ptr_TqCppHeapExternalObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqCppHeapExternalObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqCppHeapExternalObject>(
            *unique_ptr_TqCppHeapExternalObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqDataHandler_77cf(__u: *mut unique_ptr_TqDataHandler) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqDataHandler::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqDataHandler>(*unique_ptr_TqDataHandler::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqDebugInfo_e24a(__u: *mut unique_ptr_TqDebugInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqDebugInfo::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqDebugInfo>(*unique_ptr_TqDebugInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4681(__u: *mut unique_ptr_TqDebugScriptScopeInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqDebugScriptScopeInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqDebugScriptScopeInfo>(
            *unique_ptr_TqDebugScriptScopeInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_d400(__u: *mut unique_ptr_TqDescriptorArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqDescriptorArray::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqDescriptorArray>(
            *unique_ptr_TqDescriptorArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4905(__u: *mut unique_ptr_TqDictionaryTemplateInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqDictionaryTemplateInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqDictionaryTemplateInfo>(
            *unique_ptr_TqDictionaryTemplateInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5818(__u: *mut unique_ptr_TqEmbedderDataArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqEmbedderDataArray::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqEmbedderDataArray>(
            *unique_ptr_TqEmbedderDataArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqEnumCache_cd6d(__u: *mut unique_ptr_TqEnumCache) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqEnumCache::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqEnumCache>(*unique_ptr_TqEnumCache::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqErrorStackData_47ef(__u: *mut unique_ptr_TqErrorStackData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqErrorStackData::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqErrorStackData>(*unique_ptr_TqErrorStackData::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_85f7(__u: *mut unique_ptr_TqExposedTrustedObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqExposedTrustedObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqExposedTrustedObject>(
            *unique_ptr_TqExposedTrustedObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_514f(__u: *mut unique_ptr_TqExternalOneByteString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqExternalOneByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqExternalOneByteString>(
            *unique_ptr_TqExternalOneByteString::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_6427(__u: *mut unique_ptr_TqExternalTwoByteString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqExternalTwoByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqExternalTwoByteString>(
            *unique_ptr_TqExternalTwoByteString::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqFeedbackCell_bde4(__u: *mut unique_ptr_TqFeedbackCell) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFeedbackCell::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFeedbackCell>(*unique_ptr_TqFeedbackCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6632(__u: *mut unique_ptr_TqFeedbackMetadata) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFeedbackMetadata::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFeedbackMetadata>(
            *unique_ptr_TqFeedbackMetadata::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqFeedbackVector_be85(__u: *mut unique_ptr_TqFeedbackVector) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFeedbackVector::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFeedbackVector>(*unique_ptr_TqFeedbackVector::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqFixedArray_0d7c(__u: *mut unique_ptr_TqFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFixedArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFixedArray>(*unique_ptr_TqFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqFixedArrayBase_8fe9(__u: *mut unique_ptr_TqFixedArrayBase) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFixedArrayBase::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFixedArrayBase>(*unique_ptr_TqFixedArrayBase::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_a175(__u: *mut unique_ptr_TqFixedDoubleArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFixedDoubleArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFixedDoubleArray>(
            *unique_ptr_TqFixedDoubleArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_cc40(__u: *mut unique_ptr_TqForInEnumeratorHolder) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqForInEnumeratorHolder::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqForInEnumeratorHolder>(
            *unique_ptr_TqForInEnumeratorHolder::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqForeign_cb88(__u: *mut unique_ptr_TqForeign) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqForeign::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqForeign>(*unique_ptr_TqForeign::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4e0f(__u: *mut unique_ptr_TqFunctionTemplateInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFunctionTemplateInfo::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFunctionTemplateInfo>(
            *unique_ptr_TqFunctionTemplateInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f17d(__u: *mut unique_ptr_TqFunctionTemplateRareData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqFunctionTemplateRareData::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqFunctionTemplateRareData>(
            *unique_ptr_TqFunctionTemplateRareData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqHeapNumber_999a(__u: *mut unique_ptr_TqHeapNumber) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqHeapNumber::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqHeapNumber>(*unique_ptr_TqHeapNumber::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fd4f(__u: *mut unique_ptr_TqInterceptorInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqInterceptorInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqInterceptorInfo>(
            *unique_ptr_TqInterceptorInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_31d3(__u: *mut unique_ptr_TqInterpreterData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqInterpreterData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqInterpreterData>(
            *unique_ptr_TqInterpreterData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqIrRegExpData_6acc(__u: *mut unique_ptr_TqIrRegExpData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqIrRegExpData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqIrRegExpData>(*unique_ptr_TqIrRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_41c5(__u: *mut unique_ptr_TqJSAPIObjectWithEmbedderSlots) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSAPIObjectWithEmbedderSlots::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSAPIObjectWithEmbedderSlots>(
            *unique_ptr_TqJSAPIObjectWithEmbedderSlots::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3369(__u: *mut unique_ptr_TqJSArgumentsObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSArgumentsObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSArgumentsObject>(
            *unique_ptr_TqJSArgumentsObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSArray_5487(__u: *mut unique_ptr_TqJSArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSArray>(*unique_ptr_TqJSArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSArrayBuffer_fd6a(__u: *mut unique_ptr_TqJSArrayBuffer) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSArrayBuffer::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSArrayBuffer>(*unique_ptr_TqJSArrayBuffer::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_2875(__u: *mut unique_ptr_TqJSArrayBufferView) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSArrayBufferView::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSArrayBufferView>(
            *unique_ptr_TqJSArrayBufferView::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_2162(__u: *mut unique_ptr_TqJSArrayIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSArrayIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSArrayIterator>(
            *unique_ptr_TqJSArrayIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0e31(__u: *mut unique_ptr_TqJSAsyncDisposableStack) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSAsyncDisposableStack::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSAsyncDisposableStack>(
            *unique_ptr_TqJSAsyncDisposableStack::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_d6bd(__u: *mut unique_ptr_TqJSAsyncFromSyncIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSAsyncFromSyncIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSAsyncFromSyncIterator>(
            *unique_ptr_TqJSAsyncFromSyncIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_cc3c(__u: *mut unique_ptr_TqJSAsyncFunctionObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSAsyncFunctionObject::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSAsyncFunctionObject>(
            *unique_ptr_TqJSAsyncFunctionObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_48cf(__u: *mut unique_ptr_TqJSAsyncGeneratorObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSAsyncGeneratorObject::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSAsyncGeneratorObject>(
            *unique_ptr_TqJSAsyncGeneratorObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_18c8(__u: *mut unique_ptr_TqJSBoundFunction) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSBoundFunction::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSBoundFunction>(
            *unique_ptr_TqJSBoundFunction::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSCollator_3fcb(__u: *mut unique_ptr_TqJSCollator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSCollator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSCollator>(*unique_ptr_TqJSCollator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSCollection_8078(__u: *mut unique_ptr_TqJSCollection) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSCollection::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSCollection>(*unique_ptr_TqJSCollection::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a0cd(__u: *mut unique_ptr_TqJSCollectionIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSCollectionIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSCollectionIterator>(
            *unique_ptr_TqJSCollectionIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_6d8c(__u: *mut unique_ptr_TqJSCustomElementsObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSCustomElementsObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSCustomElementsObject>(
            *unique_ptr_TqJSCustomElementsObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSDataView_7cff(__u: *mut unique_ptr_TqJSDataView) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDataView::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDataView>(*unique_ptr_TqJSDataView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6573(__u: *mut unique_ptr_TqJSDataViewOrRabGsabDataView) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDataViewOrRabGsabDataView::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDataViewOrRabGsabDataView>(
            *unique_ptr_TqJSDataViewOrRabGsabDataView::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSDate_f771(__u: *mut unique_ptr_TqJSDate) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDate::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDate>(*unique_ptr_TqJSDate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_dde7(__u: *mut unique_ptr_TqJSDateTimeFormat) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDateTimeFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDateTimeFormat>(
            *unique_ptr_TqJSDateTimeFormat::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_d998(__u: *mut unique_ptr_TqJSDeferredModuleNamespace) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDeferredModuleNamespace::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDeferredModuleNamespace>(
            *unique_ptr_TqJSDeferredModuleNamespace::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ca57(__u: *mut unique_ptr_TqJSDetachedTypedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDetachedTypedArray::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDetachedTypedArray>(
            *unique_ptr_TqJSDetachedTypedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSDisplayNames_fa95(__u: *mut unique_ptr_TqJSDisplayNames) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDisplayNames::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDisplayNames>(*unique_ptr_TqJSDisplayNames::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_f6fd(__u: *mut unique_ptr_TqJSDisposableStackBase) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDisposableStackBase::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDisposableStackBase>(
            *unique_ptr_TqJSDisposableStackBase::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_e702(__u: *mut unique_ptr_TqJSDurationFormat) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDurationFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSDurationFormat>(
            *unique_ptr_TqJSDurationFormat::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_fc99(__u: *mut unique_ptr_TqJSExternalObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSExternalObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSExternalObject>(
            *unique_ptr_TqJSExternalObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_a6e6(__u: *mut unique_ptr_TqJSFinalizationRegistry) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSFinalizationRegistry::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSFinalizationRegistry>(
            *unique_ptr_TqJSFinalizationRegistry::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSFunction_aa99(__u: *mut unique_ptr_TqJSFunction) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSFunction::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSFunction>(*unique_ptr_TqJSFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f642(__u: *mut __Cr_unique_ptr_30c3_c30c3) -> Self {
        let this = Self {
            __ptr_: &raw mut (*__Cr_unique_ptr_30c3_c30c3::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSFunctionOrBoundFunctionOrWrappedFunction>(
            *__Cr_unique_ptr_30c3_c30c3::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4adb(__u: *mut unique_ptr_TqJSFunctionWithPrototype) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSFunctionWithPrototype::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSFunctionWithPrototype>(
            *unique_ptr_TqJSFunctionWithPrototype::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4a48(__u: *mut unique_ptr_TqJSFunctionWithoutPrototype) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSFunctionWithoutPrototype::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSFunctionWithoutPrototype>(
            *unique_ptr_TqJSFunctionWithoutPrototype::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_62b6(__u: *mut unique_ptr_TqJSGeneratorObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSGeneratorObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSGeneratorObject>(
            *unique_ptr_TqJSGeneratorObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSGlobalObject_e28c(__u: *mut unique_ptr_TqJSGlobalObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSGlobalObject::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSGlobalObject>(*unique_ptr_TqJSGlobalObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSGlobalProxy_eee3(__u: *mut unique_ptr_TqJSGlobalProxy) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSGlobalProxy::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSGlobalProxy>(*unique_ptr_TqJSGlobalProxy::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_d4d5(__u: *mut unique_ptr_TqJSIteratorConcatHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorConcatHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorConcatHelper>(
            *unique_ptr_TqJSIteratorConcatHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f2cf(__u: *mut unique_ptr_TqJSIteratorDropHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorDropHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorDropHelper>(
            *unique_ptr_TqJSIteratorDropHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_a5bd(__u: *mut unique_ptr_TqJSIteratorFilterHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorFilterHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorFilterHelper>(
            *unique_ptr_TqJSIteratorFilterHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_96f1(__u: *mut unique_ptr_TqJSIteratorFlatMapHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorFlatMapHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorFlatMapHelper>(
            *unique_ptr_TqJSIteratorFlatMapHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4d66(__u: *mut unique_ptr_TqJSIteratorHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorHelper::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorHelper>(
            *unique_ptr_TqJSIteratorHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f92d(__u: *mut unique_ptr_TqJSIteratorHelperSimple) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorHelperSimple::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorHelperSimple>(
            *unique_ptr_TqJSIteratorHelperSimple::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ec4e(__u: *mut unique_ptr_TqJSIteratorMapHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorMapHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorMapHelper>(
            *unique_ptr_TqJSIteratorMapHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_03af(__u: *mut unique_ptr_TqJSIteratorTakeHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorTakeHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorTakeHelper>(
            *unique_ptr_TqJSIteratorTakeHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b74a(__u: *mut unique_ptr_TqJSIteratorZipHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorZipHelper::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorZipHelper>(
            *unique_ptr_TqJSIteratorZipHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3c72(__u: *mut unique_ptr_TqJSIteratorZipKeyedHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorZipKeyedHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSIteratorZipKeyedHelper>(
            *unique_ptr_TqJSIteratorZipKeyedHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSListFormat_a889(__u: *mut unique_ptr_TqJSListFormat) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSListFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSListFormat>(*unique_ptr_TqJSListFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSLocale_2840(__u: *mut unique_ptr_TqJSLocale) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSLocale::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSLocale>(*unique_ptr_TqJSLocale::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSMap_179f(__u: *mut unique_ptr_TqJSMap) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSMap::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSMap>(*unique_ptr_TqJSMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSMapIterator_b33b(__u: *mut unique_ptr_TqJSMapIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSMapIterator::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSMapIterator>(*unique_ptr_TqJSMapIterator::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_7576(__u: *mut unique_ptr_TqJSMessageObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSMessageObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSMessageObject>(
            *unique_ptr_TqJSMessageObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_a465(__u: *mut unique_ptr_TqJSModuleNamespace) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSModuleNamespace::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSModuleNamespace>(
            *unique_ptr_TqJSModuleNamespace::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSNumberFormat_7416(__u: *mut unique_ptr_TqJSNumberFormat) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSNumberFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSNumberFormat>(*unique_ptr_TqJSNumberFormat::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSObject_5ce8(__u: *mut unique_ptr_TqJSObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSObject>(*unique_ptr_TqJSObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_8dde(__u: *mut unique_ptr_TqJSObjectWithEmbedderSlots) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSObjectWithEmbedderSlots::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSObjectWithEmbedderSlots>(
            *unique_ptr_TqJSObjectWithEmbedderSlots::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSPluralRules_5c02(__u: *mut unique_ptr_TqJSPluralRules) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSPluralRules::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSPluralRules>(*unique_ptr_TqJSPluralRules::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_4f5a(__u: *mut unique_ptr_TqJSPrimitiveWrapper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSPrimitiveWrapper::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSPrimitiveWrapper>(
            *unique_ptr_TqJSPrimitiveWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSPromise_c86c(__u: *mut unique_ptr_TqJSPromise) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSPromise::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSPromise>(*unique_ptr_TqJSPromise::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSProxy_9692(__u: *mut unique_ptr_TqJSProxy) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSProxy::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSProxy>(*unique_ptr_TqJSProxy::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_5a24(__u: *mut unique_ptr_TqJSRabGsabDataView) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSRabGsabDataView::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSRabGsabDataView>(
            *unique_ptr_TqJSRabGsabDataView::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSRawJson_9df6(__u: *mut unique_ptr_TqJSRawJson) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSRawJson::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSRawJson>(*unique_ptr_TqJSRawJson::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSReceiver_f18b(__u: *mut unique_ptr_TqJSReceiver) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSReceiver::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSReceiver>(*unique_ptr_TqJSReceiver::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSRegExp_b3b7(__u: *mut unique_ptr_TqJSRegExp) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSRegExp::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSRegExp>(*unique_ptr_TqJSRegExp::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e098(__u: *mut unique_ptr_TqJSRegExpStringIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSRegExpStringIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSRegExpStringIterator>(
            *unique_ptr_TqJSRegExpStringIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_c8ae(__u: *mut unique_ptr_TqJSRelativeTimeFormat) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSRelativeTimeFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSRelativeTimeFormat>(
            *unique_ptr_TqJSRelativeTimeFormat::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4dc2(__u: *mut unique_ptr_TqJSSegmentIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSegmentIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSegmentIterator>(
            *unique_ptr_TqJSSegmentIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSegmenter_dfc8(__u: *mut unique_ptr_TqJSSegmenter) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSegmenter::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSegmenter>(*unique_ptr_TqJSSegmenter::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSegments_ac52(__u: *mut unique_ptr_TqJSSegments) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSegments::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSegments>(*unique_ptr_TqJSSegments::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSet_2090(__u: *mut unique_ptr_TqJSSet) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSet::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSet>(*unique_ptr_TqJSSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSetIterator_ecc4(__u: *mut unique_ptr_TqJSSetIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSetIterator::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSetIterator>(*unique_ptr_TqJSSetIterator::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSShadowRealm_1959(__u: *mut unique_ptr_TqJSShadowRealm) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSShadowRealm::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSShadowRealm>(*unique_ptr_TqJSShadowRealm::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_d2e1(__u: *mut unique_ptr_TqJSSpecialObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSpecialObject::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSpecialObject>(
            *unique_ptr_TqJSSpecialObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_6df2(__u: *mut unique_ptr_TqJSStringIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSStringIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSStringIterator>(
            *unique_ptr_TqJSStringIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5316(__u: *mut unique_ptr_TqJSSyncDisposableStack) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSSyncDisposableStack::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSSyncDisposableStack>(
            *unique_ptr_TqJSSyncDisposableStack::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4186(__u: *mut unique_ptr_TqJSTemporalDuration) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalDuration::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalDuration>(
            *unique_ptr_TqJSTemporalDuration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3a60(__u: *mut unique_ptr_TqJSTemporalInstant) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalInstant::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalInstant>(
            *unique_ptr_TqJSTemporalInstant::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3025(__u: *mut unique_ptr_TqJSTemporalPlainDate) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainDate::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalPlainDate>(
            *unique_ptr_TqJSTemporalPlainDate::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_bb5a(__u: *mut unique_ptr_TqJSTemporalPlainDateTime) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainDateTime::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalPlainDateTime>(
            *unique_ptr_TqJSTemporalPlainDateTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b3e1(__u: *mut unique_ptr_TqJSTemporalPlainMonthDay) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainMonthDay::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalPlainMonthDay>(
            *unique_ptr_TqJSTemporalPlainMonthDay::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0dcc(__u: *mut unique_ptr_TqJSTemporalPlainTime) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainTime::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalPlainTime>(
            *unique_ptr_TqJSTemporalPlainTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_83bd(__u: *mut unique_ptr_TqJSTemporalPlainYearMonth) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainYearMonth::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalPlainYearMonth>(
            *unique_ptr_TqJSTemporalPlainYearMonth::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_52b3(__u: *mut unique_ptr_TqJSTemporalZonedDateTime) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTemporalZonedDateTime::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTemporalZonedDateTime>(
            *unique_ptr_TqJSTemporalZonedDateTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSTypedArray_cc9e(__u: *mut unique_ptr_TqJSTypedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSTypedArray::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSTypedArray>(*unique_ptr_TqJSTypedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0299(__u: *mut unique_ptr_TqJSV8BreakIterator) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSV8BreakIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSV8BreakIterator>(
            *unique_ptr_TqJSV8BreakIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_cc19(__u: *mut unique_ptr_TqJSValidIteratorWrapper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSValidIteratorWrapper::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSValidIteratorWrapper>(
            *unique_ptr_TqJSValidIteratorWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_cf52(__u: *mut unique_ptr_TqJSWeakCollection) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSWeakCollection::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSWeakCollection>(
            *unique_ptr_TqJSWeakCollection::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSWeakMap_bbd2(__u: *mut unique_ptr_TqJSWeakMap) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSWeakMap::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSWeakMap>(*unique_ptr_TqJSWeakMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSWeakRef_3c97(__u: *mut unique_ptr_TqJSWeakRef) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSWeakRef::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSWeakRef>(*unique_ptr_TqJSWeakRef::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSWeakSet_e2b4(__u: *mut unique_ptr_TqJSWeakSet) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSWeakSet::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSWeakSet>(*unique_ptr_TqJSWeakSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e2a3(__u: *mut unique_ptr_TqJSWrappedFunction) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSWrappedFunction::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqJSWrappedFunction>(
            *unique_ptr_TqJSWrappedFunction::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqMap_095d(__u: *mut unique_ptr_TqMap) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqMap::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqMap>(*unique_ptr_TqMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqMegaDomHandler_abdf(__u: *mut unique_ptr_TqMegaDomHandler) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqMegaDomHandler::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqMegaDomHandler>(*unique_ptr_TqMegaDomHandler::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqMicrotask_54e7(__u: *mut unique_ptr_TqMicrotask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqMicrotask::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqMicrotask>(*unique_ptr_TqMicrotask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqModule_0031(__u: *mut unique_ptr_TqModule) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqModule::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqModule>(*unique_ptr_TqModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqModuleRequest_1963(__u: *mut unique_ptr_TqModuleRequest) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqModuleRequest::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqModuleRequest>(*unique_ptr_TqModuleRequest::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqName_7bed(__u: *mut unique_ptr_TqName) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqName::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqName>(*unique_ptr_TqName::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_138a(__u: *mut unique_ptr_TqObjectBoilerplateDescription) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqObjectBoilerplateDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqObjectBoilerplateDescription>(
            *unique_ptr_TqObjectBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_c83b(__u: *mut unique_ptr_TqObjectTemplateInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqObjectTemplateInfo::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqObjectTemplateInfo>(
            *unique_ptr_TqObjectTemplateInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqOddball_688a(__u: *mut unique_ptr_TqOddball) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqOddball::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqOddball>(*unique_ptr_TqOddball::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fecd(__u: *mut unique_ptr_TqOnHeapBasicBlockProfilerData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqOnHeapBasicBlockProfilerData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqOnHeapBasicBlockProfilerData>(
            *unique_ptr_TqOnHeapBasicBlockProfilerData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqPreparseData_f440(__u: *mut unique_ptr_TqPreparseData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPreparseData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPreparseData>(*unique_ptr_TqPreparseData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0992(__u: *mut unique_ptr_TqPrimitiveHeapObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPrimitiveHeapObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPrimitiveHeapObject>(
            *unique_ptr_TqPrimitiveHeapObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_c1ea(__u: *mut unique_ptr_TqPromiseCapability) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseCapability::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPromiseCapability>(
            *unique_ptr_TqPromiseCapability::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_43b1(__u: *mut unique_ptr_TqPromiseFulfillReactionJobTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseFulfillReactionJobTask::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPromiseFulfillReactionJobTask>(
            *unique_ptr_TqPromiseFulfillReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0011(__u: *mut unique_ptr_TqPromiseReaction) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseReaction::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPromiseReaction>(
            *unique_ptr_TqPromiseReaction::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3e3b(__u: *mut unique_ptr_TqPromiseReactionJobTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseReactionJobTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPromiseReactionJobTask>(
            *unique_ptr_TqPromiseReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0329(__u: *mut unique_ptr_TqPromiseRejectReactionJobTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseRejectReactionJobTask::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPromiseRejectReactionJobTask>(
            *unique_ptr_TqPromiseRejectReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_e687(__u: *mut unique_ptr_TqPromiseResolveThenableJobTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseResolveThenableJobTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPromiseResolveThenableJobTask>(
            *unique_ptr_TqPromiseResolveThenableJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqPropertyArray_7088(__u: *mut unique_ptr_TqPropertyArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPropertyArray::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPropertyArray>(*unique_ptr_TqPropertyArray::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqPropertyCell_5ffc(__u: *mut unique_ptr_TqPropertyCell) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPropertyCell::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPropertyCell>(*unique_ptr_TqPropertyCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3477(__u: *mut unique_ptr_TqPropertyDescriptorObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPropertyDescriptorObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPropertyDescriptorObject>(
            *unique_ptr_TqPropertyDescriptorObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5b8a(__u: *mut unique_ptr_TqProtectedFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqProtectedFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqProtectedFixedArray>(
            *unique_ptr_TqProtectedFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4488(__u: *mut unique_ptr_TqProtectedWeakFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqProtectedWeakFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqProtectedWeakFixedArray>(
            *unique_ptr_TqProtectedWeakFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqPrototypeInfo_2b56(__u: *mut unique_ptr_TqPrototypeInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPrototypeInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPrototypeInfo>(*unique_ptr_TqPrototypeInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_0922(__u: *mut unique_ptr_TqPrototypeSharedClosureInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPrototypeSharedClosureInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqPrototypeSharedClosureInfo>(
            *unique_ptr_TqPrototypeSharedClosureInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_670c(__u: *mut unique_ptr_TqRegExpBoilerplateDescription) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqRegExpBoilerplateDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqRegExpBoilerplateDescription>(
            *unique_ptr_TqRegExpBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqRegExpData_5f50(__u: *mut unique_ptr_TqRegExpData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqRegExpData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqRegExpData>(*unique_ptr_TqRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_eb9e(__u: *mut unique_ptr_TqRegExpDataWrapper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqRegExpDataWrapper::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqRegExpDataWrapper>(
            *unique_ptr_TqRegExpDataWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4863(__u: *mut unique_ptr_TqRegExpMatchInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqRegExpMatchInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqRegExpMatchInfo>(
            *unique_ptr_TqRegExpMatchInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqScopeInfo_0db9(__u: *mut unique_ptr_TqScopeInfo) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqScopeInfo::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqScopeInfo>(*unique_ptr_TqScopeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqScript_654d(__u: *mut unique_ptr_TqScript) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqScript::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqScript>(*unique_ptr_TqScript::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a7aa(__u: *mut unique_ptr_TqScriptContextTable) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqScriptContextTable::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqScriptContextTable>(
            *unique_ptr_TqScriptContextTable::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqScriptOrModule_f32f(__u: *mut unique_ptr_TqScriptOrModule) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqScriptOrModule::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqScriptOrModule>(*unique_ptr_TqScriptOrModule::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_0257(__u: *mut unique_ptr_TqSeqOneByteString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSeqOneByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSeqOneByteString>(
            *unique_ptr_TqSeqOneByteString::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_7e81(__u: *mut unique_ptr_TqSeqTwoByteString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSeqTwoByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSeqTwoByteString>(
            *unique_ptr_TqSeqTwoByteString::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_09ff(__u: *mut unique_ptr_TqSharedFunctionInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSharedFunctionInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSharedFunctionInfo>(
            *unique_ptr_TqSharedFunctionInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b163(__u: *mut unique_ptr_TqSharedFunctionInfoWrapper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSharedFunctionInfoWrapper::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSharedFunctionInfoWrapper>(
            *unique_ptr_TqSharedFunctionInfoWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqSlicedString_b0cd(__u: *mut unique_ptr_TqSlicedString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSlicedString::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSlicedString>(*unique_ptr_TqSlicedString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0585(__u: *mut unique_ptr_TqSloppyArgumentsElements) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSloppyArgumentsElements::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSloppyArgumentsElements>(
            *unique_ptr_TqSloppyArgumentsElements::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_9b6d(__u: *mut unique_ptr_TqSmallOrderedHashMap) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSmallOrderedHashMap::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSmallOrderedHashMap>(
            *unique_ptr_TqSmallOrderedHashMap::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_8b93(__u: *mut unique_ptr_TqSmallOrderedHashSet) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSmallOrderedHashSet::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSmallOrderedHashSet>(
            *unique_ptr_TqSmallOrderedHashSet::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b5c2(__u: *mut unique_ptr_TqSmallOrderedHashTable) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSmallOrderedHashTable::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSmallOrderedHashTable>(
            *unique_ptr_TqSmallOrderedHashTable::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4dc9(__u: *mut unique_ptr_TqSmallOrderedNameDictionary) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSmallOrderedNameDictionary::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSmallOrderedNameDictionary>(
            *unique_ptr_TqSmallOrderedNameDictionary::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqSortState_912b(__u: *mut unique_ptr_TqSortState) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqSortState::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSortState>(*unique_ptr_TqSortState::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_06ff(__u: *mut unique_ptr_TqSourceTextModule) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSourceTextModule::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSourceTextModule>(
            *unique_ptr_TqSourceTextModule::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_1165(__u: *mut unique_ptr_TqSourceTextModuleInfoEntry) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSourceTextModuleInfoEntry::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSourceTextModuleInfoEntry>(
            *unique_ptr_TqSourceTextModuleInfoEntry::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqStackFrameInfo_77bf(__u: *mut unique_ptr_TqStackFrameInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqStackFrameInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqStackFrameInfo>(*unique_ptr_TqStackFrameInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqStackTraceInfo_defa(__u: *mut unique_ptr_TqStackTraceInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqStackTraceInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqStackTraceInfo>(*unique_ptr_TqStackTraceInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqString_438d(__u: *mut unique_ptr_TqString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqString::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqString>(*unique_ptr_TqString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqStruct_ff40(__u: *mut unique_ptr_TqStruct) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqStruct::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqStruct>(*unique_ptr_TqStruct::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2de6(__u: *mut unique_ptr_TqSwissNameDictionary) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSwissNameDictionary::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSwissNameDictionary>(
            *unique_ptr_TqSwissNameDictionary::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqSymbol_3fd3(__u: *mut unique_ptr_TqSymbol) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSymbol::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSymbol>(*unique_ptr_TqSymbol::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1b06(__u: *mut unique_ptr_TqSyntheticModule) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqSyntheticModule::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqSyntheticModule>(
            *unique_ptr_TqSyntheticModule::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqTemplateInfo_6836(__u: *mut unique_ptr_TqTemplateInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTemplateInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTemplateInfo>(*unique_ptr_TqTemplateInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1e77(__u: *mut unique_ptr_TqTemplateInfoWithProperties) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTemplateInfoWithProperties::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTemplateInfoWithProperties>(
            *unique_ptr_TqTemplateInfoWithProperties::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4820(__u: *mut unique_ptr_TqTemplateObjectDescription) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTemplateObjectDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTemplateObjectDescription>(
            *unique_ptr_TqTemplateObjectDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqThinString_7f68(__u: *mut unique_ptr_TqThinString) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqThinString::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqThinString>(*unique_ptr_TqThinString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_af51(__u: *mut unique_ptr_TqTrustedByteArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTrustedByteArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTrustedByteArray>(
            *unique_ptr_TqTrustedByteArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_92c8(__u: *mut unique_ptr_TqTrustedFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTrustedFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTrustedFixedArray>(
            *unique_ptr_TqTrustedFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_6cc6(__u: *mut unique_ptr_TqTrustedFixedArrayBase) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTrustedFixedArrayBase::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTrustedFixedArrayBase>(
            *unique_ptr_TqTrustedFixedArrayBase::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqTrustedForeign_2e6c(__u: *mut unique_ptr_TqTrustedForeign) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTrustedForeign::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTrustedForeign>(*unique_ptr_TqTrustedForeign::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqTrustedObject_88f2(__u: *mut unique_ptr_TqTrustedObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTrustedObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTrustedObject>(*unique_ptr_TqTrustedObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_1fe1(__u: *mut unique_ptr_TqTrustedWeakFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTrustedWeakFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTrustedWeakFixedArray>(
            *unique_ptr_TqTrustedWeakFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_f20a(__u: *mut unique_ptr_TqTurbofanBitsetType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurbofanBitsetType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurbofanBitsetType>(
            *unique_ptr_TqTurbofanBitsetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_fd5a(__u: *mut unique_ptr_TqTurbofanHeapConstantType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurbofanHeapConstantType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurbofanHeapConstantType>(
            *unique_ptr_TqTurbofanHeapConstantType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_dad0(__u: *mut unique_ptr_cfa2) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_cfa2::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurbofanOtherNumberConstantType>(
            *unique_ptr_cfa2::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b56a(__u: *mut unique_ptr_TqTurbofanRangeType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurbofanRangeType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurbofanRangeType>(
            *unique_ptr_TqTurbofanRangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqTurbofanType_d0f9(__u: *mut unique_ptr_TqTurbofanType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurbofanType::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurbofanType>(*unique_ptr_TqTurbofanType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d1ff(__u: *mut unique_ptr_TqTurbofanUnionType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurbofanUnionType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurbofanUnionType>(
            *unique_ptr_TqTurbofanUnionType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_d6c1(__u: *mut unique_ptr_TqTurboshaftFloat64RangeType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftFloat64RangeType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftFloat64RangeType>(
            *unique_ptr_TqTurboshaftFloat64RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_8c67(__u: *mut unique_ptr_TqTurboshaftFloat64SetType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftFloat64SetType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftFloat64SetType>(
            *unique_ptr_TqTurboshaftFloat64SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_7107(__u: *mut unique_ptr_TqTurboshaftFloat64Type) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftFloat64Type::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftFloat64Type>(
            *unique_ptr_TqTurboshaftFloat64Type::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftType_307a(__u: *mut unique_ptr_TqTurboshaftType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftType::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftType>(*unique_ptr_TqTurboshaftType::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_352f(__u: *mut unique_ptr_TqTurboshaftWord32RangeType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord32RangeType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftWord32RangeType>(
            *unique_ptr_TqTurboshaftWord32RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_04a6(__u: *mut unique_ptr_TqTurboshaftWord32SetType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord32SetType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftWord32SetType>(
            *unique_ptr_TqTurboshaftWord32SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_96d1(__u: *mut unique_ptr_TqTurboshaftWord32Type) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord32Type::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftWord32Type>(
            *unique_ptr_TqTurboshaftWord32Type::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_148f(__u: *mut unique_ptr_TqTurboshaftWord64RangeType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord64RangeType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftWord64RangeType>(
            *unique_ptr_TqTurboshaftWord64RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_fb70(__u: *mut unique_ptr_TqTurboshaftWord64SetType) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord64SetType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftWord64SetType>(
            *unique_ptr_TqTurboshaftWord64SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_81c3(__u: *mut unique_ptr_TqTurboshaftWord64Type) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord64Type::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqTurboshaftWord64Type>(
            *unique_ptr_TqTurboshaftWord64Type::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqUncompiledData_bde5(__u: *mut unique_ptr_TqUncompiledData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqUncompiledData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqUncompiledData>(*unique_ptr_TqUncompiledData::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_1d70(__u: *mut unique_ptr_TqUncompiledDataWithPreparseData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqUncompiledDataWithPreparseData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqUncompiledDataWithPreparseData>(
            *unique_ptr_TqUncompiledDataWithPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_173c(__u: *mut unique_ptr_b927) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_b927::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqUncompiledDataWithPreparseDataAndJob>(
            *unique_ptr_b927::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_76aa(__u: *mut unique_ptr_5d6f) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_5d6f::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqUncompiledDataWithoutPreparseData>(
            *unique_ptr_5d6f::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_e33e(__u: *mut __Cr_unique_ptr_0e67_a0e67) -> Self {
        let this = Self {
            __ptr_: &raw mut (*__Cr_unique_ptr_0e67_a0e67::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqUncompiledDataWithoutPreparseDataWithJob>(
            *__Cr_unique_ptr_0e67_a0e67::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0ec7(__u: *mut unique_ptr_TqUninitializedHeapNumber) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqUninitializedHeapNumber::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqUninitializedHeapNumber>(
            *unique_ptr_TqUninitializedHeapNumber::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmArray_6183(__u: *mut unique_ptr_TqWasmArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmArray>(*unique_ptr_TqWasmArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_38cd(__u: *mut unique_ptr_TqWasmCapiFunctionData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmCapiFunctionData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmCapiFunctionData>(
            *unique_ptr_TqWasmCapiFunctionData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_987b(__u: *mut unique_ptr_TqWasmContinuationObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmContinuationObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmContinuationObject>(
            *unique_ptr_TqWasmContinuationObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmCustomMap_f081(__u: *mut unique_ptr_TqWasmCustomMap) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmCustomMap::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmCustomMap>(*unique_ptr_TqWasmCustomMap::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_fbfd(__u: *mut unique_ptr_TqWasmCustomMapWrapper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmCustomMapWrapper::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmCustomMapWrapper>(
            *unique_ptr_TqWasmCustomMapWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_c3ab(__u: *mut unique_ptr_TqWasmExceptionTag) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmExceptionTag::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmExceptionTag>(
            *unique_ptr_TqWasmExceptionTag::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_7fad(__u: *mut unique_ptr_TqWasmExportedFunctionData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmExportedFunctionData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmExportedFunctionData>(
            *unique_ptr_TqWasmExportedFunctionData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_9c05(__u: *mut unique_ptr_TqWasmFastApiCallData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmFastApiCallData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmFastApiCallData>(
            *unique_ptr_TqWasmFastApiCallData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmFuncRef_1507(__u: *mut unique_ptr_TqWasmFuncRef) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmFuncRef::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmFuncRef>(*unique_ptr_TqWasmFuncRef::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_9270(__u: *mut unique_ptr_TqWasmFunctionData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmFunctionData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmFunctionData>(
            *unique_ptr_TqWasmFunctionData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_510b(__u: *mut unique_ptr_TqWasmGlobalObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmGlobalObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmGlobalObject>(
            *unique_ptr_TqWasmGlobalObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmImportData_1516(__u: *mut unique_ptr_TqWasmImportData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmImportData::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmImportData>(*unique_ptr_TqWasmImportData::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_5c86(__u: *mut unique_ptr_TqWasmInstanceObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmInstanceObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmInstanceObject>(
            *unique_ptr_TqWasmInstanceObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_e47e(__u: *mut unique_ptr_TqWasmInternalFunction) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmInternalFunction::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmInternalFunction>(
            *unique_ptr_TqWasmInternalFunction::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_cb1e(__u: *mut unique_ptr_TqWasmMemoryObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmMemoryObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmMemoryObject>(
            *unique_ptr_TqWasmMemoryObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_58c6(__u: *mut unique_ptr_TqWasmModuleObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmModuleObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmModuleObject>(
            *unique_ptr_TqWasmModuleObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmObject_0863(__u: *mut unique_ptr_TqWasmObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmObject>(*unique_ptr_TqWasmObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmResumeData_fbfe(__u: *mut unique_ptr_TqWasmResumeData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmResumeData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmResumeData>(*unique_ptr_TqWasmResumeData::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_e63b(__u: *mut unique_ptr_TqWasmStackObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmStackObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmStackObject>(
            *unique_ptr_TqWasmStackObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b100(__u: *mut unique_ptr_TqWasmStringViewIter) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmStringViewIter::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmStringViewIter>(
            *unique_ptr_TqWasmStringViewIter::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmStruct_9f50(__u: *mut unique_ptr_TqWasmStruct) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmStruct::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmStruct>(*unique_ptr_TqWasmStruct::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fbb0(__u: *mut unique_ptr_TqWasmSuspenderObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmSuspenderObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmSuspenderObject>(
            *unique_ptr_TqWasmSuspenderObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_37d0(__u: *mut unique_ptr_TqWasmSuspendingObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmSuspendingObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmSuspendingObject>(
            *unique_ptr_TqWasmSuspendingObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_a75d(__u: *mut unique_ptr_TqWasmTableObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmTableObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmTableObject>(
            *unique_ptr_TqWasmTableObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmTagObject_7043(__u: *mut unique_ptr_TqWasmTagObject) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmTagObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmTagObject>(*unique_ptr_TqWasmTagObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmTypeInfo_3414(__u: *mut unique_ptr_TqWasmTypeInfo) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWasmTypeInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWasmTypeInfo>(*unique_ptr_TqWasmTypeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWeakArrayList_f670(__u: *mut unique_ptr_TqWeakArrayList) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWeakArrayList::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWeakArrayList>(*unique_ptr_TqWeakArrayList::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqWeakCell_f92d(__u: *mut unique_ptr_TqWeakCell) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqWeakCell::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWeakCell>(*unique_ptr_TqWeakCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWeakFixedArray_b505(__u: *mut unique_ptr_TqWeakFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWeakFixedArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWeakFixedArray>(*unique_ptr_TqWeakFixedArray::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_3180(__u: *mut unique_ptr_TqWeakHomomorphicFixedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqWeakHomomorphicFixedArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<TqObject>::new::<TqWeakHomomorphicFixedArray>(
            *unique_ptr_TqWeakHomomorphicFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_unique_ptr_TqObject_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_TqObject_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4779c(this: *mut Self) { Self::reset_TqObject_ptr(this, std::ptr::null_mut::<TqObject>()); }

    #[inline]
    pub unsafe fn reset_TqObject_ptr(this: *mut Self, __p: *mut TqObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqObject> { _empty: 0, _of: std::marker::PhantomData }.call_TqObject_ptr(tmp);
        }
    }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ObjectProperty_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ObjectProperty_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6b4ec(this: *mut Self) {
        Self::reset_ObjectProperty_ptr(this, std::ptr::null_mut::<ObjectProperty>());
    }

    #[inline]
    pub unsafe fn reset_ObjectProperty_ptr(this: *mut Self, __p: *mut ObjectProperty) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ObjectProperty> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectProperty_ptr(tmp);
        }
    }
}

impl unique_ptr_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn __Cr_dtor_68286(this: *mut Self) {
        Self::__Cr_reset_ObjectPropertiesResult_ptr_82708(this, std::ptr::null_mut::<ObjectPropertiesResult>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_ObjectPropertiesResult_ptr_82708(this: *mut Self, __p: *mut ObjectPropertiesResult) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ObjectPropertiesResult> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectPropertiesResult_ptr(tmp);
        }
    }
}

impl unique_ptr_StackFrameResult {
    #[inline]
    pub unsafe fn __Cr_dtor_c4385(this: *mut Self) {
        Self::__Cr_reset_StackFrameResult_ptr_d76b0(this, std::ptr::null_mut::<StackFrameResult>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_StackFrameResult_ptr_d76b0(this: *mut Self, __p: *mut StackFrameResult) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StackFrameResult> { _empty: 0, _of: std::marker::PhantomData }
                .call_StackFrameResult_ptr(tmp);
        }
    }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn __Cr_dtor_bc153(this: *mut Self) {
        Self::reset_StructProperty_ptr(this, std::ptr::null_mut::<StructProperty>());
    }

    #[inline]
    pub unsafe fn reset_StructProperty_ptr(this: *mut Self, __p: *mut StructProperty) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StructProperty> { _empty: 0, _of: std::marker::PhantomData }
                .call_StructProperty_ptr(tmp);
        }
    }
}

impl unique_ptr_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_2005b(this: *mut Self) {
        Self::reset_TqAccessCheckInfo_ptr(this, std::ptr::null_mut::<TqAccessCheckInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqAccessCheckInfo_ptr(this: *mut Self, __p: *mut TqAccessCheckInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqAccessCheckInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqAccessCheckInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqAccessorInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_0fc08(this: *mut Self) {
        Self::reset_TqAccessorInfo_ptr(this, std::ptr::null_mut::<TqAccessorInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqAccessorInfo_ptr(this: *mut Self, __p: *mut TqAccessorInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqAccessorInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqAccessorInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_f2c67(this: *mut Self) {
        Self::reset_TqAliasedArgumentsEntry_ptr(this, std::ptr::null_mut::<TqAliasedArgumentsEntry>());
    }

    #[inline]
    pub unsafe fn reset_TqAliasedArgumentsEntry_ptr(this: *mut Self, __p: *mut TqAliasedArgumentsEntry) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqAliasedArgumentsEntry> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqAliasedArgumentsEntry_ptr(tmp);
        }
    }
}

impl unique_ptr_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn __Cr_dtor_b447c(this: *mut Self) {
        Self::reset_TqArrayBoilerplateDescription_ptr(this, std::ptr::null_mut::<TqArrayBoilerplateDescription>());
    }

    #[inline]
    pub unsafe fn reset_TqArrayBoilerplateDescription_ptr(this: *mut Self, __p: *mut TqArrayBoilerplateDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqArrayBoilerplateDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqArrayBoilerplateDescription_ptr(tmp);
        }
    }
}

impl unique_ptr_TqArrayList {
    #[inline]
    pub unsafe fn __Cr_dtor_b760e(this: *mut Self) {
        Self::reset_TqArrayList_ptr(this, std::ptr::null_mut::<TqArrayList>());
    }

    #[inline]
    pub unsafe fn reset_TqArrayList_ptr(this: *mut Self, __p: *mut TqArrayList) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqArrayList> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqArrayList_ptr(tmp);
        }
    }
}

impl unique_ptr_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn __Cr_dtor_9d945(this: *mut Self) {
        Self::reset_TqAsyncGeneratorRequest_ptr(this, std::ptr::null_mut::<TqAsyncGeneratorRequest>());
    }

    #[inline]
    pub unsafe fn reset_TqAsyncGeneratorRequest_ptr(this: *mut Self, __p: *mut TqAsyncGeneratorRequest) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqAsyncGeneratorRequest> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqAsyncGeneratorRequest_ptr(tmp);
        }
    }
}

impl unique_ptr_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn __Cr_dtor_dcd9b(this: *mut Self) {
        Self::reset_TqAsyncResumeTask_ptr(this, std::ptr::null_mut::<TqAsyncResumeTask>());
    }

    #[inline]
    pub unsafe fn reset_TqAsyncResumeTask_ptr(this: *mut Self, __p: *mut TqAsyncResumeTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqAsyncResumeTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqAsyncResumeTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqAtomRegExpData {
    #[inline]
    pub unsafe fn __Cr_dtor_85b88(this: *mut Self) {
        Self::reset_TqAtomRegExpData_ptr(this, std::ptr::null_mut::<TqAtomRegExpData>());
    }

    #[inline]
    pub unsafe fn reset_TqAtomRegExpData_ptr(this: *mut Self, __p: *mut TqAtomRegExpData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqAtomRegExpData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqAtomRegExpData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqBreakPoint {
    #[inline]
    pub unsafe fn __Cr_dtor_5ec5f(this: *mut Self) {
        Self::reset_TqBreakPoint_ptr(this, std::ptr::null_mut::<TqBreakPoint>());
    }

    #[inline]
    pub unsafe fn reset_TqBreakPoint_ptr(this: *mut Self, __p: *mut TqBreakPoint) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqBreakPoint> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqBreakPoint_ptr(tmp);
        }
    }
}

impl unique_ptr_TqBreakPointInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_4bb1f(this: *mut Self) {
        Self::reset_TqBreakPointInfo_ptr(this, std::ptr::null_mut::<TqBreakPointInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqBreakPointInfo_ptr(this: *mut Self, __p: *mut TqBreakPointInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqBreakPointInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqBreakPointInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqByteArray {
    #[inline]
    pub unsafe fn __Cr_dtor_9e9b4(this: *mut Self) {
        Self::reset_TqByteArray_ptr(this, std::ptr::null_mut::<TqByteArray>());
    }

    #[inline]
    pub unsafe fn reset_TqByteArray_ptr(this: *mut Self, __p: *mut TqByteArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqByteArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqByteArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqBytecodeArray {
    #[inline]
    pub unsafe fn __Cr_dtor_a851d(this: *mut Self) {
        Self::reset_TqBytecodeArray_ptr(this, std::ptr::null_mut::<TqBytecodeArray>());
    }

    #[inline]
    pub unsafe fn reset_TqBytecodeArray_ptr(this: *mut Self, __p: *mut TqBytecodeArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqBytecodeArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqBytecodeArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_9c09e(this: *mut Self) {
        Self::reset_TqBytecodeWrapper_ptr(this, std::ptr::null_mut::<TqBytecodeWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TqBytecodeWrapper_ptr(this: *mut Self, __p: *mut TqBytecodeWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqBytecodeWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqBytecodeWrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCallSiteInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_ff758(this: *mut Self) {
        Self::reset_TqCallSiteInfo_ptr(this, std::ptr::null_mut::<TqCallSiteInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqCallSiteInfo_ptr(this: *mut Self, __p: *mut TqCallSiteInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCallSiteInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqCallSiteInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCallableTask {
    #[inline]
    pub unsafe fn __Cr_dtor_f733e(this: *mut Self) {
        Self::reset_TqCallableTask_ptr(this, std::ptr::null_mut::<TqCallableTask>());
    }

    #[inline]
    pub unsafe fn reset_TqCallableTask_ptr(this: *mut Self, __p: *mut TqCallableTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCallableTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqCallableTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCallbackTask {
    #[inline]
    pub unsafe fn __Cr_dtor_7fb6f(this: *mut Self) {
        Self::reset_TqCallbackTask_ptr(this, std::ptr::null_mut::<TqCallbackTask>());
    }

    #[inline]
    pub unsafe fn reset_TqCallbackTask_ptr(this: *mut Self, __p: *mut TqCallbackTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCallbackTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqCallbackTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCell {
    #[inline]
    pub unsafe fn __Cr_dtor_90046(this: *mut Self) { Self::reset_TqCell_ptr(this, std::ptr::null_mut::<TqCell>()); }

    #[inline]
    pub unsafe fn reset_TqCell_ptr(this: *mut Self, __p: *mut TqCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCell> { _empty: 0, _of: std::marker::PhantomData }.call_TqCell_ptr(tmp);
        }
    }
}

impl unique_ptr_TqClassBoilerplate {
    #[inline]
    pub unsafe fn __Cr_dtor_c3feb(this: *mut Self) {
        Self::reset_TqClassBoilerplate_ptr(this, std::ptr::null_mut::<TqClassBoilerplate>());
    }

    #[inline]
    pub unsafe fn reset_TqClassBoilerplate_ptr(this: *mut Self, __p: *mut TqClassBoilerplate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqClassBoilerplate> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqClassBoilerplate_ptr(tmp);
        }
    }
}

impl unique_ptr_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn __Cr_dtor_10cce(this: *mut Self) {
        Self::reset_TqClosureFeedbackCellArray_ptr(this, std::ptr::null_mut::<TqClosureFeedbackCellArray>());
    }

    #[inline]
    pub unsafe fn reset_TqClosureFeedbackCellArray_ptr(this: *mut Self, __p: *mut TqClosureFeedbackCellArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqClosureFeedbackCellArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqClosureFeedbackCellArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqConsString {
    #[inline]
    pub unsafe fn __Cr_dtor_1d632(this: *mut Self) {
        Self::reset_TqConsString_ptr(this, std::ptr::null_mut::<TqConsString>());
    }

    #[inline]
    pub unsafe fn reset_TqConsString_ptr(this: *mut Self, __p: *mut TqConsString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqConsString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqConsString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqContext {
    #[inline]
    pub unsafe fn __Cr_dtor_5bb0a(this: *mut Self) {
        Self::reset_TqContext_ptr(this, std::ptr::null_mut::<TqContext>());
    }

    #[inline]
    pub unsafe fn reset_TqContext_ptr(this: *mut Self, __p: *mut TqContext) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqContext> { _empty: 0, _of: std::marker::PhantomData }.call_TqContext_ptr(tmp);
        }
    }
}

impl unique_ptr_TqContextCell {
    #[inline]
    pub unsafe fn __Cr_dtor_17fc8(this: *mut Self) {
        Self::reset_TqContextCell_ptr(this, std::ptr::null_mut::<TqContextCell>());
    }

    #[inline]
    pub unsafe fn reset_TqContextCell_ptr(this: *mut Self, __p: *mut TqContextCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqContextCell> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqContextCell_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCoverageInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_21f5b(this: *mut Self) {
        Self::reset_TqCoverageInfo_ptr(this, std::ptr::null_mut::<TqCoverageInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqCoverageInfo_ptr(this: *mut Self, __p: *mut TqCoverageInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCoverageInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqCoverageInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn __Cr_dtor_3eca3(this: *mut Self) {
        Self::reset_TqCppGCManagedBase_ptr(this, std::ptr::null_mut::<TqCppGCManagedBase>());
    }

    #[inline]
    pub unsafe fn reset_TqCppGCManagedBase_ptr(this: *mut Self, __p: *mut TqCppGCManagedBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCppGCManagedBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqCppGCManagedBase_ptr(tmp);
        }
    }
}

impl unique_ptr_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn __Cr_dtor_61fd0(this: *mut Self) {
        Self::reset_TqCppHeapExternalObject_ptr(this, std::ptr::null_mut::<TqCppHeapExternalObject>());
    }

    #[inline]
    pub unsafe fn reset_TqCppHeapExternalObject_ptr(this: *mut Self, __p: *mut TqCppHeapExternalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqCppHeapExternalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqCppHeapExternalObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqDataHandler {
    #[inline]
    pub unsafe fn __Cr_dtor_87632(this: *mut Self) {
        Self::reset_TqDataHandler_ptr(this, std::ptr::null_mut::<TqDataHandler>());
    }

    #[inline]
    pub unsafe fn reset_TqDataHandler_ptr(this: *mut Self, __p: *mut TqDataHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqDataHandler> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqDataHandler_ptr(tmp);
        }
    }
}

impl unique_ptr_TqDebugInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_f9b0b(this: *mut Self) {
        Self::reset_TqDebugInfo_ptr(this, std::ptr::null_mut::<TqDebugInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqDebugInfo_ptr(this: *mut Self, __p: *mut TqDebugInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqDebugInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqDebugInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_ea8e9(this: *mut Self) {
        Self::reset_TqDebugScriptScopeInfo_ptr(this, std::ptr::null_mut::<TqDebugScriptScopeInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqDebugScriptScopeInfo_ptr(this: *mut Self, __p: *mut TqDebugScriptScopeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqDebugScriptScopeInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqDebugScriptScopeInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqDescriptorArray {
    #[inline]
    pub unsafe fn __Cr_dtor_79d07(this: *mut Self) {
        Self::reset_TqDescriptorArray_ptr(this, std::ptr::null_mut::<TqDescriptorArray>());
    }

    #[inline]
    pub unsafe fn reset_TqDescriptorArray_ptr(this: *mut Self, __p: *mut TqDescriptorArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqDescriptorArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqDescriptorArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_5c3c8(this: *mut Self) {
        Self::reset_TqDictionaryTemplateInfo_ptr(this, std::ptr::null_mut::<TqDictionaryTemplateInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqDictionaryTemplateInfo_ptr(this: *mut Self, __p: *mut TqDictionaryTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqDictionaryTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqDictionaryTemplateInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn __Cr_dtor_f533a(this: *mut Self) {
        Self::reset_TqEmbedderDataArray_ptr(this, std::ptr::null_mut::<TqEmbedderDataArray>());
    }

    #[inline]
    pub unsafe fn reset_TqEmbedderDataArray_ptr(this: *mut Self, __p: *mut TqEmbedderDataArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqEmbedderDataArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqEmbedderDataArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqEnumCache {
    #[inline]
    pub unsafe fn __Cr_dtor_65866(this: *mut Self) {
        Self::reset_TqEnumCache_ptr(this, std::ptr::null_mut::<TqEnumCache>());
    }

    #[inline]
    pub unsafe fn reset_TqEnumCache_ptr(this: *mut Self, __p: *mut TqEnumCache) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqEnumCache> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqEnumCache_ptr(tmp);
        }
    }
}

impl unique_ptr_TqErrorStackData {
    #[inline]
    pub unsafe fn __Cr_dtor_30d99(this: *mut Self) {
        Self::reset_TqErrorStackData_ptr(this, std::ptr::null_mut::<TqErrorStackData>());
    }

    #[inline]
    pub unsafe fn reset_TqErrorStackData_ptr(this: *mut Self, __p: *mut TqErrorStackData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqErrorStackData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqErrorStackData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn __Cr_dtor_48016(this: *mut Self) {
        Self::reset_TqExposedTrustedObject_ptr(this, std::ptr::null_mut::<TqExposedTrustedObject>());
    }

    #[inline]
    pub unsafe fn reset_TqExposedTrustedObject_ptr(this: *mut Self, __p: *mut TqExposedTrustedObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqExposedTrustedObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqExposedTrustedObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqExternalOneByteString {
    #[inline]
    pub unsafe fn __Cr_dtor_29097(this: *mut Self) {
        Self::reset_TqExternalOneByteString_ptr(this, std::ptr::null_mut::<TqExternalOneByteString>());
    }

    #[inline]
    pub unsafe fn reset_TqExternalOneByteString_ptr(this: *mut Self, __p: *mut TqExternalOneByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqExternalOneByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqExternalOneByteString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn __Cr_dtor_7f3d0(this: *mut Self) {
        Self::reset_TqExternalTwoByteString_ptr(this, std::ptr::null_mut::<TqExternalTwoByteString>());
    }

    #[inline]
    pub unsafe fn reset_TqExternalTwoByteString_ptr(this: *mut Self, __p: *mut TqExternalTwoByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqExternalTwoByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqExternalTwoByteString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFeedbackCell {
    #[inline]
    pub unsafe fn __Cr_dtor_a55bf(this: *mut Self) {
        Self::reset_TqFeedbackCell_ptr(this, std::ptr::null_mut::<TqFeedbackCell>());
    }

    #[inline]
    pub unsafe fn reset_TqFeedbackCell_ptr(this: *mut Self, __p: *mut TqFeedbackCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFeedbackCell> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFeedbackCell_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn __Cr_dtor_e867a(this: *mut Self) {
        Self::reset_TqFeedbackMetadata_ptr(this, std::ptr::null_mut::<TqFeedbackMetadata>());
    }

    #[inline]
    pub unsafe fn reset_TqFeedbackMetadata_ptr(this: *mut Self, __p: *mut TqFeedbackMetadata) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFeedbackMetadata> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFeedbackMetadata_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFeedbackVector {
    #[inline]
    pub unsafe fn __Cr_dtor_60d2f(this: *mut Self) {
        Self::reset_TqFeedbackVector_ptr(this, std::ptr::null_mut::<TqFeedbackVector>());
    }

    #[inline]
    pub unsafe fn reset_TqFeedbackVector_ptr(this: *mut Self, __p: *mut TqFeedbackVector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFeedbackVector> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFeedbackVector_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_41a22(this: *mut Self) {
        Self::reset_TqFixedArray_ptr(this, std::ptr::null_mut::<TqFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqFixedArray_ptr(this: *mut Self, __p: *mut TqFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFixedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFixedArrayBase {
    #[inline]
    pub unsafe fn __Cr_dtor_12f48(this: *mut Self) {
        Self::reset_TqFixedArrayBase_ptr(this, std::ptr::null_mut::<TqFixedArrayBase>());
    }

    #[inline]
    pub unsafe fn reset_TqFixedArrayBase_ptr(this: *mut Self, __p: *mut TqFixedArrayBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFixedArrayBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFixedArrayBase_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn __Cr_dtor_ed045(this: *mut Self) {
        Self::reset_TqFixedDoubleArray_ptr(this, std::ptr::null_mut::<TqFixedDoubleArray>());
    }

    #[inline]
    pub unsafe fn reset_TqFixedDoubleArray_ptr(this: *mut Self, __p: *mut TqFixedDoubleArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFixedDoubleArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFixedDoubleArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn __Cr_dtor_e8eeb(this: *mut Self) {
        Self::reset_TqForInEnumeratorHolder_ptr(this, std::ptr::null_mut::<TqForInEnumeratorHolder>());
    }

    #[inline]
    pub unsafe fn reset_TqForInEnumeratorHolder_ptr(this: *mut Self, __p: *mut TqForInEnumeratorHolder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqForInEnumeratorHolder> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqForInEnumeratorHolder_ptr(tmp);
        }
    }
}

impl unique_ptr_TqForeign {
    #[inline]
    pub unsafe fn __Cr_dtor_0cc69(this: *mut Self) {
        Self::reset_TqForeign_ptr(this, std::ptr::null_mut::<TqForeign>());
    }

    #[inline]
    pub unsafe fn reset_TqForeign_ptr(this: *mut Self, __p: *mut TqForeign) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqForeign> { _empty: 0, _of: std::marker::PhantomData }.call_TqForeign_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_97bc8(this: *mut Self) {
        Self::reset_TqFunctionTemplateInfo_ptr(this, std::ptr::null_mut::<TqFunctionTemplateInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqFunctionTemplateInfo_ptr(this: *mut Self, __p: *mut TqFunctionTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFunctionTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFunctionTemplateInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn __Cr_dtor_f53ba(this: *mut Self) {
        Self::reset_TqFunctionTemplateRareData_ptr(this, std::ptr::null_mut::<TqFunctionTemplateRareData>());
    }

    #[inline]
    pub unsafe fn reset_TqFunctionTemplateRareData_ptr(this: *mut Self, __p: *mut TqFunctionTemplateRareData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqFunctionTemplateRareData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqFunctionTemplateRareData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqHeapNumber {
    #[inline]
    pub unsafe fn __Cr_dtor_5dc99(this: *mut Self) {
        Self::reset_TqHeapNumber_ptr(this, std::ptr::null_mut::<TqHeapNumber>());
    }

    #[inline]
    pub unsafe fn reset_TqHeapNumber_ptr(this: *mut Self, __p: *mut TqHeapNumber) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqHeapNumber> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqHeapNumber_ptr(tmp);
        }
    }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn __Cr_dtor_c27ac(this: *mut Self) {
        Self::reset_TqHeapObject_ptr(this, std::ptr::null_mut::<TqHeapObject>());
    }

    #[inline]
    pub unsafe fn reset_TqHeapObject_ptr(this: *mut Self, __p: *mut TqHeapObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqHeapObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqHeapObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqInterceptorInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_494ad(this: *mut Self) {
        Self::reset_TqInterceptorInfo_ptr(this, std::ptr::null_mut::<TqInterceptorInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqInterceptorInfo_ptr(this: *mut Self, __p: *mut TqInterceptorInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqInterceptorInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqInterceptorInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqInterpreterData {
    #[inline]
    pub unsafe fn __Cr_dtor_bd6b3(this: *mut Self) {
        Self::reset_TqInterpreterData_ptr(this, std::ptr::null_mut::<TqInterpreterData>());
    }

    #[inline]
    pub unsafe fn reset_TqInterpreterData_ptr(this: *mut Self, __p: *mut TqInterpreterData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqInterpreterData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqInterpreterData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqIrRegExpData {
    #[inline]
    pub unsafe fn __Cr_dtor_27fb8(this: *mut Self) {
        Self::reset_TqIrRegExpData_ptr(this, std::ptr::null_mut::<TqIrRegExpData>());
    }

    #[inline]
    pub unsafe fn reset_TqIrRegExpData_ptr(this: *mut Self, __p: *mut TqIrRegExpData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqIrRegExpData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqIrRegExpData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn __Cr_dtor_94b57(this: *mut Self) {
        Self::reset_TqJSAPIObjectWithEmbedderSlots_ptr(this, std::ptr::null_mut::<TqJSAPIObjectWithEmbedderSlots>());
    }

    #[inline]
    pub unsafe fn reset_TqJSAPIObjectWithEmbedderSlots_ptr(this: *mut Self, __p: *mut TqJSAPIObjectWithEmbedderSlots) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSAPIObjectWithEmbedderSlots> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSAPIObjectWithEmbedderSlots_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn __Cr_dtor_f5574(this: *mut Self) {
        Self::reset_TqJSArgumentsObject_ptr(this, std::ptr::null_mut::<TqJSArgumentsObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSArgumentsObject_ptr(this: *mut Self, __p: *mut TqJSArgumentsObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSArgumentsObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSArgumentsObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSArray {
    #[inline]
    pub unsafe fn __Cr_dtor_9d26b(this: *mut Self) {
        Self::reset_TqJSArray_ptr(this, std::ptr::null_mut::<TqJSArray>());
    }

    #[inline]
    pub unsafe fn reset_TqJSArray_ptr(this: *mut Self, __p: *mut TqJSArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSArray> { _empty: 0, _of: std::marker::PhantomData }.call_TqJSArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn __Cr_dtor_9d6ac(this: *mut Self) {
        Self::reset_TqJSArrayBuffer_ptr(this, std::ptr::null_mut::<TqJSArrayBuffer>());
    }

    #[inline]
    pub unsafe fn reset_TqJSArrayBuffer_ptr(this: *mut Self, __p: *mut TqJSArrayBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSArrayBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSArrayBuffer_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn __Cr_dtor_a68c2(this: *mut Self) {
        Self::reset_TqJSArrayBufferView_ptr(this, std::ptr::null_mut::<TqJSArrayBufferView>());
    }

    #[inline]
    pub unsafe fn reset_TqJSArrayBufferView_ptr(this: *mut Self, __p: *mut TqJSArrayBufferView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSArrayBufferView> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSArrayBufferView_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSArrayIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_d8348(this: *mut Self) {
        Self::reset_TqJSArrayIterator_ptr(this, std::ptr::null_mut::<TqJSArrayIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSArrayIterator_ptr(this: *mut Self, __p: *mut TqJSArrayIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSArrayIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSArrayIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn __Cr_dtor_d685c(this: *mut Self) {
        Self::reset_TqJSAsyncDisposableStack_ptr(this, std::ptr::null_mut::<TqJSAsyncDisposableStack>());
    }

    #[inline]
    pub unsafe fn reset_TqJSAsyncDisposableStack_ptr(this: *mut Self, __p: *mut TqJSAsyncDisposableStack) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSAsyncDisposableStack> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSAsyncDisposableStack_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_e9da1(this: *mut Self) {
        Self::reset_TqJSAsyncFromSyncIterator_ptr(this, std::ptr::null_mut::<TqJSAsyncFromSyncIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSAsyncFromSyncIterator_ptr(this: *mut Self, __p: *mut TqJSAsyncFromSyncIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSAsyncFromSyncIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSAsyncFromSyncIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn __Cr_dtor_5040f(this: *mut Self) {
        Self::reset_TqJSAsyncFunctionObject_ptr(this, std::ptr::null_mut::<TqJSAsyncFunctionObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSAsyncFunctionObject_ptr(this: *mut Self, __p: *mut TqJSAsyncFunctionObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSAsyncFunctionObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSAsyncFunctionObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn __Cr_dtor_29119(this: *mut Self) {
        Self::reset_TqJSAsyncGeneratorObject_ptr(this, std::ptr::null_mut::<TqJSAsyncGeneratorObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSAsyncGeneratorObject_ptr(this: *mut Self, __p: *mut TqJSAsyncGeneratorObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSAsyncGeneratorObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSAsyncGeneratorObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSBoundFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_02b68(this: *mut Self) {
        Self::reset_TqJSBoundFunction_ptr(this, std::ptr::null_mut::<TqJSBoundFunction>());
    }

    #[inline]
    pub unsafe fn reset_TqJSBoundFunction_ptr(this: *mut Self, __p: *mut TqJSBoundFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSBoundFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSBoundFunction_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSCollator {
    #[inline]
    pub unsafe fn __Cr_dtor_07e96(this: *mut Self) {
        Self::reset_TqJSCollator_ptr(this, std::ptr::null_mut::<TqJSCollator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSCollator_ptr(this: *mut Self, __p: *mut TqJSCollator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSCollator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSCollator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSCollection {
    #[inline]
    pub unsafe fn __Cr_dtor_1d051(this: *mut Self) {
        Self::reset_TqJSCollection_ptr(this, std::ptr::null_mut::<TqJSCollection>());
    }

    #[inline]
    pub unsafe fn reset_TqJSCollection_ptr(this: *mut Self, __p: *mut TqJSCollection) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSCollection> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSCollection_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_4f2ad(this: *mut Self) {
        Self::reset_TqJSCollectionIterator_ptr(this, std::ptr::null_mut::<TqJSCollectionIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSCollectionIterator_ptr(this: *mut Self, __p: *mut TqJSCollectionIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSCollectionIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSCollectionIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn __Cr_dtor_fb1d5(this: *mut Self) {
        Self::reset_TqJSCustomElementsObject_ptr(this, std::ptr::null_mut::<TqJSCustomElementsObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSCustomElementsObject_ptr(this: *mut Self, __p: *mut TqJSCustomElementsObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSCustomElementsObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSCustomElementsObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDataView {
    #[inline]
    pub unsafe fn __Cr_dtor_5f5c9(this: *mut Self) {
        Self::reset_TqJSDataView_ptr(this, std::ptr::null_mut::<TqJSDataView>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDataView_ptr(this: *mut Self, __p: *mut TqJSDataView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDataView> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDataView_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn __Cr_dtor_0b9cb(this: *mut Self) {
        Self::reset_TqJSDataViewOrRabGsabDataView_ptr(this, std::ptr::null_mut::<TqJSDataViewOrRabGsabDataView>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDataViewOrRabGsabDataView_ptr(this: *mut Self, __p: *mut TqJSDataViewOrRabGsabDataView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDataViewOrRabGsabDataView> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDataViewOrRabGsabDataView_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDate {
    #[inline]
    pub unsafe fn __Cr_dtor_39da7(this: *mut Self) { Self::reset_TqJSDate_ptr(this, std::ptr::null_mut::<TqJSDate>()); }

    #[inline]
    pub unsafe fn reset_TqJSDate_ptr(this: *mut Self, __p: *mut TqJSDate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDate> { _empty: 0, _of: std::marker::PhantomData }.call_TqJSDate_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn __Cr_dtor_433c0(this: *mut Self) {
        Self::reset_TqJSDateTimeFormat_ptr(this, std::ptr::null_mut::<TqJSDateTimeFormat>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDateTimeFormat_ptr(this: *mut Self, __p: *mut TqJSDateTimeFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDateTimeFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDateTimeFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn __Cr_dtor_ab6c9(this: *mut Self) {
        Self::reset_TqJSDeferredModuleNamespace_ptr(this, std::ptr::null_mut::<TqJSDeferredModuleNamespace>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDeferredModuleNamespace_ptr(this: *mut Self, __p: *mut TqJSDeferredModuleNamespace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDeferredModuleNamespace> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDeferredModuleNamespace_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_836ed(this: *mut Self) {
        Self::reset_TqJSDetachedTypedArray_ptr(this, std::ptr::null_mut::<TqJSDetachedTypedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDetachedTypedArray_ptr(this: *mut Self, __p: *mut TqJSDetachedTypedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDetachedTypedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDetachedTypedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDisplayNames {
    #[inline]
    pub unsafe fn __Cr_dtor_7a116(this: *mut Self) {
        Self::reset_TqJSDisplayNames_ptr(this, std::ptr::null_mut::<TqJSDisplayNames>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDisplayNames_ptr(this: *mut Self, __p: *mut TqJSDisplayNames) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDisplayNames> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDisplayNames_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn __Cr_dtor_755a1(this: *mut Self) {
        Self::reset_TqJSDisposableStackBase_ptr(this, std::ptr::null_mut::<TqJSDisposableStackBase>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDisposableStackBase_ptr(this: *mut Self, __p: *mut TqJSDisposableStackBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDisposableStackBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDisposableStackBase_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSDurationFormat {
    #[inline]
    pub unsafe fn __Cr_dtor_2115f(this: *mut Self) {
        Self::reset_TqJSDurationFormat_ptr(this, std::ptr::null_mut::<TqJSDurationFormat>());
    }

    #[inline]
    pub unsafe fn reset_TqJSDurationFormat_ptr(this: *mut Self, __p: *mut TqJSDurationFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSDurationFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSDurationFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSExternalObject {
    #[inline]
    pub unsafe fn __Cr_dtor_dd933(this: *mut Self) {
        Self::reset_TqJSExternalObject_ptr(this, std::ptr::null_mut::<TqJSExternalObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSExternalObject_ptr(this: *mut Self, __p: *mut TqJSExternalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSExternalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSExternalObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn __Cr_dtor_a755b(this: *mut Self) {
        Self::reset_TqJSFinalizationRegistry_ptr(this, std::ptr::null_mut::<TqJSFinalizationRegistry>());
    }

    #[inline]
    pub unsafe fn reset_TqJSFinalizationRegistry_ptr(this: *mut Self, __p: *mut TqJSFinalizationRegistry) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSFinalizationRegistry> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSFinalizationRegistry_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_0cdb5(this: *mut Self) {
        Self::reset_TqJSFunction_ptr(this, std::ptr::null_mut::<TqJSFunction>());
    }

    #[inline]
    pub unsafe fn reset_TqJSFunction_ptr(this: *mut Self, __p: *mut TqJSFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSFunction_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_30c3_c30c3 {
    #[inline]
    pub unsafe fn __Cr_dtor_aacaf(this: *mut Self) {
        Self::reset_TqJSFunctionOrBoundFunctionOrWrappedFunction_ptr(
            this,
            std::ptr::null_mut::<TqJSFunctionOrBoundFunctionOrWrappedFunction>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TqJSFunctionOrBoundFunctionOrWrappedFunction_ptr(
        this: *mut Self,
        __p: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSFunctionOrBoundFunctionOrWrappedFunction> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TqJSFunctionOrBoundFunctionOrWrappedFunction_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn __Cr_dtor_ec2b8(this: *mut Self) {
        Self::reset_TqJSFunctionWithPrototype_ptr(this, std::ptr::null_mut::<TqJSFunctionWithPrototype>());
    }

    #[inline]
    pub unsafe fn reset_TqJSFunctionWithPrototype_ptr(this: *mut Self, __p: *mut TqJSFunctionWithPrototype) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSFunctionWithPrototype> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSFunctionWithPrototype_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn __Cr_dtor_73f2d(this: *mut Self) {
        Self::reset_TqJSFunctionWithoutPrototype_ptr(this, std::ptr::null_mut::<TqJSFunctionWithoutPrototype>());
    }

    #[inline]
    pub unsafe fn reset_TqJSFunctionWithoutPrototype_ptr(this: *mut Self, __p: *mut TqJSFunctionWithoutPrototype) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSFunctionWithoutPrototype> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSFunctionWithoutPrototype_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn __Cr_dtor_19aec(this: *mut Self) {
        Self::reset_TqJSGeneratorObject_ptr(this, std::ptr::null_mut::<TqJSGeneratorObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSGeneratorObject_ptr(this: *mut Self, __p: *mut TqJSGeneratorObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSGeneratorObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSGeneratorObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSGlobalObject {
    #[inline]
    pub unsafe fn __Cr_dtor_f323d(this: *mut Self) {
        Self::reset_TqJSGlobalObject_ptr(this, std::ptr::null_mut::<TqJSGlobalObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSGlobalObject_ptr(this: *mut Self, __p: *mut TqJSGlobalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSGlobalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSGlobalObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn __Cr_dtor_cf986(this: *mut Self) {
        Self::reset_TqJSGlobalProxy_ptr(this, std::ptr::null_mut::<TqJSGlobalProxy>());
    }

    #[inline]
    pub unsafe fn reset_TqJSGlobalProxy_ptr(this: *mut Self, __p: *mut TqJSGlobalProxy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSGlobalProxy> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSGlobalProxy_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_9e4d9(this: *mut Self) {
        Self::reset_TqJSIteratorConcatHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorConcatHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorConcatHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorConcatHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorConcatHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorConcatHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_fc56d(this: *mut Self) {
        Self::reset_TqJSIteratorDropHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorDropHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorDropHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorDropHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorDropHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorDropHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_c23a0(this: *mut Self) {
        Self::reset_TqJSIteratorFilterHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorFilterHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorFilterHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorFilterHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorFilterHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorFilterHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_14a0f(this: *mut Self) {
        Self::reset_TqJSIteratorFlatMapHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorFlatMapHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorFlatMapHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorFlatMapHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorFlatMapHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorFlatMapHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_d27dc(this: *mut Self) {
        Self::reset_TqJSIteratorHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn __Cr_dtor_f9cd6(this: *mut Self) {
        Self::reset_TqJSIteratorHelperSimple_ptr(this, std::ptr::null_mut::<TqJSIteratorHelperSimple>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorHelperSimple_ptr(this: *mut Self, __p: *mut TqJSIteratorHelperSimple) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorHelperSimple> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorHelperSimple_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_da6e8(this: *mut Self) {
        Self::reset_TqJSIteratorMapHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorMapHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorMapHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorMapHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorMapHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorMapHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_89615(this: *mut Self) {
        Self::reset_TqJSIteratorTakeHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorTakeHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorTakeHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorTakeHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorTakeHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorTakeHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_5cc56(this: *mut Self) {
        Self::reset_TqJSIteratorZipHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorZipHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorZipHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorZipHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorZipHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorZipHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn __Cr_dtor_e13a2(this: *mut Self) {
        Self::reset_TqJSIteratorZipKeyedHelper_ptr(this, std::ptr::null_mut::<TqJSIteratorZipKeyedHelper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSIteratorZipKeyedHelper_ptr(this: *mut Self, __p: *mut TqJSIteratorZipKeyedHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSIteratorZipKeyedHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSIteratorZipKeyedHelper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSListFormat {
    #[inline]
    pub unsafe fn __Cr_dtor_4b4a6(this: *mut Self) {
        Self::reset_TqJSListFormat_ptr(this, std::ptr::null_mut::<TqJSListFormat>());
    }

    #[inline]
    pub unsafe fn reset_TqJSListFormat_ptr(this: *mut Self, __p: *mut TqJSListFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSListFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSListFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSLocale {
    #[inline]
    pub unsafe fn __Cr_dtor_7540c(this: *mut Self) {
        Self::reset_TqJSLocale_ptr(this, std::ptr::null_mut::<TqJSLocale>());
    }

    #[inline]
    pub unsafe fn reset_TqJSLocale_ptr(this: *mut Self, __p: *mut TqJSLocale) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSLocale> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSLocale_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSMap {
    #[inline]
    pub unsafe fn __Cr_dtor_8afe4(this: *mut Self) { Self::reset_TqJSMap_ptr(this, std::ptr::null_mut::<TqJSMap>()); }

    #[inline]
    pub unsafe fn reset_TqJSMap_ptr(this: *mut Self, __p: *mut TqJSMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSMap> { _empty: 0, _of: std::marker::PhantomData }.call_TqJSMap_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSMapIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_39a04(this: *mut Self) {
        Self::reset_TqJSMapIterator_ptr(this, std::ptr::null_mut::<TqJSMapIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSMapIterator_ptr(this: *mut Self, __p: *mut TqJSMapIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSMapIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSMapIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSMessageObject {
    #[inline]
    pub unsafe fn __Cr_dtor_599f4(this: *mut Self) {
        Self::reset_TqJSMessageObject_ptr(this, std::ptr::null_mut::<TqJSMessageObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSMessageObject_ptr(this: *mut Self, __p: *mut TqJSMessageObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSMessageObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSMessageObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn __Cr_dtor_b4ac7(this: *mut Self) {
        Self::reset_TqJSModuleNamespace_ptr(this, std::ptr::null_mut::<TqJSModuleNamespace>());
    }

    #[inline]
    pub unsafe fn reset_TqJSModuleNamespace_ptr(this: *mut Self, __p: *mut TqJSModuleNamespace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSModuleNamespace> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSModuleNamespace_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSNumberFormat {
    #[inline]
    pub unsafe fn __Cr_dtor_752a2(this: *mut Self) {
        Self::reset_TqJSNumberFormat_ptr(this, std::ptr::null_mut::<TqJSNumberFormat>());
    }

    #[inline]
    pub unsafe fn reset_TqJSNumberFormat_ptr(this: *mut Self, __p: *mut TqJSNumberFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSNumberFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSNumberFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSObject {
    #[inline]
    pub unsafe fn __Cr_dtor_acfa6(this: *mut Self) {
        Self::reset_TqJSObject_ptr(this, std::ptr::null_mut::<TqJSObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSObject_ptr(this: *mut Self, __p: *mut TqJSObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn __Cr_dtor_6352b(this: *mut Self) {
        Self::reset_TqJSObjectWithEmbedderSlots_ptr(this, std::ptr::null_mut::<TqJSObjectWithEmbedderSlots>());
    }

    #[inline]
    pub unsafe fn reset_TqJSObjectWithEmbedderSlots_ptr(this: *mut Self, __p: *mut TqJSObjectWithEmbedderSlots) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSObjectWithEmbedderSlots> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSObjectWithEmbedderSlots_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSPluralRules {
    #[inline]
    pub unsafe fn __Cr_dtor_d617c(this: *mut Self) {
        Self::reset_TqJSPluralRules_ptr(this, std::ptr::null_mut::<TqJSPluralRules>());
    }

    #[inline]
    pub unsafe fn reset_TqJSPluralRules_ptr(this: *mut Self, __p: *mut TqJSPluralRules) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSPluralRules> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSPluralRules_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_bbfd0(this: *mut Self) {
        Self::reset_TqJSPrimitiveWrapper_ptr(this, std::ptr::null_mut::<TqJSPrimitiveWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSPrimitiveWrapper_ptr(this: *mut Self, __p: *mut TqJSPrimitiveWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSPrimitiveWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSPrimitiveWrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSPromise {
    #[inline]
    pub unsafe fn __Cr_dtor_162f0(this: *mut Self) {
        Self::reset_TqJSPromise_ptr(this, std::ptr::null_mut::<TqJSPromise>());
    }

    #[inline]
    pub unsafe fn reset_TqJSPromise_ptr(this: *mut Self, __p: *mut TqJSPromise) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSPromise> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSPromise_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSProxy {
    #[inline]
    pub unsafe fn __Cr_dtor_7ffc4(this: *mut Self) {
        Self::reset_TqJSProxy_ptr(this, std::ptr::null_mut::<TqJSProxy>());
    }

    #[inline]
    pub unsafe fn reset_TqJSProxy_ptr(this: *mut Self, __p: *mut TqJSProxy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSProxy> { _empty: 0, _of: std::marker::PhantomData }.call_TqJSProxy_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn __Cr_dtor_6eb84(this: *mut Self) {
        Self::reset_TqJSRabGsabDataView_ptr(this, std::ptr::null_mut::<TqJSRabGsabDataView>());
    }

    #[inline]
    pub unsafe fn reset_TqJSRabGsabDataView_ptr(this: *mut Self, __p: *mut TqJSRabGsabDataView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSRabGsabDataView> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSRabGsabDataView_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSRawJson {
    #[inline]
    pub unsafe fn __Cr_dtor_40b58(this: *mut Self) {
        Self::reset_TqJSRawJson_ptr(this, std::ptr::null_mut::<TqJSRawJson>());
    }

    #[inline]
    pub unsafe fn reset_TqJSRawJson_ptr(this: *mut Self, __p: *mut TqJSRawJson) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSRawJson> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSRawJson_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSReceiver {
    #[inline]
    pub unsafe fn __Cr_dtor_8ccff(this: *mut Self) {
        Self::reset_TqJSReceiver_ptr(this, std::ptr::null_mut::<TqJSReceiver>());
    }

    #[inline]
    pub unsafe fn reset_TqJSReceiver_ptr(this: *mut Self, __p: *mut TqJSReceiver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSReceiver> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSReceiver_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSRegExp {
    #[inline]
    pub unsafe fn __Cr_dtor_44689(this: *mut Self) {
        Self::reset_TqJSRegExp_ptr(this, std::ptr::null_mut::<TqJSRegExp>());
    }

    #[inline]
    pub unsafe fn reset_TqJSRegExp_ptr(this: *mut Self, __p: *mut TqJSRegExp) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSRegExp> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSRegExp_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_b5464(this: *mut Self) {
        Self::reset_TqJSRegExpStringIterator_ptr(this, std::ptr::null_mut::<TqJSRegExpStringIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSRegExpStringIterator_ptr(this: *mut Self, __p: *mut TqJSRegExpStringIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSRegExpStringIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSRegExpStringIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn __Cr_dtor_7136e(this: *mut Self) {
        Self::reset_TqJSRelativeTimeFormat_ptr(this, std::ptr::null_mut::<TqJSRelativeTimeFormat>());
    }

    #[inline]
    pub unsafe fn reset_TqJSRelativeTimeFormat_ptr(this: *mut Self, __p: *mut TqJSRelativeTimeFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSRelativeTimeFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSRelativeTimeFormat_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_20542(this: *mut Self) {
        Self::reset_TqJSSegmentIterator_ptr(this, std::ptr::null_mut::<TqJSSegmentIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSSegmentIterator_ptr(this: *mut Self, __p: *mut TqJSSegmentIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSegmentIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSSegmentIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSegmenter {
    #[inline]
    pub unsafe fn __Cr_dtor_11422(this: *mut Self) {
        Self::reset_TqJSSegmenter_ptr(this, std::ptr::null_mut::<TqJSSegmenter>());
    }

    #[inline]
    pub unsafe fn reset_TqJSSegmenter_ptr(this: *mut Self, __p: *mut TqJSSegmenter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSegmenter> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSSegmenter_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSegments {
    #[inline]
    pub unsafe fn __Cr_dtor_32161(this: *mut Self) {
        Self::reset_TqJSSegments_ptr(this, std::ptr::null_mut::<TqJSSegments>());
    }

    #[inline]
    pub unsafe fn reset_TqJSSegments_ptr(this: *mut Self, __p: *mut TqJSSegments) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSegments> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSSegments_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSet {
    #[inline]
    pub unsafe fn __Cr_dtor_4df0b(this: *mut Self) { Self::reset_TqJSSet_ptr(this, std::ptr::null_mut::<TqJSSet>()); }

    #[inline]
    pub unsafe fn reset_TqJSSet_ptr(this: *mut Self, __p: *mut TqJSSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSet> { _empty: 0, _of: std::marker::PhantomData }.call_TqJSSet_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSetIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_409b6(this: *mut Self) {
        Self::reset_TqJSSetIterator_ptr(this, std::ptr::null_mut::<TqJSSetIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSSetIterator_ptr(this: *mut Self, __p: *mut TqJSSetIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSetIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSSetIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSShadowRealm {
    #[inline]
    pub unsafe fn __Cr_dtor_d31f4(this: *mut Self) {
        Self::reset_TqJSShadowRealm_ptr(this, std::ptr::null_mut::<TqJSShadowRealm>());
    }

    #[inline]
    pub unsafe fn reset_TqJSShadowRealm_ptr(this: *mut Self, __p: *mut TqJSShadowRealm) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSShadowRealm> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSShadowRealm_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSpecialObject {
    #[inline]
    pub unsafe fn __Cr_dtor_ba3f2(this: *mut Self) {
        Self::reset_TqJSSpecialObject_ptr(this, std::ptr::null_mut::<TqJSSpecialObject>());
    }

    #[inline]
    pub unsafe fn reset_TqJSSpecialObject_ptr(this: *mut Self, __p: *mut TqJSSpecialObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSpecialObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSSpecialObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSStringIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_02f8b(this: *mut Self) {
        Self::reset_TqJSStringIterator_ptr(this, std::ptr::null_mut::<TqJSStringIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSStringIterator_ptr(this: *mut Self, __p: *mut TqJSStringIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSStringIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSStringIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn __Cr_dtor_39e40(this: *mut Self) {
        Self::reset_TqJSSyncDisposableStack_ptr(this, std::ptr::null_mut::<TqJSSyncDisposableStack>());
    }

    #[inline]
    pub unsafe fn reset_TqJSSyncDisposableStack_ptr(this: *mut Self, __p: *mut TqJSSyncDisposableStack) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSSyncDisposableStack> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSSyncDisposableStack_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn __Cr_dtor_3935a(this: *mut Self) {
        Self::reset_TqJSTemporalDuration_ptr(this, std::ptr::null_mut::<TqJSTemporalDuration>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalDuration_ptr(this: *mut Self, __p: *mut TqJSTemporalDuration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalDuration> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalDuration_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn __Cr_dtor_acb2b(this: *mut Self) {
        Self::reset_TqJSTemporalInstant_ptr(this, std::ptr::null_mut::<TqJSTemporalInstant>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalInstant_ptr(this: *mut Self, __p: *mut TqJSTemporalInstant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalInstant> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalInstant_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn __Cr_dtor_f391b(this: *mut Self) {
        Self::reset_TqJSTemporalPlainDate_ptr(this, std::ptr::null_mut::<TqJSTemporalPlainDate>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalPlainDate_ptr(this: *mut Self, __p: *mut TqJSTemporalPlainDate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalPlainDate> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalPlainDate_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn __Cr_dtor_704b1(this: *mut Self) {
        Self::reset_TqJSTemporalPlainDateTime_ptr(this, std::ptr::null_mut::<TqJSTemporalPlainDateTime>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalPlainDateTime_ptr(this: *mut Self, __p: *mut TqJSTemporalPlainDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalPlainDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalPlainDateTime_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn __Cr_dtor_ce839(this: *mut Self) {
        Self::reset_TqJSTemporalPlainMonthDay_ptr(this, std::ptr::null_mut::<TqJSTemporalPlainMonthDay>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalPlainMonthDay_ptr(this: *mut Self, __p: *mut TqJSTemporalPlainMonthDay) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalPlainMonthDay> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalPlainMonthDay_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn __Cr_dtor_fa978(this: *mut Self) {
        Self::reset_TqJSTemporalPlainTime_ptr(this, std::ptr::null_mut::<TqJSTemporalPlainTime>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalPlainTime_ptr(this: *mut Self, __p: *mut TqJSTemporalPlainTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalPlainTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalPlainTime_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn __Cr_dtor_bc2f6(this: *mut Self) {
        Self::reset_TqJSTemporalPlainYearMonth_ptr(this, std::ptr::null_mut::<TqJSTemporalPlainYearMonth>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalPlainYearMonth_ptr(this: *mut Self, __p: *mut TqJSTemporalPlainYearMonth) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalPlainYearMonth> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalPlainYearMonth_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn __Cr_dtor_86214(this: *mut Self) {
        Self::reset_TqJSTemporalZonedDateTime_ptr(this, std::ptr::null_mut::<TqJSTemporalZonedDateTime>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTemporalZonedDateTime_ptr(this: *mut Self, __p: *mut TqJSTemporalZonedDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTemporalZonedDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTemporalZonedDateTime_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSTypedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_06482(this: *mut Self) {
        Self::reset_TqJSTypedArray_ptr(this, std::ptr::null_mut::<TqJSTypedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqJSTypedArray_ptr(this: *mut Self, __p: *mut TqJSTypedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSTypedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSTypedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn __Cr_dtor_f7e03(this: *mut Self) {
        Self::reset_TqJSV8BreakIterator_ptr(this, std::ptr::null_mut::<TqJSV8BreakIterator>());
    }

    #[inline]
    pub unsafe fn reset_TqJSV8BreakIterator_ptr(this: *mut Self, __p: *mut TqJSV8BreakIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSV8BreakIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSV8BreakIterator_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_22ec0(this: *mut Self) {
        Self::reset_TqJSValidIteratorWrapper_ptr(this, std::ptr::null_mut::<TqJSValidIteratorWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TqJSValidIteratorWrapper_ptr(this: *mut Self, __p: *mut TqJSValidIteratorWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSValidIteratorWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSValidIteratorWrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakCollection {
    #[inline]
    pub unsafe fn __Cr_dtor_e0655(this: *mut Self) {
        Self::reset_TqJSWeakCollection_ptr(this, std::ptr::null_mut::<TqJSWeakCollection>());
    }

    #[inline]
    pub unsafe fn reset_TqJSWeakCollection_ptr(this: *mut Self, __p: *mut TqJSWeakCollection) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSWeakCollection> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSWeakCollection_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakMap {
    #[inline]
    pub unsafe fn __Cr_dtor_d1196(this: *mut Self) {
        Self::reset_TqJSWeakMap_ptr(this, std::ptr::null_mut::<TqJSWeakMap>());
    }

    #[inline]
    pub unsafe fn reset_TqJSWeakMap_ptr(this: *mut Self, __p: *mut TqJSWeakMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSWeakMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSWeakMap_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakRef {
    #[inline]
    pub unsafe fn __Cr_dtor_ae7c1(this: *mut Self) {
        Self::reset_TqJSWeakRef_ptr(this, std::ptr::null_mut::<TqJSWeakRef>());
    }

    #[inline]
    pub unsafe fn reset_TqJSWeakRef_ptr(this: *mut Self, __p: *mut TqJSWeakRef) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSWeakRef> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSWeakRef_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakSet {
    #[inline]
    pub unsafe fn __Cr_dtor_9b731(this: *mut Self) {
        Self::reset_TqJSWeakSet_ptr(this, std::ptr::null_mut::<TqJSWeakSet>());
    }

    #[inline]
    pub unsafe fn reset_TqJSWeakSet_ptr(this: *mut Self, __p: *mut TqJSWeakSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSWeakSet> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSWeakSet_ptr(tmp);
        }
    }
}

impl unique_ptr_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_dac65(this: *mut Self) {
        Self::reset_TqJSWrappedFunction_ptr(this, std::ptr::null_mut::<TqJSWrappedFunction>());
    }

    #[inline]
    pub unsafe fn reset_TqJSWrappedFunction_ptr(this: *mut Self, __p: *mut TqJSWrappedFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqJSWrappedFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqJSWrappedFunction_ptr(tmp);
        }
    }
}

impl unique_ptr_TqMap {
    #[inline]
    pub unsafe fn __Cr_dtor_db404(this: *mut Self) { Self::reset_TqMap_ptr(this, std::ptr::null_mut::<TqMap>()); }

    #[inline]
    pub unsafe fn reset_TqMap_ptr(this: *mut Self, __p: *mut TqMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqMap> { _empty: 0, _of: std::marker::PhantomData }.call_TqMap_ptr(tmp);
        }
    }
}

impl unique_ptr_TqMegaDomHandler {
    #[inline]
    pub unsafe fn __Cr_dtor_88740(this: *mut Self) {
        Self::reset_TqMegaDomHandler_ptr(this, std::ptr::null_mut::<TqMegaDomHandler>());
    }

    #[inline]
    pub unsafe fn reset_TqMegaDomHandler_ptr(this: *mut Self, __p: *mut TqMegaDomHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqMegaDomHandler> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqMegaDomHandler_ptr(tmp);
        }
    }
}

impl unique_ptr_TqMicrotask {
    #[inline]
    pub unsafe fn __Cr_dtor_8953e(this: *mut Self) {
        Self::reset_TqMicrotask_ptr(this, std::ptr::null_mut::<TqMicrotask>());
    }

    #[inline]
    pub unsafe fn reset_TqMicrotask_ptr(this: *mut Self, __p: *mut TqMicrotask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqMicrotask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqMicrotask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqModule {
    #[inline]
    pub unsafe fn __Cr_dtor_99cee(this: *mut Self) { Self::reset_TqModule_ptr(this, std::ptr::null_mut::<TqModule>()); }

    #[inline]
    pub unsafe fn reset_TqModule_ptr(this: *mut Self, __p: *mut TqModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqModule> { _empty: 0, _of: std::marker::PhantomData }.call_TqModule_ptr(tmp);
        }
    }
}

impl unique_ptr_TqModuleRequest {
    #[inline]
    pub unsafe fn __Cr_dtor_cf9a2(this: *mut Self) {
        Self::reset_TqModuleRequest_ptr(this, std::ptr::null_mut::<TqModuleRequest>());
    }

    #[inline]
    pub unsafe fn reset_TqModuleRequest_ptr(this: *mut Self, __p: *mut TqModuleRequest) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqModuleRequest> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqModuleRequest_ptr(tmp);
        }
    }
}

impl unique_ptr_TqName {
    #[inline]
    pub unsafe fn __Cr_dtor_c7fcc(this: *mut Self) { Self::reset_TqName_ptr(this, std::ptr::null_mut::<TqName>()); }

    #[inline]
    pub unsafe fn reset_TqName_ptr(this: *mut Self, __p: *mut TqName) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqName> { _empty: 0, _of: std::marker::PhantomData }.call_TqName_ptr(tmp);
        }
    }
}

impl unique_ptr_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn __Cr_dtor_0a19c(this: *mut Self) {
        Self::reset_TqObjectBoilerplateDescription_ptr(this, std::ptr::null_mut::<TqObjectBoilerplateDescription>());
    }

    #[inline]
    pub unsafe fn reset_TqObjectBoilerplateDescription_ptr(this: *mut Self, __p: *mut TqObjectBoilerplateDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqObjectBoilerplateDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqObjectBoilerplateDescription_ptr(tmp);
        }
    }
}

impl unique_ptr_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_38ddb(this: *mut Self) {
        Self::reset_TqObjectTemplateInfo_ptr(this, std::ptr::null_mut::<TqObjectTemplateInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqObjectTemplateInfo_ptr(this: *mut Self, __p: *mut TqObjectTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqObjectTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqObjectTemplateInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqOddball {
    #[inline]
    pub unsafe fn __Cr_dtor_93631(this: *mut Self) {
        Self::reset_TqOddball_ptr(this, std::ptr::null_mut::<TqOddball>());
    }

    #[inline]
    pub unsafe fn reset_TqOddball_ptr(this: *mut Self, __p: *mut TqOddball) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqOddball> { _empty: 0, _of: std::marker::PhantomData }.call_TqOddball_ptr(tmp);
        }
    }
}

impl unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn __Cr_dtor_b345f(this: *mut Self) {
        Self::reset_TqOnHeapBasicBlockProfilerData_ptr(this, std::ptr::null_mut::<TqOnHeapBasicBlockProfilerData>());
    }

    #[inline]
    pub unsafe fn reset_TqOnHeapBasicBlockProfilerData_ptr(this: *mut Self, __p: *mut TqOnHeapBasicBlockProfilerData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqOnHeapBasicBlockProfilerData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqOnHeapBasicBlockProfilerData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPreparseData {
    #[inline]
    pub unsafe fn __Cr_dtor_beb4f(this: *mut Self) {
        Self::reset_TqPreparseData_ptr(this, std::ptr::null_mut::<TqPreparseData>());
    }

    #[inline]
    pub unsafe fn reset_TqPreparseData_ptr(this: *mut Self, __p: *mut TqPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPreparseData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn __Cr_dtor_d0a8d(this: *mut Self) {
        Self::reset_TqPrimitiveHeapObject_ptr(this, std::ptr::null_mut::<TqPrimitiveHeapObject>());
    }

    #[inline]
    pub unsafe fn reset_TqPrimitiveHeapObject_ptr(this: *mut Self, __p: *mut TqPrimitiveHeapObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPrimitiveHeapObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPrimitiveHeapObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPromiseCapability {
    #[inline]
    pub unsafe fn __Cr_dtor_5cd9c(this: *mut Self) {
        Self::reset_TqPromiseCapability_ptr(this, std::ptr::null_mut::<TqPromiseCapability>());
    }

    #[inline]
    pub unsafe fn reset_TqPromiseCapability_ptr(this: *mut Self, __p: *mut TqPromiseCapability) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPromiseCapability> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPromiseCapability_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn __Cr_dtor_9d477(this: *mut Self) {
        Self::reset_TqPromiseFulfillReactionJobTask_ptr(this, std::ptr::null_mut::<TqPromiseFulfillReactionJobTask>());
    }

    #[inline]
    pub unsafe fn reset_TqPromiseFulfillReactionJobTask_ptr(
        this: *mut Self,
        __p: *mut TqPromiseFulfillReactionJobTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPromiseFulfillReactionJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPromiseFulfillReactionJobTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPromiseReaction {
    #[inline]
    pub unsafe fn __Cr_dtor_b4d72(this: *mut Self) {
        Self::reset_TqPromiseReaction_ptr(this, std::ptr::null_mut::<TqPromiseReaction>());
    }

    #[inline]
    pub unsafe fn reset_TqPromiseReaction_ptr(this: *mut Self, __p: *mut TqPromiseReaction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPromiseReaction> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPromiseReaction_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn __Cr_dtor_1206d(this: *mut Self) {
        Self::reset_TqPromiseReactionJobTask_ptr(this, std::ptr::null_mut::<TqPromiseReactionJobTask>());
    }

    #[inline]
    pub unsafe fn reset_TqPromiseReactionJobTask_ptr(this: *mut Self, __p: *mut TqPromiseReactionJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPromiseReactionJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPromiseReactionJobTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn __Cr_dtor_ed3f7(this: *mut Self) {
        Self::reset_TqPromiseRejectReactionJobTask_ptr(this, std::ptr::null_mut::<TqPromiseRejectReactionJobTask>());
    }

    #[inline]
    pub unsafe fn reset_TqPromiseRejectReactionJobTask_ptr(this: *mut Self, __p: *mut TqPromiseRejectReactionJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPromiseRejectReactionJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPromiseRejectReactionJobTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn __Cr_dtor_9f28b(this: *mut Self) {
        Self::reset_TqPromiseResolveThenableJobTask_ptr(this, std::ptr::null_mut::<TqPromiseResolveThenableJobTask>());
    }

    #[inline]
    pub unsafe fn reset_TqPromiseResolveThenableJobTask_ptr(
        this: *mut Self,
        __p: *mut TqPromiseResolveThenableJobTask,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPromiseResolveThenableJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPromiseResolveThenableJobTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPropertyArray {
    #[inline]
    pub unsafe fn __Cr_dtor_f8baa(this: *mut Self) {
        Self::reset_TqPropertyArray_ptr(this, std::ptr::null_mut::<TqPropertyArray>());
    }

    #[inline]
    pub unsafe fn reset_TqPropertyArray_ptr(this: *mut Self, __p: *mut TqPropertyArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPropertyArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPropertyArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPropertyCell {
    #[inline]
    pub unsafe fn __Cr_dtor_2a6de(this: *mut Self) {
        Self::reset_TqPropertyCell_ptr(this, std::ptr::null_mut::<TqPropertyCell>());
    }

    #[inline]
    pub unsafe fn reset_TqPropertyCell_ptr(this: *mut Self, __p: *mut TqPropertyCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPropertyCell> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPropertyCell_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn __Cr_dtor_740b2(this: *mut Self) {
        Self::reset_TqPropertyDescriptorObject_ptr(this, std::ptr::null_mut::<TqPropertyDescriptorObject>());
    }

    #[inline]
    pub unsafe fn reset_TqPropertyDescriptorObject_ptr(this: *mut Self, __p: *mut TqPropertyDescriptorObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPropertyDescriptorObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPropertyDescriptorObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_26544(this: *mut Self) {
        Self::reset_TqProtectedFixedArray_ptr(this, std::ptr::null_mut::<TqProtectedFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqProtectedFixedArray_ptr(this: *mut Self, __p: *mut TqProtectedFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqProtectedFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqProtectedFixedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_af7bd(this: *mut Self) {
        Self::reset_TqProtectedWeakFixedArray_ptr(this, std::ptr::null_mut::<TqProtectedWeakFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqProtectedWeakFixedArray_ptr(this: *mut Self, __p: *mut TqProtectedWeakFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqProtectedWeakFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqProtectedWeakFixedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPrototypeInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_9427c(this: *mut Self) {
        Self::reset_TqPrototypeInfo_ptr(this, std::ptr::null_mut::<TqPrototypeInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqPrototypeInfo_ptr(this: *mut Self, __p: *mut TqPrototypeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPrototypeInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPrototypeInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_40e2a(this: *mut Self) {
        Self::reset_TqPrototypeSharedClosureInfo_ptr(this, std::ptr::null_mut::<TqPrototypeSharedClosureInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqPrototypeSharedClosureInfo_ptr(this: *mut Self, __p: *mut TqPrototypeSharedClosureInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqPrototypeSharedClosureInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqPrototypeSharedClosureInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn __Cr_dtor_e0905(this: *mut Self) {
        Self::reset_TqRegExpBoilerplateDescription_ptr(this, std::ptr::null_mut::<TqRegExpBoilerplateDescription>());
    }

    #[inline]
    pub unsafe fn reset_TqRegExpBoilerplateDescription_ptr(this: *mut Self, __p: *mut TqRegExpBoilerplateDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqRegExpBoilerplateDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqRegExpBoilerplateDescription_ptr(tmp);
        }
    }
}

impl unique_ptr_TqRegExpData {
    #[inline]
    pub unsafe fn __Cr_dtor_2772f(this: *mut Self) {
        Self::reset_TqRegExpData_ptr(this, std::ptr::null_mut::<TqRegExpData>());
    }

    #[inline]
    pub unsafe fn reset_TqRegExpData_ptr(this: *mut Self, __p: *mut TqRegExpData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqRegExpData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqRegExpData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_9bfae(this: *mut Self) {
        Self::reset_TqRegExpDataWrapper_ptr(this, std::ptr::null_mut::<TqRegExpDataWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TqRegExpDataWrapper_ptr(this: *mut Self, __p: *mut TqRegExpDataWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqRegExpDataWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqRegExpDataWrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_edf67(this: *mut Self) {
        Self::reset_TqRegExpMatchInfo_ptr(this, std::ptr::null_mut::<TqRegExpMatchInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqRegExpMatchInfo_ptr(this: *mut Self, __p: *mut TqRegExpMatchInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqRegExpMatchInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqRegExpMatchInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqScopeInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_ea269(this: *mut Self) {
        Self::reset_TqScopeInfo_ptr(this, std::ptr::null_mut::<TqScopeInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqScopeInfo_ptr(this: *mut Self, __p: *mut TqScopeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqScopeInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqScopeInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqScript {
    #[inline]
    pub unsafe fn __Cr_dtor_7daf0(this: *mut Self) { Self::reset_TqScript_ptr(this, std::ptr::null_mut::<TqScript>()); }

    #[inline]
    pub unsafe fn reset_TqScript_ptr(this: *mut Self, __p: *mut TqScript) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqScript> { _empty: 0, _of: std::marker::PhantomData }.call_TqScript_ptr(tmp);
        }
    }
}

impl unique_ptr_TqScriptContextTable {
    #[inline]
    pub unsafe fn __Cr_dtor_e05fe(this: *mut Self) {
        Self::reset_TqScriptContextTable_ptr(this, std::ptr::null_mut::<TqScriptContextTable>());
    }

    #[inline]
    pub unsafe fn reset_TqScriptContextTable_ptr(this: *mut Self, __p: *mut TqScriptContextTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqScriptContextTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqScriptContextTable_ptr(tmp);
        }
    }
}

impl unique_ptr_TqScriptOrModule {
    #[inline]
    pub unsafe fn __Cr_dtor_32e7a(this: *mut Self) {
        Self::reset_TqScriptOrModule_ptr(this, std::ptr::null_mut::<TqScriptOrModule>());
    }

    #[inline]
    pub unsafe fn reset_TqScriptOrModule_ptr(this: *mut Self, __p: *mut TqScriptOrModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqScriptOrModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqScriptOrModule_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSeqOneByteString {
    #[inline]
    pub unsafe fn __Cr_dtor_988b0(this: *mut Self) {
        Self::reset_TqSeqOneByteString_ptr(this, std::ptr::null_mut::<TqSeqOneByteString>());
    }

    #[inline]
    pub unsafe fn reset_TqSeqOneByteString_ptr(this: *mut Self, __p: *mut TqSeqOneByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSeqOneByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSeqOneByteString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn __Cr_dtor_7e39e(this: *mut Self) {
        Self::reset_TqSeqTwoByteString_ptr(this, std::ptr::null_mut::<TqSeqTwoByteString>());
    }

    #[inline]
    pub unsafe fn reset_TqSeqTwoByteString_ptr(this: *mut Self, __p: *mut TqSeqTwoByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSeqTwoByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSeqTwoByteString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_34621(this: *mut Self) {
        Self::reset_TqSharedFunctionInfo_ptr(this, std::ptr::null_mut::<TqSharedFunctionInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqSharedFunctionInfo_ptr(this: *mut Self, __p: *mut TqSharedFunctionInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSharedFunctionInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSharedFunctionInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_c6605(this: *mut Self) {
        Self::reset_TqSharedFunctionInfoWrapper_ptr(this, std::ptr::null_mut::<TqSharedFunctionInfoWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TqSharedFunctionInfoWrapper_ptr(this: *mut Self, __p: *mut TqSharedFunctionInfoWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSharedFunctionInfoWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSharedFunctionInfoWrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSlicedString {
    #[inline]
    pub unsafe fn __Cr_dtor_be28d(this: *mut Self) {
        Self::reset_TqSlicedString_ptr(this, std::ptr::null_mut::<TqSlicedString>());
    }

    #[inline]
    pub unsafe fn reset_TqSlicedString_ptr(this: *mut Self, __p: *mut TqSlicedString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSlicedString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSlicedString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn __Cr_dtor_8e9ed(this: *mut Self) {
        Self::reset_TqSloppyArgumentsElements_ptr(this, std::ptr::null_mut::<TqSloppyArgumentsElements>());
    }

    #[inline]
    pub unsafe fn reset_TqSloppyArgumentsElements_ptr(this: *mut Self, __p: *mut TqSloppyArgumentsElements) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSloppyArgumentsElements> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSloppyArgumentsElements_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn __Cr_dtor_ec1e0(this: *mut Self) {
        Self::reset_TqSmallOrderedHashMap_ptr(this, std::ptr::null_mut::<TqSmallOrderedHashMap>());
    }

    #[inline]
    pub unsafe fn reset_TqSmallOrderedHashMap_ptr(this: *mut Self, __p: *mut TqSmallOrderedHashMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSmallOrderedHashMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSmallOrderedHashMap_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn __Cr_dtor_29032(this: *mut Self) {
        Self::reset_TqSmallOrderedHashSet_ptr(this, std::ptr::null_mut::<TqSmallOrderedHashSet>());
    }

    #[inline]
    pub unsafe fn reset_TqSmallOrderedHashSet_ptr(this: *mut Self, __p: *mut TqSmallOrderedHashSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSmallOrderedHashSet> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSmallOrderedHashSet_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn __Cr_dtor_b544f(this: *mut Self) {
        Self::reset_TqSmallOrderedHashTable_ptr(this, std::ptr::null_mut::<TqSmallOrderedHashTable>());
    }

    #[inline]
    pub unsafe fn reset_TqSmallOrderedHashTable_ptr(this: *mut Self, __p: *mut TqSmallOrderedHashTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSmallOrderedHashTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSmallOrderedHashTable_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn __Cr_dtor_a5945(this: *mut Self) {
        Self::reset_TqSmallOrderedNameDictionary_ptr(this, std::ptr::null_mut::<TqSmallOrderedNameDictionary>());
    }

    #[inline]
    pub unsafe fn reset_TqSmallOrderedNameDictionary_ptr(this: *mut Self, __p: *mut TqSmallOrderedNameDictionary) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSmallOrderedNameDictionary> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSmallOrderedNameDictionary_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSortState {
    #[inline]
    pub unsafe fn __Cr_dtor_b796f(this: *mut Self) {
        Self::reset_TqSortState_ptr(this, std::ptr::null_mut::<TqSortState>());
    }

    #[inline]
    pub unsafe fn reset_TqSortState_ptr(this: *mut Self, __p: *mut TqSortState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSortState> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSortState_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSourceTextModule {
    #[inline]
    pub unsafe fn __Cr_dtor_40d61(this: *mut Self) {
        Self::reset_TqSourceTextModule_ptr(this, std::ptr::null_mut::<TqSourceTextModule>());
    }

    #[inline]
    pub unsafe fn reset_TqSourceTextModule_ptr(this: *mut Self, __p: *mut TqSourceTextModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSourceTextModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSourceTextModule_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_1018a(this: *mut Self) {
        Self::reset_TqSourceTextModuleInfoEntry_ptr(this, std::ptr::null_mut::<TqSourceTextModuleInfoEntry>());
    }

    #[inline]
    pub unsafe fn reset_TqSourceTextModuleInfoEntry_ptr(this: *mut Self, __p: *mut TqSourceTextModuleInfoEntry) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSourceTextModuleInfoEntry> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSourceTextModuleInfoEntry_ptr(tmp);
        }
    }
}

impl unique_ptr_TqStackFrameInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_8fc8e(this: *mut Self) {
        Self::reset_TqStackFrameInfo_ptr(this, std::ptr::null_mut::<TqStackFrameInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqStackFrameInfo_ptr(this: *mut Self, __p: *mut TqStackFrameInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqStackFrameInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqStackFrameInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqStackTraceInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_597eb(this: *mut Self) {
        Self::reset_TqStackTraceInfo_ptr(this, std::ptr::null_mut::<TqStackTraceInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqStackTraceInfo_ptr(this: *mut Self, __p: *mut TqStackTraceInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqStackTraceInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqStackTraceInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqString {
    #[inline]
    pub unsafe fn __Cr_dtor_4f6e5(this: *mut Self) { Self::reset_TqString_ptr(this, std::ptr::null_mut::<TqString>()); }

    #[inline]
    pub unsafe fn reset_TqString_ptr(this: *mut Self, __p: *mut TqString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqString> { _empty: 0, _of: std::marker::PhantomData }.call_TqString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqStruct {
    #[inline]
    pub unsafe fn __Cr_dtor_f9023(this: *mut Self) { Self::reset_TqStruct_ptr(this, std::ptr::null_mut::<TqStruct>()); }

    #[inline]
    pub unsafe fn reset_TqStruct_ptr(this: *mut Self, __p: *mut TqStruct) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqStruct> { _empty: 0, _of: std::marker::PhantomData }.call_TqStruct_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn __Cr_dtor_32146(this: *mut Self) {
        Self::reset_TqSwissNameDictionary_ptr(this, std::ptr::null_mut::<TqSwissNameDictionary>());
    }

    #[inline]
    pub unsafe fn reset_TqSwissNameDictionary_ptr(this: *mut Self, __p: *mut TqSwissNameDictionary) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSwissNameDictionary> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSwissNameDictionary_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSymbol {
    #[inline]
    pub unsafe fn __Cr_dtor_9a399(this: *mut Self) { Self::reset_TqSymbol_ptr(this, std::ptr::null_mut::<TqSymbol>()); }

    #[inline]
    pub unsafe fn reset_TqSymbol_ptr(this: *mut Self, __p: *mut TqSymbol) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSymbol> { _empty: 0, _of: std::marker::PhantomData }.call_TqSymbol_ptr(tmp);
        }
    }
}

impl unique_ptr_TqSyntheticModule {
    #[inline]
    pub unsafe fn __Cr_dtor_0e8c8(this: *mut Self) {
        Self::reset_TqSyntheticModule_ptr(this, std::ptr::null_mut::<TqSyntheticModule>());
    }

    #[inline]
    pub unsafe fn reset_TqSyntheticModule_ptr(this: *mut Self, __p: *mut TqSyntheticModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqSyntheticModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqSyntheticModule_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTemplateInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_ee1d9(this: *mut Self) {
        Self::reset_TqTemplateInfo_ptr(this, std::ptr::null_mut::<TqTemplateInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqTemplateInfo_ptr(this: *mut Self, __p: *mut TqTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTemplateInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn __Cr_dtor_ecce1(this: *mut Self) {
        Self::reset_TqTemplateInfoWithProperties_ptr(this, std::ptr::null_mut::<TqTemplateInfoWithProperties>());
    }

    #[inline]
    pub unsafe fn reset_TqTemplateInfoWithProperties_ptr(this: *mut Self, __p: *mut TqTemplateInfoWithProperties) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTemplateInfoWithProperties> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTemplateInfoWithProperties_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn __Cr_dtor_a5ab9(this: *mut Self) {
        Self::reset_TqTemplateObjectDescription_ptr(this, std::ptr::null_mut::<TqTemplateObjectDescription>());
    }

    #[inline]
    pub unsafe fn reset_TqTemplateObjectDescription_ptr(this: *mut Self, __p: *mut TqTemplateObjectDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTemplateObjectDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTemplateObjectDescription_ptr(tmp);
        }
    }
}

impl unique_ptr_TqThinString {
    #[inline]
    pub unsafe fn __Cr_dtor_7d259(this: *mut Self) {
        Self::reset_TqThinString_ptr(this, std::ptr::null_mut::<TqThinString>());
    }

    #[inline]
    pub unsafe fn reset_TqThinString_ptr(this: *mut Self, __p: *mut TqThinString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqThinString> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqThinString_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTrustedByteArray {
    #[inline]
    pub unsafe fn __Cr_dtor_d224a(this: *mut Self) {
        Self::reset_TqTrustedByteArray_ptr(this, std::ptr::null_mut::<TqTrustedByteArray>());
    }

    #[inline]
    pub unsafe fn reset_TqTrustedByteArray_ptr(this: *mut Self, __p: *mut TqTrustedByteArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTrustedByteArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTrustedByteArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_97674(this: *mut Self) {
        Self::reset_TqTrustedFixedArray_ptr(this, std::ptr::null_mut::<TqTrustedFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqTrustedFixedArray_ptr(this: *mut Self, __p: *mut TqTrustedFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTrustedFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTrustedFixedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn __Cr_dtor_16b20(this: *mut Self) {
        Self::reset_TqTrustedFixedArrayBase_ptr(this, std::ptr::null_mut::<TqTrustedFixedArrayBase>());
    }

    #[inline]
    pub unsafe fn reset_TqTrustedFixedArrayBase_ptr(this: *mut Self, __p: *mut TqTrustedFixedArrayBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTrustedFixedArrayBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTrustedFixedArrayBase_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTrustedForeign {
    #[inline]
    pub unsafe fn __Cr_dtor_9899a(this: *mut Self) {
        Self::reset_TqTrustedForeign_ptr(this, std::ptr::null_mut::<TqTrustedForeign>());
    }

    #[inline]
    pub unsafe fn reset_TqTrustedForeign_ptr(this: *mut Self, __p: *mut TqTrustedForeign) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTrustedForeign> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTrustedForeign_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTrustedObject {
    #[inline]
    pub unsafe fn __Cr_dtor_28382(this: *mut Self) {
        Self::reset_TqTrustedObject_ptr(this, std::ptr::null_mut::<TqTrustedObject>());
    }

    #[inline]
    pub unsafe fn reset_TqTrustedObject_ptr(this: *mut Self, __p: *mut TqTrustedObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTrustedObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTrustedObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_721bd(this: *mut Self) {
        Self::reset_TqTrustedWeakFixedArray_ptr(this, std::ptr::null_mut::<TqTrustedWeakFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqTrustedWeakFixedArray_ptr(this: *mut Self, __p: *mut TqTrustedWeakFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTrustedWeakFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTrustedWeakFixedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn __Cr_dtor_7baf6(this: *mut Self) {
        Self::reset_TqTurbofanBitsetType_ptr(this, std::ptr::null_mut::<TqTurbofanBitsetType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurbofanBitsetType_ptr(this: *mut Self, __p: *mut TqTurbofanBitsetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurbofanBitsetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurbofanBitsetType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn __Cr_dtor_d1a32(this: *mut Self) {
        Self::reset_TqTurbofanHeapConstantType_ptr(this, std::ptr::null_mut::<TqTurbofanHeapConstantType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurbofanHeapConstantType_ptr(this: *mut Self, __p: *mut TqTurbofanHeapConstantType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurbofanHeapConstantType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurbofanHeapConstantType_ptr(tmp);
        }
    }
}

impl unique_ptr_cfa2 {
    #[inline]
    pub unsafe fn __Cr_dtor_31b12(this: *mut Self) {
        Self::reset_TqTurbofanOtherNumberConstantType_ptr(
            this,
            std::ptr::null_mut::<TqTurbofanOtherNumberConstantType>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TqTurbofanOtherNumberConstantType_ptr(
        this: *mut Self,
        __p: *mut TqTurbofanOtherNumberConstantType,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurbofanOtherNumberConstantType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurbofanOtherNumberConstantType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn __Cr_dtor_7aad2(this: *mut Self) {
        Self::reset_TqTurbofanRangeType_ptr(this, std::ptr::null_mut::<TqTurbofanRangeType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurbofanRangeType_ptr(this: *mut Self, __p: *mut TqTurbofanRangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurbofanRangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurbofanRangeType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanType {
    #[inline]
    pub unsafe fn __Cr_dtor_b853f(this: *mut Self) {
        Self::reset_TqTurbofanType_ptr(this, std::ptr::null_mut::<TqTurbofanType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurbofanType_ptr(this: *mut Self, __p: *mut TqTurbofanType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurbofanType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurbofanType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn __Cr_dtor_802aa(this: *mut Self) {
        Self::reset_TqTurbofanUnionType_ptr(this, std::ptr::null_mut::<TqTurbofanUnionType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurbofanUnionType_ptr(this: *mut Self, __p: *mut TqTurbofanUnionType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurbofanUnionType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurbofanUnionType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn __Cr_dtor_7904b(this: *mut Self) {
        Self::reset_TqTurboshaftFloat64RangeType_ptr(this, std::ptr::null_mut::<TqTurboshaftFloat64RangeType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftFloat64RangeType_ptr(this: *mut Self, __p: *mut TqTurboshaftFloat64RangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftFloat64RangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftFloat64RangeType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn __Cr_dtor_a42db(this: *mut Self) {
        Self::reset_TqTurboshaftFloat64SetType_ptr(this, std::ptr::null_mut::<TqTurboshaftFloat64SetType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftFloat64SetType_ptr(this: *mut Self, __p: *mut TqTurboshaftFloat64SetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftFloat64SetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftFloat64SetType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn __Cr_dtor_111eb(this: *mut Self) {
        Self::reset_TqTurboshaftFloat64Type_ptr(this, std::ptr::null_mut::<TqTurboshaftFloat64Type>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftFloat64Type_ptr(this: *mut Self, __p: *mut TqTurboshaftFloat64Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftFloat64Type> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftFloat64Type_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftType {
    #[inline]
    pub unsafe fn __Cr_dtor_13847(this: *mut Self) {
        Self::reset_TqTurboshaftType_ptr(this, std::ptr::null_mut::<TqTurboshaftType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftType_ptr(this: *mut Self, __p: *mut TqTurboshaftType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn __Cr_dtor_7a58c(this: *mut Self) {
        Self::reset_TqTurboshaftWord32RangeType_ptr(this, std::ptr::null_mut::<TqTurboshaftWord32RangeType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftWord32RangeType_ptr(this: *mut Self, __p: *mut TqTurboshaftWord32RangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftWord32RangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftWord32RangeType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn __Cr_dtor_8606a(this: *mut Self) {
        Self::reset_TqTurboshaftWord32SetType_ptr(this, std::ptr::null_mut::<TqTurboshaftWord32SetType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftWord32SetType_ptr(this: *mut Self, __p: *mut TqTurboshaftWord32SetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftWord32SetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftWord32SetType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn __Cr_dtor_70cb2(this: *mut Self) {
        Self::reset_TqTurboshaftWord32Type_ptr(this, std::ptr::null_mut::<TqTurboshaftWord32Type>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftWord32Type_ptr(this: *mut Self, __p: *mut TqTurboshaftWord32Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftWord32Type> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftWord32Type_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn __Cr_dtor_75ddb(this: *mut Self) {
        Self::reset_TqTurboshaftWord64RangeType_ptr(this, std::ptr::null_mut::<TqTurboshaftWord64RangeType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftWord64RangeType_ptr(this: *mut Self, __p: *mut TqTurboshaftWord64RangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftWord64RangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftWord64RangeType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn __Cr_dtor_c1d01(this: *mut Self) {
        Self::reset_TqTurboshaftWord64SetType_ptr(this, std::ptr::null_mut::<TqTurboshaftWord64SetType>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftWord64SetType_ptr(this: *mut Self, __p: *mut TqTurboshaftWord64SetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftWord64SetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftWord64SetType_ptr(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn __Cr_dtor_a246e(this: *mut Self) {
        Self::reset_TqTurboshaftWord64Type_ptr(this, std::ptr::null_mut::<TqTurboshaftWord64Type>());
    }

    #[inline]
    pub unsafe fn reset_TqTurboshaftWord64Type_ptr(this: *mut Self, __p: *mut TqTurboshaftWord64Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqTurboshaftWord64Type> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqTurboshaftWord64Type_ptr(tmp);
        }
    }
}

impl unique_ptr_TqUncompiledData {
    #[inline]
    pub unsafe fn __Cr_dtor_18a38(this: *mut Self) {
        Self::reset_TqUncompiledData_ptr(this, std::ptr::null_mut::<TqUncompiledData>());
    }

    #[inline]
    pub unsafe fn reset_TqUncompiledData_ptr(this: *mut Self, __p: *mut TqUncompiledData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqUncompiledData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqUncompiledData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn __Cr_dtor_61fd6(this: *mut Self) {
        Self::reset_TqUncompiledDataWithPreparseData_ptr(
            this,
            std::ptr::null_mut::<TqUncompiledDataWithPreparseData>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TqUncompiledDataWithPreparseData_ptr(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithPreparseData,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqUncompiledDataWithPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqUncompiledDataWithPreparseData_ptr(tmp);
        }
    }
}

impl unique_ptr_b927 {
    #[inline]
    pub unsafe fn __Cr_dtor_84277(this: *mut Self) {
        Self::reset_TqUncompiledDataWithPreparseDataAndJob_ptr(
            this,
            std::ptr::null_mut::<TqUncompiledDataWithPreparseDataAndJob>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TqUncompiledDataWithPreparseDataAndJob_ptr(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithPreparseDataAndJob,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqUncompiledDataWithPreparseDataAndJob> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TqUncompiledDataWithPreparseDataAndJob_ptr(tmp);
        }
    }
}

impl unique_ptr_5d6f {
    #[inline]
    pub unsafe fn __Cr_dtor_190cb(this: *mut Self) {
        Self::reset_TqUncompiledDataWithoutPreparseData_ptr(
            this,
            std::ptr::null_mut::<TqUncompiledDataWithoutPreparseData>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TqUncompiledDataWithoutPreparseData_ptr(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithoutPreparseData,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqUncompiledDataWithoutPreparseData> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TqUncompiledDataWithoutPreparseData_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_0e67_a0e67 {
    #[inline]
    pub unsafe fn __Cr_dtor_810b7(this: *mut Self) {
        Self::reset_TqUncompiledDataWithoutPreparseDataWithJob_ptr(
            this,
            std::ptr::null_mut::<TqUncompiledDataWithoutPreparseDataWithJob>(),
        );
    }

    #[inline]
    pub unsafe fn reset_TqUncompiledDataWithoutPreparseDataWithJob_ptr(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithoutPreparseDataWithJob,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqUncompiledDataWithoutPreparseDataWithJob> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_TqUncompiledDataWithoutPreparseDataWithJob_ptr(tmp);
        }
    }
}

impl unique_ptr_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn __Cr_dtor_c1a21(this: *mut Self) {
        Self::reset_TqUninitializedHeapNumber_ptr(this, std::ptr::null_mut::<TqUninitializedHeapNumber>());
    }

    #[inline]
    pub unsafe fn reset_TqUninitializedHeapNumber_ptr(this: *mut Self, __p: *mut TqUninitializedHeapNumber) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqUninitializedHeapNumber> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqUninitializedHeapNumber_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmArray {
    #[inline]
    pub unsafe fn __Cr_dtor_a8c40(this: *mut Self) {
        Self::reset_TqWasmArray_ptr(this, std::ptr::null_mut::<TqWasmArray>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmArray_ptr(this: *mut Self, __p: *mut TqWasmArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn __Cr_dtor_09c66(this: *mut Self) {
        Self::reset_TqWasmCapiFunctionData_ptr(this, std::ptr::null_mut::<TqWasmCapiFunctionData>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmCapiFunctionData_ptr(this: *mut Self, __p: *mut TqWasmCapiFunctionData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmCapiFunctionData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmCapiFunctionData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn __Cr_dtor_f1be5(this: *mut Self) {
        Self::reset_TqWasmContinuationObject_ptr(this, std::ptr::null_mut::<TqWasmContinuationObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmContinuationObject_ptr(this: *mut Self, __p: *mut TqWasmContinuationObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmContinuationObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmContinuationObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmCustomMap {
    #[inline]
    pub unsafe fn __Cr_dtor_3ad6d(this: *mut Self) {
        Self::reset_TqWasmCustomMap_ptr(this, std::ptr::null_mut::<TqWasmCustomMap>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmCustomMap_ptr(this: *mut Self, __p: *mut TqWasmCustomMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmCustomMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmCustomMap_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_cba0d(this: *mut Self) {
        Self::reset_TqWasmCustomMapWrapper_ptr(this, std::ptr::null_mut::<TqWasmCustomMapWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmCustomMapWrapper_ptr(this: *mut Self, __p: *mut TqWasmCustomMapWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmCustomMapWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmCustomMapWrapper_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn __Cr_dtor_aeb7c(this: *mut Self) {
        Self::reset_TqWasmExceptionTag_ptr(this, std::ptr::null_mut::<TqWasmExceptionTag>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmExceptionTag_ptr(this: *mut Self, __p: *mut TqWasmExceptionTag) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmExceptionTag> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmExceptionTag_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn __Cr_dtor_d0c36(this: *mut Self) {
        Self::reset_TqWasmExportedFunctionData_ptr(this, std::ptr::null_mut::<TqWasmExportedFunctionData>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmExportedFunctionData_ptr(this: *mut Self, __p: *mut TqWasmExportedFunctionData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmExportedFunctionData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmExportedFunctionData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn __Cr_dtor_a8a5d(this: *mut Self) {
        Self::reset_TqWasmFastApiCallData_ptr(this, std::ptr::null_mut::<TqWasmFastApiCallData>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmFastApiCallData_ptr(this: *mut Self, __p: *mut TqWasmFastApiCallData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmFastApiCallData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmFastApiCallData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmFuncRef {
    #[inline]
    pub unsafe fn __Cr_dtor_5c927(this: *mut Self) {
        Self::reset_TqWasmFuncRef_ptr(this, std::ptr::null_mut::<TqWasmFuncRef>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmFuncRef_ptr(this: *mut Self, __p: *mut TqWasmFuncRef) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmFuncRef> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmFuncRef_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmFunctionData {
    #[inline]
    pub unsafe fn __Cr_dtor_1d5d2(this: *mut Self) {
        Self::reset_TqWasmFunctionData_ptr(this, std::ptr::null_mut::<TqWasmFunctionData>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmFunctionData_ptr(this: *mut Self, __p: *mut TqWasmFunctionData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmFunctionData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmFunctionData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn __Cr_dtor_5b6d2(this: *mut Self) {
        Self::reset_TqWasmGlobalObject_ptr(this, std::ptr::null_mut::<TqWasmGlobalObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmGlobalObject_ptr(this: *mut Self, __p: *mut TqWasmGlobalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmGlobalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmGlobalObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmImportData {
    #[inline]
    pub unsafe fn __Cr_dtor_7bde1(this: *mut Self) {
        Self::reset_TqWasmImportData_ptr(this, std::ptr::null_mut::<TqWasmImportData>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmImportData_ptr(this: *mut Self, __p: *mut TqWasmImportData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmImportData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmImportData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn __Cr_dtor_7e326(this: *mut Self) {
        Self::reset_TqWasmInstanceObject_ptr(this, std::ptr::null_mut::<TqWasmInstanceObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmInstanceObject_ptr(this: *mut Self, __p: *mut TqWasmInstanceObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmInstanceObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmInstanceObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_9ac8f(this: *mut Self) {
        Self::reset_TqWasmInternalFunction_ptr(this, std::ptr::null_mut::<TqWasmInternalFunction>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmInternalFunction_ptr(this: *mut Self, __p: *mut TqWasmInternalFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmInternalFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmInternalFunction_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn __Cr_dtor_364b5(this: *mut Self) {
        Self::reset_TqWasmMemoryObject_ptr(this, std::ptr::null_mut::<TqWasmMemoryObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmMemoryObject_ptr(this: *mut Self, __p: *mut TqWasmMemoryObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmMemoryObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmMemoryObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmModuleObject {
    #[inline]
    pub unsafe fn __Cr_dtor_c563c(this: *mut Self) {
        Self::reset_TqWasmModuleObject_ptr(this, std::ptr::null_mut::<TqWasmModuleObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmModuleObject_ptr(this: *mut Self, __p: *mut TqWasmModuleObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmModuleObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmModuleObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmObject {
    #[inline]
    pub unsafe fn __Cr_dtor_65aca(this: *mut Self) {
        Self::reset_TqWasmObject_ptr(this, std::ptr::null_mut::<TqWasmObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmObject_ptr(this: *mut Self, __p: *mut TqWasmObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmResumeData {
    #[inline]
    pub unsafe fn __Cr_dtor_35f2e(this: *mut Self) {
        Self::reset_TqWasmResumeData_ptr(this, std::ptr::null_mut::<TqWasmResumeData>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmResumeData_ptr(this: *mut Self, __p: *mut TqWasmResumeData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmResumeData> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmResumeData_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmStackObject {
    #[inline]
    pub unsafe fn __Cr_dtor_75507(this: *mut Self) {
        Self::reset_TqWasmStackObject_ptr(this, std::ptr::null_mut::<TqWasmStackObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmStackObject_ptr(this: *mut Self, __p: *mut TqWasmStackObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmStackObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmStackObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn __Cr_dtor_d7696(this: *mut Self) {
        Self::reset_TqWasmStringViewIter_ptr(this, std::ptr::null_mut::<TqWasmStringViewIter>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmStringViewIter_ptr(this: *mut Self, __p: *mut TqWasmStringViewIter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmStringViewIter> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmStringViewIter_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmStruct {
    #[inline]
    pub unsafe fn __Cr_dtor_55fdc(this: *mut Self) {
        Self::reset_TqWasmStruct_ptr(this, std::ptr::null_mut::<TqWasmStruct>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmStruct_ptr(this: *mut Self, __p: *mut TqWasmStruct) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmStruct> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmStruct_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn __Cr_dtor_a9b97(this: *mut Self) {
        Self::reset_TqWasmSuspenderObject_ptr(this, std::ptr::null_mut::<TqWasmSuspenderObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmSuspenderObject_ptr(this: *mut Self, __p: *mut TqWasmSuspenderObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmSuspenderObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmSuspenderObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn __Cr_dtor_4395c(this: *mut Self) {
        Self::reset_TqWasmSuspendingObject_ptr(this, std::ptr::null_mut::<TqWasmSuspendingObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmSuspendingObject_ptr(this: *mut Self, __p: *mut TqWasmSuspendingObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmSuspendingObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmSuspendingObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmTableObject {
    #[inline]
    pub unsafe fn __Cr_dtor_74a78(this: *mut Self) {
        Self::reset_TqWasmTableObject_ptr(this, std::ptr::null_mut::<TqWasmTableObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmTableObject_ptr(this: *mut Self, __p: *mut TqWasmTableObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmTableObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmTableObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmTagObject {
    #[inline]
    pub unsafe fn __Cr_dtor_0e7eb(this: *mut Self) {
        Self::reset_TqWasmTagObject_ptr(this, std::ptr::null_mut::<TqWasmTagObject>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmTagObject_ptr(this: *mut Self, __p: *mut TqWasmTagObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmTagObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmTagObject_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_dcae6(this: *mut Self) {
        Self::reset_TqWasmTypeInfo_ptr(this, std::ptr::null_mut::<TqWasmTypeInfo>());
    }

    #[inline]
    pub unsafe fn reset_TqWasmTypeInfo_ptr(this: *mut Self, __p: *mut TqWasmTypeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWasmTypeInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWasmTypeInfo_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWeakArrayList {
    #[inline]
    pub unsafe fn __Cr_dtor_e7543(this: *mut Self) {
        Self::reset_TqWeakArrayList_ptr(this, std::ptr::null_mut::<TqWeakArrayList>());
    }

    #[inline]
    pub unsafe fn reset_TqWeakArrayList_ptr(this: *mut Self, __p: *mut TqWeakArrayList) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWeakArrayList> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWeakArrayList_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWeakCell {
    #[inline]
    pub unsafe fn __Cr_dtor_6c588(this: *mut Self) {
        Self::reset_TqWeakCell_ptr(this, std::ptr::null_mut::<TqWeakCell>());
    }

    #[inline]
    pub unsafe fn reset_TqWeakCell_ptr(this: *mut Self, __p: *mut TqWeakCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWeakCell> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWeakCell_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWeakFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_0e23c(this: *mut Self) {
        Self::reset_TqWeakFixedArray_ptr(this, std::ptr::null_mut::<TqWeakFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqWeakFixedArray_ptr(this: *mut Self, __p: *mut TqWeakFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWeakFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWeakFixedArray_ptr(tmp);
        }
    }
}

impl unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn __Cr_dtor_fb400(this: *mut Self) {
        Self::reset_TqWeakHomomorphicFixedArray_ptr(this, std::ptr::null_mut::<TqWeakHomomorphicFixedArray>());
    }

    #[inline]
    pub unsafe fn reset_TqWeakHomomorphicFixedArray_ptr(this: *mut Self, __p: *mut TqWeakHomomorphicFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TqWeakHomomorphicFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_TqWeakHomomorphicFixedArray_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_53ed(
    __args: TypeCheckResult,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut *const i8,
    __args_4: *mut vector_unique_ptr_ObjectProperty,
    __args_5: *mut vector_string,
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_4, vector_unique_ptr_ObjectProperty);
    rt::temp!(t_5, vector_string);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor_vector_unique_ptr_ObjectProperty(
        p_1,
        __args,
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), __args_2);
            t_2.live()
        },
        {
            <basic_string<i8>>::ctor_0(t_3.p(), *__args_3, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
        {
            *t_4.p() = vector_unique_ptr_ObjectProperty::__Cr_new_T_8c437(__args_4);
            t_4.live()
        },
        {
            *t_5.p() = vector_string::__Cr_new_T_8c437(__args_5);
            t_5.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_a6cb(
    __args: TypeCheckResult,
    __args_2: *const [i8; 17],
    __args_3: *const [i8; 25],
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor(
        p_1,
        __args,
        {
            <basic_string<i8>>::ctor_0(t_2.p(), __args_2 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        {
            <basic_string<i8>>::ctor_0(t_3.p(), __args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_d8d8(
    __args: TypeCheckResult,
    __args_2: *mut basic_string<i8>,
    __args_3: *const [i8; 26],
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor(
        p_1,
        __args,
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), __args_2);
            t_2.live()
        },
        {
            <basic_string<i8>>::ctor_0(t_3.p(), __args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_7e32(
    __args: TypeCheckResult,
    __args_2: *mut basic_string<i8>,
    __args_3: *const [i8; 18],
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor(
        p_1,
        __args,
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
            t_2.live()
        },
        {
            <basic_string<i8>>::ctor_0(t_3.p(), __args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ceb9(
    __args: *const [i8; 10],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            <basic_string<i8>>::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
        *__args_3,
        *__args_4,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::__Cr_new_T_8c437(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_b0f5(
    __args: *const [i8; 20],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *const i32,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            <basic_string<i8>>::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::__Cr_new_T_8c437(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9ade(
    __args: *const [i8; 31],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut usize,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    <basic_string<i8>>::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            <basic_string<i8>>::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::__Cr_new_T_8c437(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StackFrameResult_1066(
    __args: *mut vector_unique_ptr_ObjectProperty,
) -> unique_ptr_StackFrameResult {
    rt::temp!(t_2, vector_unique_ptr_ObjectProperty);
    let p_1 = rt::operator_new(size_of::<StackFrameResult>()) as *mut StackFrameResult;
    *t_2.p() = vector_unique_ptr_ObjectProperty::__Cr_new_T_8c437(__args);
    StackFrameResult::ctor(p_1, t_2.live());
    unique_ptr_StackFrameResult::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_4d63(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *const i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    <basic_string<i8>>::ctor_0(t_2.p(), __args, rt::zeroed!(allocator<i8>));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            <basic_string<i8>>::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator<i8>));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_165(p_1)
}
