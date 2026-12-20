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
    TqAccessCheckInfo, TqAccessCheckInfoVtable, TqAccessorInfo, TqAccessorInfoVtable, TqAliasedArgumentsEntry,
    TqAliasedArgumentsEntryVtable, TqArrayBoilerplateDescription, TqArrayBoilerplateDescriptionVtable, TqArrayList,
    TqArrayListVtable, TqAsyncGeneratorRequest, TqAsyncGeneratorRequestVtable, TqAsyncResumeTask,
    TqAsyncResumeTaskVtable, TqAtomRegExpData, TqAtomRegExpDataVtable, TqBreakPoint, TqBreakPointInfo,
    TqBreakPointInfoVtable, TqBreakPointVtable, TqByteArray, TqByteArrayVtable, TqBytecodeArray, TqBytecodeArrayVtable,
    TqBytecodeWrapper, TqBytecodeWrapperVtable, TqCallSiteInfo, TqCallSiteInfoVtable, TqCallableTask,
    TqCallableTaskVtable, TqCallbackTask, TqCallbackTaskVtable, TqCell, TqCellVtable, TqClassBoilerplate,
    TqClassBoilerplateVtable, TqClosureFeedbackCellArray, TqClosureFeedbackCellArrayVtable, TqConsString,
    TqConsStringVtable, TqContext, TqContextCell, TqContextCellVtable, TqContextVtable, TqCoverageInfo,
    TqCoverageInfoVtable, TqCppGCManagedBase, TqCppGCManagedBaseVtable, TqCppHeapExternalObject,
    TqCppHeapExternalObjectVtable, TqDataHandler, TqDataHandlerVtable, TqDebugInfo, TqDebugInfoVtable,
    TqDebugScriptScopeInfo, TqDebugScriptScopeInfoVtable, TqDescriptorArray, TqDescriptorArrayVtable,
    TqDictionaryTemplateInfo, TqDictionaryTemplateInfoVtable, TqEmbedderDataArray, TqEmbedderDataArrayVtable,
    TqEnumCache, TqEnumCacheVtable, TqErrorStackData, TqErrorStackDataVtable, TqExposedTrustedObject,
    TqExposedTrustedObjectVtable, TqExternalOneByteString, TqExternalOneByteStringVtable, TqExternalTwoByteString,
    TqExternalTwoByteStringVtable, TqFeedbackCell, TqFeedbackCellVtable, TqFeedbackMetadata, TqFeedbackMetadataVtable,
    TqFeedbackVector, TqFeedbackVectorVtable, TqFixedArray, TqFixedArrayBase, TqFixedArrayBaseVtable,
    TqFixedArrayVtable, TqFixedDoubleArray, TqFixedDoubleArrayVtable, TqForInEnumeratorHolder,
    TqForInEnumeratorHolderVtable, TqForeign, TqForeignVtable, TqFunctionTemplateInfo, TqFunctionTemplateInfoVtable,
    TqFunctionTemplateRareData, TqFunctionTemplateRareDataVtable, TqHeapNumber, TqHeapNumberVtable, TqHeapObject,
    TqHeapObjectVtable, TqInterceptorInfo, TqInterceptorInfoVtable, TqInterpreterData, TqInterpreterDataVtable,
    TqIrRegExpData, TqIrRegExpDataVtable, TqJSAPIObjectWithEmbedderSlots, TqJSAPIObjectWithEmbedderSlotsVtable,
    TqJSArgumentsObject, TqJSArgumentsObjectVtable, TqJSArray, TqJSArrayBuffer, TqJSArrayBufferView,
    TqJSArrayBufferViewVtable, TqJSArrayBufferVtable, TqJSArrayIterator, TqJSArrayIteratorVtable, TqJSArrayVtable,
    TqJSAsyncDisposableStack, TqJSAsyncDisposableStackVtable, TqJSAsyncFromSyncIterator,
    TqJSAsyncFromSyncIteratorVtable, TqJSAsyncFunctionObject, TqJSAsyncFunctionObjectVtable, TqJSAsyncGeneratorObject,
    TqJSAsyncGeneratorObjectVtable, TqJSBoundFunction, TqJSBoundFunctionVtable, TqJSCollator, TqJSCollatorVtable,
    TqJSCollection, TqJSCollectionIterator, TqJSCollectionIteratorVtable, TqJSCollectionVtable,
    TqJSCustomElementsObject, TqJSCustomElementsObjectVtable, TqJSDataView, TqJSDataViewOrRabGsabDataView,
    TqJSDataViewOrRabGsabDataViewVtable, TqJSDataViewVtable, TqJSDate, TqJSDateTimeFormat, TqJSDateTimeFormatVtable,
    TqJSDateVtable, TqJSDeferredModuleNamespace, TqJSDeferredModuleNamespaceVtable, TqJSDetachedTypedArray,
    TqJSDetachedTypedArrayVtable, TqJSDisplayNames, TqJSDisplayNamesVtable, TqJSDisposableStackBase,
    TqJSDisposableStackBaseVtable, TqJSDurationFormat, TqJSDurationFormatVtable, TqJSExternalObject,
    TqJSExternalObjectVtable, TqJSFinalizationRegistry, TqJSFinalizationRegistryVtable, TqJSFunction,
    TqJSFunctionOrBoundFunctionOrWrappedFunction, TqJSFunctionOrBoundFunctionOrWrappedFunctionVtable,
    TqJSFunctionVtable, TqJSFunctionWithPrototype, TqJSFunctionWithPrototypeVtable, TqJSFunctionWithoutPrototype,
    TqJSFunctionWithoutPrototypeVtable, TqJSGeneratorObject, TqJSGeneratorObjectVtable, TqJSGlobalObject,
    TqJSGlobalObjectVtable, TqJSGlobalProxy, TqJSGlobalProxyVtable, TqJSIteratorConcatHelper,
    TqJSIteratorConcatHelperVtable, TqJSIteratorDropHelper, TqJSIteratorDropHelperVtable, TqJSIteratorFilterHelper,
    TqJSIteratorFilterHelperVtable, TqJSIteratorFlatMapHelper, TqJSIteratorFlatMapHelperVtable, TqJSIteratorHelper,
    TqJSIteratorHelperSimple, TqJSIteratorHelperSimpleVtable, TqJSIteratorHelperVtable, TqJSIteratorMapHelper,
    TqJSIteratorMapHelperVtable, TqJSIteratorTakeHelper, TqJSIteratorTakeHelperVtable, TqJSIteratorZipHelper,
    TqJSIteratorZipHelperVtable, TqJSIteratorZipKeyedHelper, TqJSIteratorZipKeyedHelperVtable, TqJSListFormat,
    TqJSListFormatVtable, TqJSLocale, TqJSLocaleVtable, TqJSMap, TqJSMapIterator, TqJSMapIteratorVtable, TqJSMapVtable,
    TqJSMessageObject, TqJSMessageObjectVtable, TqJSModuleNamespace, TqJSModuleNamespaceVtable, TqJSNumberFormat,
    TqJSNumberFormatVtable, TqJSObject, TqJSObjectVtable, TqJSObjectWithEmbedderSlots,
    TqJSObjectWithEmbedderSlotsVtable, TqJSPluralRules, TqJSPluralRulesVtable, TqJSPrimitiveWrapper,
    TqJSPrimitiveWrapperVtable, TqJSPromise, TqJSPromiseVtable, TqJSProxy, TqJSProxyVtable, TqJSRabGsabDataView,
    TqJSRabGsabDataViewVtable, TqJSRawJson, TqJSRawJsonVtable, TqJSReceiver, TqJSReceiverVtable, TqJSRegExp,
    TqJSRegExpStringIterator, TqJSRegExpStringIteratorVtable, TqJSRegExpVtable, TqJSRelativeTimeFormat,
    TqJSRelativeTimeFormatVtable, TqJSSegmentIterator, TqJSSegmentIteratorVtable, TqJSSegmenter, TqJSSegmenterVtable,
    TqJSSegments, TqJSSegmentsVtable, TqJSSet, TqJSSetIterator, TqJSSetIteratorVtable, TqJSSetVtable, TqJSShadowRealm,
    TqJSShadowRealmVtable, TqJSSpecialObject, TqJSSpecialObjectVtable, TqJSStringIterator, TqJSStringIteratorVtable,
    TqJSSyncDisposableStack, TqJSSyncDisposableStackVtable, TqJSTemporalDuration, TqJSTemporalDurationVtable,
    TqJSTemporalInstant, TqJSTemporalInstantVtable, TqJSTemporalPlainDate, TqJSTemporalPlainDateTime,
    TqJSTemporalPlainDateTimeVtable, TqJSTemporalPlainDateVtable, TqJSTemporalPlainMonthDay,
    TqJSTemporalPlainMonthDayVtable, TqJSTemporalPlainTime, TqJSTemporalPlainTimeVtable, TqJSTemporalPlainYearMonth,
    TqJSTemporalPlainYearMonthVtable, TqJSTemporalZonedDateTime, TqJSTemporalZonedDateTimeVtable, TqJSTypedArray,
    TqJSTypedArrayVtable, TqJSV8BreakIterator, TqJSV8BreakIteratorVtable, TqJSValidIteratorWrapper,
    TqJSValidIteratorWrapperVtable, TqJSWeakCollection, TqJSWeakCollectionVtable, TqJSWeakMap, TqJSWeakMapVtable,
    TqJSWeakRef, TqJSWeakRefVtable, TqJSWeakSet, TqJSWeakSetVtable, TqJSWrappedFunction, TqJSWrappedFunctionVtable,
    TqMap, TqMapVtable, TqMegaDomHandler, TqMegaDomHandlerVtable, TqMicrotask, TqMicrotaskVtable, TqModule,
    TqModuleRequest, TqModuleRequestVtable, TqModuleVtable, TqName, TqNameVtable, TqObjectBoilerplateDescription,
    TqObjectBoilerplateDescriptionVtable, TqObjectTemplateInfo, TqObjectTemplateInfoVtable, TqOddball, TqOddballVtable,
    TqOnHeapBasicBlockProfilerData, TqOnHeapBasicBlockProfilerDataVtable, TqPreparseData, TqPreparseDataVtable,
    TqPrimitiveHeapObject, TqPrimitiveHeapObjectVtable, TqPromiseCapability, TqPromiseCapabilityVtable,
    TqPromiseFulfillReactionJobTask, TqPromiseFulfillReactionJobTaskVtable, TqPromiseReaction,
    TqPromiseReactionJobTask, TqPromiseReactionJobTaskVtable, TqPromiseReactionVtable, TqPromiseRejectReactionJobTask,
    TqPromiseRejectReactionJobTaskVtable, TqPromiseResolveThenableJobTask, TqPromiseResolveThenableJobTaskVtable,
    TqPropertyArray, TqPropertyArrayVtable, TqPropertyCell, TqPropertyCellVtable, TqPropertyDescriptorObject,
    TqPropertyDescriptorObjectVtable, TqProtectedFixedArray, TqProtectedFixedArrayVtable, TqProtectedWeakFixedArray,
    TqProtectedWeakFixedArrayVtable, TqPrototypeInfo, TqPrototypeInfoVtable, TqPrototypeSharedClosureInfo,
    TqPrototypeSharedClosureInfoVtable, TqRegExpBoilerplateDescription, TqRegExpBoilerplateDescriptionVtable,
    TqRegExpData, TqRegExpDataVtable, TqRegExpDataWrapper, TqRegExpDataWrapperVtable, TqRegExpMatchInfo,
    TqRegExpMatchInfoVtable, TqScopeInfo, TqScopeInfoVtable, TqScript, TqScriptContextTable,
    TqScriptContextTableVtable, TqScriptOrModule, TqScriptOrModuleVtable, TqScriptVtable, TqSeqOneByteString,
    TqSeqOneByteStringVtable, TqSeqTwoByteString, TqSeqTwoByteStringVtable, TqSharedFunctionInfo,
    TqSharedFunctionInfoVtable, TqSharedFunctionInfoWrapper, TqSharedFunctionInfoWrapperVtable, TqSlicedString,
    TqSlicedStringVtable, TqSloppyArgumentsElements, TqSloppyArgumentsElementsVtable, TqSmallOrderedHashMap,
    TqSmallOrderedHashMapVtable, TqSmallOrderedHashSet, TqSmallOrderedHashSetVtable, TqSmallOrderedHashTable,
    TqSmallOrderedHashTableVtable, TqSmallOrderedNameDictionary, TqSmallOrderedNameDictionaryVtable, TqSortState,
    TqSortStateVtable, TqSourceTextModule, TqSourceTextModuleInfoEntry, TqSourceTextModuleInfoEntryVtable,
    TqSourceTextModuleVtable, TqStackFrameInfo, TqStackFrameInfoVtable, TqStackTraceInfo, TqStackTraceInfoVtable,
    TqString, TqStringVtable, TqStruct, TqStructVtable, TqSwissNameDictionary, TqSwissNameDictionaryVtable, TqSymbol,
    TqSymbolVtable, TqSyntheticModule, TqSyntheticModuleVtable, TqTemplateInfo, TqTemplateInfoVtable,
    TqTemplateInfoWithProperties, TqTemplateInfoWithPropertiesVtable, TqTemplateObjectDescription,
    TqTemplateObjectDescriptionVtable, TqThinString, TqThinStringVtable, TqTrustedByteArray, TqTrustedByteArrayVtable,
    TqTrustedFixedArray, TqTrustedFixedArrayBase, TqTrustedFixedArrayBaseVtable, TqTrustedFixedArrayVtable,
    TqTrustedForeign, TqTrustedForeignVtable, TqTrustedObject, TqTrustedObjectVtable, TqTrustedWeakFixedArray,
    TqTrustedWeakFixedArrayVtable, TqTurbofanBitsetType, TqTurbofanBitsetTypeVtable, TqTurbofanHeapConstantType,
    TqTurbofanHeapConstantTypeVtable, TqTurbofanOtherNumberConstantType, TqTurbofanOtherNumberConstantTypeVtable,
    TqTurbofanRangeType, TqTurbofanRangeTypeVtable, TqTurbofanType, TqTurbofanTypeVtable, TqTurbofanUnionType,
    TqTurbofanUnionTypeVtable, TqTurboshaftFloat64RangeType, TqTurboshaftFloat64RangeTypeVtable,
    TqTurboshaftFloat64SetType, TqTurboshaftFloat64SetTypeVtable, TqTurboshaftFloat64Type,
    TqTurboshaftFloat64TypeVtable, TqTurboshaftType, TqTurboshaftTypeVtable, TqTurboshaftWord32RangeType,
    TqTurboshaftWord32RangeTypeVtable, TqTurboshaftWord32SetType, TqTurboshaftWord32SetTypeVtable,
    TqTurboshaftWord32Type, TqTurboshaftWord32TypeVtable, TqTurboshaftWord64RangeType,
    TqTurboshaftWord64RangeTypeVtable, TqTurboshaftWord64SetType, TqTurboshaftWord64SetTypeVtable,
    TqTurboshaftWord64Type, TqTurboshaftWord64TypeVtable, TqUncompiledData, TqUncompiledDataVtable,
    TqUncompiledDataWithPreparseData, TqUncompiledDataWithPreparseDataAndJob,
    TqUncompiledDataWithPreparseDataAndJobVtable, TqUncompiledDataWithPreparseDataVtable,
    TqUncompiledDataWithoutPreparseData, TqUncompiledDataWithoutPreparseDataVtable,
    TqUncompiledDataWithoutPreparseDataWithJob, TqUncompiledDataWithoutPreparseDataWithJobVtable,
    TqUninitializedHeapNumber, TqUninitializedHeapNumberVtable, TqWasmArray, TqWasmArrayVtable, TqWasmCapiFunctionData,
    TqWasmCapiFunctionDataVtable, TqWasmContinuationObject, TqWasmContinuationObjectVtable, TqWasmCustomMap,
    TqWasmCustomMapVtable, TqWasmCustomMapWrapper, TqWasmCustomMapWrapperVtable, TqWasmExceptionTag,
    TqWasmExceptionTagVtable, TqWasmExportedFunctionData, TqWasmExportedFunctionDataVtable, TqWasmFastApiCallData,
    TqWasmFastApiCallDataVtable, TqWasmFuncRef, TqWasmFuncRefVtable, TqWasmFunctionData, TqWasmFunctionDataVtable,
    TqWasmGlobalObject, TqWasmGlobalObjectVtable, TqWasmImportData, TqWasmImportDataVtable, TqWasmInstanceObject,
    TqWasmInstanceObjectVtable, TqWasmInternalFunction, TqWasmInternalFunctionVtable, TqWasmMemoryObject,
    TqWasmMemoryObjectVtable, TqWasmModuleObject, TqWasmModuleObjectVtable, TqWasmObject, TqWasmObjectVtable,
    TqWasmResumeData, TqWasmResumeDataVtable, TqWasmStackObject, TqWasmStackObjectVtable, TqWasmStringViewIter,
    TqWasmStringViewIterVtable, TqWasmStruct, TqWasmStructVtable, TqWasmSuspenderObject, TqWasmSuspenderObjectVtable,
    TqWasmSuspendingObject, TqWasmSuspendingObjectVtable, TqWasmTableObject, TqWasmTableObjectVtable, TqWasmTagObject,
    TqWasmTagObjectVtable, TqWasmTypeInfo, TqWasmTypeInfoVtable, TqWeakArrayList, TqWeakArrayListVtable, TqWeakCell,
    TqWeakCellVtable, TqWeakFixedArray, TqWeakFixedArrayVtable, TqWeakHomomorphicFixedArray,
    TqWeakHomomorphicFixedArrayVtable,
};
use crate::lib::memory::{
    UniquePtrObjectPropertiesResult, UniquePtrObjectProperty, UniquePtrStackFrameResult, UniquePtrStructProperty,
    UniquePtrTqAccessCheckInfo, UniquePtrTqAccessorInfo, UniquePtrTqAliasedArgumentsEntry,
    UniquePtrTqArrayBoilerplateDescription, UniquePtrTqArrayList, UniquePtrTqAsyncGeneratorRequest,
    UniquePtrTqAsyncResumeTask, UniquePtrTqAtomRegExpData, UniquePtrTqBreakPoint, UniquePtrTqBreakPointInfo,
    UniquePtrTqByteArray, UniquePtrTqBytecodeArray, UniquePtrTqBytecodeWrapper, UniquePtrTqCallSiteInfo,
    UniquePtrTqCallableTask, UniquePtrTqCallbackTask, UniquePtrTqCell, UniquePtrTqClassBoilerplate,
    UniquePtrTqClosureFeedbackCellArray, UniquePtrTqConsString, UniquePtrTqContext, UniquePtrTqContextCell,
    UniquePtrTqCoverageInfo, UniquePtrTqCppGCManagedBase, UniquePtrTqCppHeapExternalObject, UniquePtrTqDataHandler,
    UniquePtrTqDebugInfo, UniquePtrTqDebugScriptScopeInfo, UniquePtrTqDescriptorArray,
    UniquePtrTqDictionaryTemplateInfo, UniquePtrTqEmbedderDataArray, UniquePtrTqEnumCache, UniquePtrTqErrorStackData,
    UniquePtrTqExposedTrustedObject, UniquePtrTqExternalOneByteString, UniquePtrTqExternalTwoByteString,
    UniquePtrTqFeedbackCell, UniquePtrTqFeedbackMetadata, UniquePtrTqFeedbackVector, UniquePtrTqFixedArray,
    UniquePtrTqFixedArrayBase, UniquePtrTqFixedDoubleArray, UniquePtrTqForInEnumeratorHolder, UniquePtrTqForeign,
    UniquePtrTqFunctionTemplateInfo, UniquePtrTqFunctionTemplateRareData, UniquePtrTqHeapNumber, UniquePtrTqHeapObject,
    UniquePtrTqInterceptorInfo, UniquePtrTqInterpreterData, UniquePtrTqIrRegExpData,
    UniquePtrTqJSAPIObjectWithEmbedderSlots, UniquePtrTqJSArgumentsObject, UniquePtrTqJSArray,
    UniquePtrTqJSArrayBuffer, UniquePtrTqJSArrayBufferView, UniquePtrTqJSArrayIterator,
    UniquePtrTqJSAsyncDisposableStack, UniquePtrTqJSAsyncFromSyncIterator, UniquePtrTqJSAsyncFunctionObject,
    UniquePtrTqJSAsyncGeneratorObject, UniquePtrTqJSBoundFunction, UniquePtrTqJSCollator, UniquePtrTqJSCollection,
    UniquePtrTqJSCollectionIterator, UniquePtrTqJSCustomElementsObject, UniquePtrTqJSDataView,
    UniquePtrTqJSDataViewOrRabGsabDataView, UniquePtrTqJSDate, UniquePtrTqJSDateTimeFormat,
    UniquePtrTqJSDeferredModuleNamespace, UniquePtrTqJSDetachedTypedArray, UniquePtrTqJSDisplayNames,
    UniquePtrTqJSDisposableStackBase, UniquePtrTqJSDurationFormat, UniquePtrTqJSExternalObject,
    UniquePtrTqJSFinalizationRegistry, UniquePtrTqJSFunction, UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction,
    UniquePtrTqJSFunctionWithPrototype, UniquePtrTqJSFunctionWithoutPrototype, UniquePtrTqJSGeneratorObject,
    UniquePtrTqJSGlobalObject, UniquePtrTqJSGlobalProxy, UniquePtrTqJSIteratorConcatHelper,
    UniquePtrTqJSIteratorDropHelper, UniquePtrTqJSIteratorFilterHelper, UniquePtrTqJSIteratorFlatMapHelper,
    UniquePtrTqJSIteratorHelper, UniquePtrTqJSIteratorHelperSimple, UniquePtrTqJSIteratorMapHelper,
    UniquePtrTqJSIteratorTakeHelper, UniquePtrTqJSIteratorZipHelper, UniquePtrTqJSIteratorZipKeyedHelper,
    UniquePtrTqJSListFormat, UniquePtrTqJSLocale, UniquePtrTqJSMap, UniquePtrTqJSMapIterator,
    UniquePtrTqJSMessageObject, UniquePtrTqJSModuleNamespace, UniquePtrTqJSNumberFormat, UniquePtrTqJSObject,
    UniquePtrTqJSObjectWithEmbedderSlots, UniquePtrTqJSPluralRules, UniquePtrTqJSPrimitiveWrapper,
    UniquePtrTqJSPromise, UniquePtrTqJSProxy, UniquePtrTqJSRabGsabDataView, UniquePtrTqJSRawJson,
    UniquePtrTqJSReceiver, UniquePtrTqJSRegExp, UniquePtrTqJSRegExpStringIterator, UniquePtrTqJSRelativeTimeFormat,
    UniquePtrTqJSSegmentIterator, UniquePtrTqJSSegmenter, UniquePtrTqJSSegments, UniquePtrTqJSSet,
    UniquePtrTqJSSetIterator, UniquePtrTqJSShadowRealm, UniquePtrTqJSSpecialObject, UniquePtrTqJSStringIterator,
    UniquePtrTqJSSyncDisposableStack, UniquePtrTqJSTemporalDuration, UniquePtrTqJSTemporalInstant,
    UniquePtrTqJSTemporalPlainDate, UniquePtrTqJSTemporalPlainDateTime, UniquePtrTqJSTemporalPlainMonthDay,
    UniquePtrTqJSTemporalPlainTime, UniquePtrTqJSTemporalPlainYearMonth, UniquePtrTqJSTemporalZonedDateTime,
    UniquePtrTqJSTypedArray, UniquePtrTqJSV8BreakIterator, UniquePtrTqJSValidIteratorWrapper,
    UniquePtrTqJSWeakCollection, UniquePtrTqJSWeakMap, UniquePtrTqJSWeakRef, UniquePtrTqJSWeakSet,
    UniquePtrTqJSWrappedFunction, UniquePtrTqMap, UniquePtrTqMegaDomHandler, UniquePtrTqMicrotask, UniquePtrTqModule,
    UniquePtrTqModuleRequest, UniquePtrTqName, UniquePtrTqObject, UniquePtrTqObjectBoilerplateDescription,
    UniquePtrTqObjectTemplateInfo, UniquePtrTqOddball, UniquePtrTqOnHeapBasicBlockProfilerData,
    UniquePtrTqPreparseData, UniquePtrTqPrimitiveHeapObject, UniquePtrTqPromiseCapability,
    UniquePtrTqPromiseFulfillReactionJobTask, UniquePtrTqPromiseReaction, UniquePtrTqPromiseReactionJobTask,
    UniquePtrTqPromiseRejectReactionJobTask, UniquePtrTqPromiseResolveThenableJobTask, UniquePtrTqPropertyArray,
    UniquePtrTqPropertyCell, UniquePtrTqPropertyDescriptorObject, UniquePtrTqProtectedFixedArray,
    UniquePtrTqProtectedWeakFixedArray, UniquePtrTqPrototypeInfo, UniquePtrTqPrototypeSharedClosureInfo,
    UniquePtrTqRegExpBoilerplateDescription, UniquePtrTqRegExpData, UniquePtrTqRegExpDataWrapper,
    UniquePtrTqRegExpMatchInfo, UniquePtrTqScopeInfo, UniquePtrTqScript, UniquePtrTqScriptContextTable,
    UniquePtrTqScriptOrModule, UniquePtrTqSeqOneByteString, UniquePtrTqSeqTwoByteString, UniquePtrTqSharedFunctionInfo,
    UniquePtrTqSharedFunctionInfoWrapper, UniquePtrTqSlicedString, UniquePtrTqSloppyArgumentsElements,
    UniquePtrTqSmallOrderedHashMap, UniquePtrTqSmallOrderedHashSet, UniquePtrTqSmallOrderedHashTable,
    UniquePtrTqSmallOrderedNameDictionary, UniquePtrTqSortState, UniquePtrTqSourceTextModule,
    UniquePtrTqSourceTextModuleInfoEntry, UniquePtrTqStackFrameInfo, UniquePtrTqStackTraceInfo, UniquePtrTqString,
    UniquePtrTqStruct, UniquePtrTqSwissNameDictionary, UniquePtrTqSymbol, UniquePtrTqSyntheticModule,
    UniquePtrTqTemplateInfo, UniquePtrTqTemplateInfoWithProperties, UniquePtrTqTemplateObjectDescription,
    UniquePtrTqThinString, UniquePtrTqTrustedByteArray, UniquePtrTqTrustedFixedArray, UniquePtrTqTrustedFixedArrayBase,
    UniquePtrTqTrustedForeign, UniquePtrTqTrustedObject, UniquePtrTqTrustedWeakFixedArray,
    UniquePtrTqTurbofanBitsetType, UniquePtrTqTurbofanHeapConstantType, UniquePtrTqTurbofanOtherNumberConstantType,
    UniquePtrTqTurbofanRangeType, UniquePtrTqTurbofanType, UniquePtrTqTurbofanUnionType,
    UniquePtrTqTurboshaftFloat64RangeType, UniquePtrTqTurboshaftFloat64SetType, UniquePtrTqTurboshaftFloat64Type,
    UniquePtrTqTurboshaftType, UniquePtrTqTurboshaftWord32RangeType, UniquePtrTqTurboshaftWord32SetType,
    UniquePtrTqTurboshaftWord32Type, UniquePtrTqTurboshaftWord64RangeType, UniquePtrTqTurboshaftWord64SetType,
    UniquePtrTqTurboshaftWord64Type, UniquePtrTqUncompiledData, UniquePtrTqUncompiledDataWithPreparseData,
    UniquePtrTqUncompiledDataWithPreparseDataAndJob, UniquePtrTqUncompiledDataWithoutPreparseData,
    UniquePtrTqUncompiledDataWithoutPreparseDataWithJob, UniquePtrTqUninitializedHeapNumber, UniquePtrTqWasmArray,
    UniquePtrTqWasmCapiFunctionData, UniquePtrTqWasmContinuationObject, UniquePtrTqWasmCustomMap,
    UniquePtrTqWasmCustomMapWrapper, UniquePtrTqWasmExceptionTag, UniquePtrTqWasmExportedFunctionData,
    UniquePtrTqWasmFastApiCallData, UniquePtrTqWasmFuncRef, UniquePtrTqWasmFunctionData, UniquePtrTqWasmGlobalObject,
    UniquePtrTqWasmImportData, UniquePtrTqWasmInstanceObject, UniquePtrTqWasmInternalFunction,
    UniquePtrTqWasmMemoryObject, UniquePtrTqWasmModuleObject, UniquePtrTqWasmObject, UniquePtrTqWasmResumeData,
    UniquePtrTqWasmStackObject, UniquePtrTqWasmStringViewIter, UniquePtrTqWasmStruct, UniquePtrTqWasmSuspenderObject,
    UniquePtrTqWasmSuspendingObject, UniquePtrTqWasmTableObject, UniquePtrTqWasmTagObject, UniquePtrTqWasmTypeInfo,
    UniquePtrTqWeakArrayList, UniquePtrTqWeakCell, UniquePtrTqWeakFixedArray, UniquePtrTqWeakHomomorphicFixedArray,
    allocator, default_delete,
};
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorObjectPropertyUniquePtrAllocator, VectorStringAllocator, VectorStructPropertyUniquePtrAllocator,
};
use crate::tools::debug_helper::debug_helper::{PropertyKind, TypeCheckResult};
use crate::tools::debug_helper::debug_helper_internal::{
    ObjectPropertiesResult, ObjectProperty, StackFrameResult, StructProperty, TqObject, TqObjectVtable,
};

impl default_delete<TqAccessCheckInfo> {
    #[inline]
    pub unsafe fn call_tq_access_check_info(self, __ptr: *mut TqAccessCheckInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAccessCheckInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqAccessorInfo> {
    #[inline]
    pub unsafe fn call_tq_accessor_info(self, __ptr: *mut TqAccessorInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAccessorInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqAliasedArgumentsEntry> {
    #[inline]
    pub unsafe fn call_tq_aliased_arguments_entry(self, __ptr: *mut TqAliasedArgumentsEntry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAliasedArgumentsEntryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqArrayBoilerplateDescription> {
    #[inline]
    pub unsafe fn call_tq_array_boilerplate_description(self, __ptr: *mut TqArrayBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqArrayBoilerplateDescriptionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqArrayList> {
    #[inline]
    pub unsafe fn call_tq_array_list(self, __ptr: *mut TqArrayList) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqArrayListVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqAsyncGeneratorRequest> {
    #[inline]
    pub unsafe fn call_tq_async_generator_request(self, __ptr: *mut TqAsyncGeneratorRequest) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAsyncGeneratorRequestVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqAsyncResumeTask> {
    #[inline]
    pub unsafe fn call_tq_async_resume_task(self, __ptr: *mut TqAsyncResumeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAsyncResumeTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqAtomRegExpData> {
    #[inline]
    pub unsafe fn call_tq_atom_regexp_data(self, __ptr: *mut TqAtomRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAtomRegExpDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqBreakPoint> {
    #[inline]
    pub unsafe fn call_tq_break_point(self, __ptr: *mut TqBreakPoint) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBreakPointVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqBreakPointInfo> {
    #[inline]
    pub unsafe fn call_tq_break_point_info(self, __ptr: *mut TqBreakPointInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBreakPointInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqByteArray> {
    #[inline]
    pub unsafe fn call_tq_byte_array(self, __ptr: *mut TqByteArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqByteArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqBytecodeArray> {
    #[inline]
    pub unsafe fn call_tq_bytecode_array(self, __ptr: *mut TqBytecodeArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBytecodeArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqBytecodeWrapper> {
    #[inline]
    pub unsafe fn call_tq_bytecode_wrapper(self, __ptr: *mut TqBytecodeWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBytecodeWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCallSiteInfo> {
    #[inline]
    pub unsafe fn call_tq_call_site_info(self, __ptr: *mut TqCallSiteInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallSiteInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCallableTask> {
    #[inline]
    pub unsafe fn call_tq_callable_task(self, __ptr: *mut TqCallableTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallableTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCallbackTask> {
    #[inline]
    pub unsafe fn call_tq_callback_task(self, __ptr: *mut TqCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallbackTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCell> {
    #[inline]
    pub unsafe fn call_tq_cell(self, __ptr: *mut TqCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCellVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqClassBoilerplate> {
    #[inline]
    pub unsafe fn call_tq_class_boilerplate(self, __ptr: *mut TqClassBoilerplate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqClassBoilerplateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqClosureFeedbackCellArray> {
    #[inline]
    pub unsafe fn call_tq_closure_feedback_cell_array(self, __ptr: *mut TqClosureFeedbackCellArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqClosureFeedbackCellArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqConsString> {
    #[inline]
    pub unsafe fn call_tq_cons_string(self, __ptr: *mut TqConsString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqConsStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqContext> {
    #[inline]
    pub unsafe fn call_tq_context(self, __ptr: *mut TqContext) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqContextVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqContextCell> {
    #[inline]
    pub unsafe fn call_tq_context_cell(self, __ptr: *mut TqContextCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqContextCellVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCoverageInfo> {
    #[inline]
    pub unsafe fn call_tq_coverage_info(self, __ptr: *mut TqCoverageInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCoverageInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCppGCManagedBase> {
    #[inline]
    pub unsafe fn call_tq_cpp_gc_managed_base(self, __ptr: *mut TqCppGCManagedBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCppGCManagedBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqCppHeapExternalObject> {
    #[inline]
    pub unsafe fn call_tq_cpp_heap_external_object(self, __ptr: *mut TqCppHeapExternalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCppHeapExternalObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqDataHandler> {
    #[inline]
    pub unsafe fn call_tq_data_handler(self, __ptr: *mut TqDataHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDataHandlerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqDebugInfo> {
    #[inline]
    pub unsafe fn call_tq_debug_info(self, __ptr: *mut TqDebugInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDebugInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqDebugScriptScopeInfo> {
    #[inline]
    pub unsafe fn call_tq_debug_script_scope_info(self, __ptr: *mut TqDebugScriptScopeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDebugScriptScopeInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqDescriptorArray> {
    #[inline]
    pub unsafe fn call_tq_descriptor_array(self, __ptr: *mut TqDescriptorArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDescriptorArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqDictionaryTemplateInfo> {
    #[inline]
    pub unsafe fn call_tq_dictionary_template_info(self, __ptr: *mut TqDictionaryTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDictionaryTemplateInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqEmbedderDataArray> {
    #[inline]
    pub unsafe fn call_tq_embedder_data_array(self, __ptr: *mut TqEmbedderDataArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqEmbedderDataArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqEnumCache> {
    #[inline]
    pub unsafe fn call_tq_enum_cache(self, __ptr: *mut TqEnumCache) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqEnumCacheVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqErrorStackData> {
    #[inline]
    pub unsafe fn call_tq_error_stack_data(self, __ptr: *mut TqErrorStackData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqErrorStackDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqExposedTrustedObject> {
    #[inline]
    pub unsafe fn call_tq_exposed_trusted_object(self, __ptr: *mut TqExposedTrustedObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExposedTrustedObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqExternalOneByteString> {
    #[inline]
    pub unsafe fn call_tq_external_one_byte_string(self, __ptr: *mut TqExternalOneByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExternalOneByteStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqExternalTwoByteString> {
    #[inline]
    pub unsafe fn call_tq_external_two_byte_string(self, __ptr: *mut TqExternalTwoByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExternalTwoByteStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFeedbackCell> {
    #[inline]
    pub unsafe fn call_tq_feedback_cell(self, __ptr: *mut TqFeedbackCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackCellVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFeedbackMetadata> {
    #[inline]
    pub unsafe fn call_tq_feedback_metadata(self, __ptr: *mut TqFeedbackMetadata) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackMetadataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFeedbackVector> {
    #[inline]
    pub unsafe fn call_tq_feedback_vector(self, __ptr: *mut TqFeedbackVector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackVectorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFixedArray> {
    #[inline]
    pub unsafe fn call_tq_fixed_array(self, __ptr: *mut TqFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFixedArrayBase> {
    #[inline]
    pub unsafe fn call_tq_fixed_array_base(self, __ptr: *mut TqFixedArrayBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedArrayBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFixedDoubleArray> {
    #[inline]
    pub unsafe fn call_tq_fixed_double_array(self, __ptr: *mut TqFixedDoubleArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedDoubleArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqForInEnumeratorHolder> {
    #[inline]
    pub unsafe fn call_tq_for_in_enumerator_holder(self, __ptr: *mut TqForInEnumeratorHolder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqForInEnumeratorHolderVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqForeign> {
    #[inline]
    pub unsafe fn call_tq_foreign(self, __ptr: *mut TqForeign) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqForeignVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFunctionTemplateInfo> {
    #[inline]
    pub unsafe fn call_tq_function_template_info(self, __ptr: *mut TqFunctionTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFunctionTemplateInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqFunctionTemplateRareData> {
    #[inline]
    pub unsafe fn call_tq_function_template_rare_data(self, __ptr: *mut TqFunctionTemplateRareData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFunctionTemplateRareDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqHeapNumber> {
    #[inline]
    pub unsafe fn call_tq_heap_number(self, __ptr: *mut TqHeapNumber) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqHeapNumberVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqHeapObject> {
    #[inline]
    pub unsafe fn call_tq_heap_object(self, __ptr: *mut TqHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqHeapObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqInterceptorInfo> {
    #[inline]
    pub unsafe fn call_tq_interceptor_info(self, __ptr: *mut TqInterceptorInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqInterceptorInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqInterpreterData> {
    #[inline]
    pub unsafe fn call_tq_interpreter_data(self, __ptr: *mut TqInterpreterData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqInterpreterDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqIrRegExpData> {
    #[inline]
    pub unsafe fn call_tq_ir_regexp_data(self, __ptr: *mut TqIrRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqIrRegExpDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSAPIObjectWithEmbedderSlots> {
    #[inline]
    pub unsafe fn call_tq_jsapi_object_with_embedder_slots(self, __ptr: *mut TqJSAPIObjectWithEmbedderSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAPIObjectWithEmbedderSlotsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSArgumentsObject> {
    #[inline]
    pub unsafe fn call_tq_js_arguments_object(self, __ptr: *mut TqJSArgumentsObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArgumentsObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSArray> {
    #[inline]
    pub unsafe fn call_tq_js_array(self, __ptr: *mut TqJSArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSArrayBuffer> {
    #[inline]
    pub unsafe fn call_tq_js_array_buffer(self, __ptr: *mut TqJSArrayBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSArrayBufferView> {
    #[inline]
    pub unsafe fn call_tq_js_array_buffer_view(self, __ptr: *mut TqJSArrayBufferView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayBufferViewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSArrayIterator> {
    #[inline]
    pub unsafe fn call_tq_js_array_iterator(self, __ptr: *mut TqJSArrayIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSAsyncDisposableStack> {
    #[inline]
    pub unsafe fn call_tq_js_async_disposable_stack(self, __ptr: *mut TqJSAsyncDisposableStack) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncDisposableStackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSAsyncFromSyncIterator> {
    #[inline]
    pub unsafe fn call_tq_js_async_from_sync_iterator(self, __ptr: *mut TqJSAsyncFromSyncIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncFromSyncIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSAsyncFunctionObject> {
    #[inline]
    pub unsafe fn call_tq_js_async_function_object(self, __ptr: *mut TqJSAsyncFunctionObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncFunctionObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSAsyncGeneratorObject> {
    #[inline]
    pub unsafe fn call_tq_js_async_generator_object(self, __ptr: *mut TqJSAsyncGeneratorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncGeneratorObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSBoundFunction> {
    #[inline]
    pub unsafe fn call_tq_js_bound_function(self, __ptr: *mut TqJSBoundFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSBoundFunctionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSCollator> {
    #[inline]
    pub unsafe fn call_tq_js_collator(self, __ptr: *mut TqJSCollator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSCollection> {
    #[inline]
    pub unsafe fn call_tq_js_collection(self, __ptr: *mut TqJSCollection) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollectionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSCollectionIterator> {
    #[inline]
    pub unsafe fn call_tq_js_collection_iterator(self, __ptr: *mut TqJSCollectionIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollectionIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSCustomElementsObject> {
    #[inline]
    pub unsafe fn call_tq_js_custom_elements_object(self, __ptr: *mut TqJSCustomElementsObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCustomElementsObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDataView> {
    #[inline]
    pub unsafe fn call_tq_js_data_view(self, __ptr: *mut TqJSDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDataViewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDataViewOrRabGsabDataView> {
    #[inline]
    pub unsafe fn call_tq_js_data_view_or_rab_gsab_data_view(self, __ptr: *mut TqJSDataViewOrRabGsabDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDataViewOrRabGsabDataViewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDate> {
    #[inline]
    pub unsafe fn call_tq_js_date(self, __ptr: *mut TqJSDate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDateTimeFormat> {
    #[inline]
    pub unsafe fn call_tq_js_date_time_format(self, __ptr: *mut TqJSDateTimeFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDateTimeFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDeferredModuleNamespace> {
    #[inline]
    pub unsafe fn call_tq_js_deferred_module_namespace(self, __ptr: *mut TqJSDeferredModuleNamespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDeferredModuleNamespaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDetachedTypedArray> {
    #[inline]
    pub unsafe fn call_tq_js_detached_typed_array(self, __ptr: *mut TqJSDetachedTypedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDetachedTypedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDisplayNames> {
    #[inline]
    pub unsafe fn call_tq_js_display_names(self, __ptr: *mut TqJSDisplayNames) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDisplayNamesVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDisposableStackBase> {
    #[inline]
    pub unsafe fn call_tq_js_disposable_stack_base(self, __ptr: *mut TqJSDisposableStackBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDisposableStackBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSDurationFormat> {
    #[inline]
    pub unsafe fn call_tq_js_duration_format(self, __ptr: *mut TqJSDurationFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDurationFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSExternalObject> {
    #[inline]
    pub unsafe fn call_tq_js_external_object(self, __ptr: *mut TqJSExternalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSExternalObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSFinalizationRegistry> {
    #[inline]
    pub unsafe fn call_tq_js_finalization_registry(self, __ptr: *mut TqJSFinalizationRegistry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFinalizationRegistryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSFunction> {
    #[inline]
    pub unsafe fn call_tq_js_function(self, __ptr: *mut TqJSFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline]
    pub unsafe fn call_tq_js_function_or_bound_function_or_wrapped_function(
        self,
        __ptr: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionOrBoundFunctionOrWrappedFunctionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSFunctionWithPrototype> {
    #[inline]
    pub unsafe fn call_tq_js_function_with_prototype(self, __ptr: *mut TqJSFunctionWithPrototype) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionWithPrototypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSFunctionWithoutPrototype> {
    #[inline]
    pub unsafe fn call_tq_js_function_without_prototype(self, __ptr: *mut TqJSFunctionWithoutPrototype) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionWithoutPrototypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSGeneratorObject> {
    #[inline]
    pub unsafe fn call_tq_js_generator_object(self, __ptr: *mut TqJSGeneratorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGeneratorObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSGlobalObject> {
    #[inline]
    pub unsafe fn call_tq_js_global_object(self, __ptr: *mut TqJSGlobalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGlobalObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSGlobalProxy> {
    #[inline]
    pub unsafe fn call_tq_js_global_proxy(self, __ptr: *mut TqJSGlobalProxy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGlobalProxyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorConcatHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_concat_helper(self, __ptr: *mut TqJSIteratorConcatHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorConcatHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorDropHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_drop_helper(self, __ptr: *mut TqJSIteratorDropHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorDropHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorFilterHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_filter_helper(self, __ptr: *mut TqJSIteratorFilterHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorFilterHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorFlatMapHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_flat_map_helper(self, __ptr: *mut TqJSIteratorFlatMapHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorFlatMapHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_helper(self, __ptr: *mut TqJSIteratorHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorHelperSimple> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_helper_simple(self, __ptr: *mut TqJSIteratorHelperSimple) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorHelperSimpleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorMapHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_map_helper(self, __ptr: *mut TqJSIteratorMapHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorMapHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorTakeHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_take_helper(self, __ptr: *mut TqJSIteratorTakeHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorTakeHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorZipHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_zip_helper(self, __ptr: *mut TqJSIteratorZipHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorZipHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSIteratorZipKeyedHelper> {
    #[inline]
    pub unsafe fn call_tq_js_iterator_zip_keyed_helper(self, __ptr: *mut TqJSIteratorZipKeyedHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorZipKeyedHelperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSListFormat> {
    #[inline]
    pub unsafe fn call_tq_js_list_format(self, __ptr: *mut TqJSListFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSListFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSLocale> {
    #[inline]
    pub unsafe fn call_tq_js_locale(self, __ptr: *mut TqJSLocale) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSLocaleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSMap> {
    #[inline]
    pub unsafe fn call_tq_js_map(self, __ptr: *mut TqJSMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSMapIterator> {
    #[inline]
    pub unsafe fn call_tq_js_map_iterator(self, __ptr: *mut TqJSMapIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMapIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSMessageObject> {
    #[inline]
    pub unsafe fn call_tq_js_message_object(self, __ptr: *mut TqJSMessageObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMessageObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSModuleNamespace> {
    #[inline]
    pub unsafe fn call_tq_js_module_namespace(self, __ptr: *mut TqJSModuleNamespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSModuleNamespaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSNumberFormat> {
    #[inline]
    pub unsafe fn call_tq_js_number_format(self, __ptr: *mut TqJSNumberFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSNumberFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSObject> {
    #[inline]
    pub unsafe fn call_tq_js_object(self, __ptr: *mut TqJSObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSObjectWithEmbedderSlots> {
    #[inline]
    pub unsafe fn call_tq_js_object_with_embedder_slots(self, __ptr: *mut TqJSObjectWithEmbedderSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSObjectWithEmbedderSlotsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSPluralRules> {
    #[inline]
    pub unsafe fn call_tq_js_plural_rules(self, __ptr: *mut TqJSPluralRules) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPluralRulesVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSPrimitiveWrapper> {
    #[inline]
    pub unsafe fn call_tq_js_primitive_wrapper(self, __ptr: *mut TqJSPrimitiveWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPrimitiveWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSPromise> {
    #[inline]
    pub unsafe fn call_tq_js_promise(self, __ptr: *mut TqJSPromise) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPromiseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSProxy> {
    #[inline]
    pub unsafe fn call_tq_js_proxy(self, __ptr: *mut TqJSProxy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSProxyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSRabGsabDataView> {
    #[inline]
    pub unsafe fn call_tq_js_rab_gsab_data_view(self, __ptr: *mut TqJSRabGsabDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRabGsabDataViewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSRawJson> {
    #[inline]
    pub unsafe fn call_tq_js_raw_json(self, __ptr: *mut TqJSRawJson) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRawJsonVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSReceiver> {
    #[inline]
    pub unsafe fn call_tq_js_receiver(self, __ptr: *mut TqJSReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSReceiverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSRegExp> {
    #[inline]
    pub unsafe fn call_tq_js_regexp(self, __ptr: *mut TqJSRegExp) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRegExpVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSRegExpStringIterator> {
    #[inline]
    pub unsafe fn call_tq_js_regexp_string_iterator(self, __ptr: *mut TqJSRegExpStringIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRegExpStringIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSRelativeTimeFormat> {
    #[inline]
    pub unsafe fn call_tq_js_relative_time_format(self, __ptr: *mut TqJSRelativeTimeFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRelativeTimeFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSegmentIterator> {
    #[inline]
    pub unsafe fn call_tq_js_segment_iterator(self, __ptr: *mut TqJSSegmentIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmentIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSegmenter> {
    #[inline]
    pub unsafe fn call_tq_js_segmenter(self, __ptr: *mut TqJSSegmenter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmenterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSegments> {
    #[inline]
    pub unsafe fn call_tq_js_segments(self, __ptr: *mut TqJSSegments) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmentsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSet> {
    #[inline]
    pub unsafe fn call_tq_js_set(self, __ptr: *mut TqJSSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSetVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSetIterator> {
    #[inline]
    pub unsafe fn call_tq_js_set_iterator(self, __ptr: *mut TqJSSetIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSetIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSShadowRealm> {
    #[inline]
    pub unsafe fn call_tq_js_shadow_realm(self, __ptr: *mut TqJSShadowRealm) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSShadowRealmVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSpecialObject> {
    #[inline]
    pub unsafe fn call_tq_js_special_object(self, __ptr: *mut TqJSSpecialObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSpecialObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSStringIterator> {
    #[inline]
    pub unsafe fn call_tq_js_string_iterator(self, __ptr: *mut TqJSStringIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSStringIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSSyncDisposableStack> {
    #[inline]
    pub unsafe fn call_tq_js_sync_disposable_stack(self, __ptr: *mut TqJSSyncDisposableStack) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSyncDisposableStackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalDuration> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_duration(self, __ptr: *mut TqJSTemporalDuration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalDurationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalInstant> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_instant(self, __ptr: *mut TqJSTemporalInstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalInstantVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalPlainDate> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_plain_date(self, __ptr: *mut TqJSTemporalPlainDate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainDateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalPlainDateTime> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_plain_date_time(self, __ptr: *mut TqJSTemporalPlainDateTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainDateTimeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalPlainMonthDay> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_plain_month_day(self, __ptr: *mut TqJSTemporalPlainMonthDay) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainMonthDayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalPlainTime> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_plain_time(self, __ptr: *mut TqJSTemporalPlainTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainTimeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalPlainYearMonth> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_plain_year_month(self, __ptr: *mut TqJSTemporalPlainYearMonth) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainYearMonthVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTemporalZonedDateTime> {
    #[inline]
    pub unsafe fn call_tq_js_temporal_zoned_date_time(self, __ptr: *mut TqJSTemporalZonedDateTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalZonedDateTimeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSTypedArray> {
    #[inline]
    pub unsafe fn call_tq_js_typed_array(self, __ptr: *mut TqJSTypedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTypedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSV8BreakIterator> {
    #[inline]
    pub unsafe fn call_tq_jsv8_break_iterator(self, __ptr: *mut TqJSV8BreakIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSV8BreakIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSValidIteratorWrapper> {
    #[inline]
    pub unsafe fn call_tq_js_valid_iterator_wrapper(self, __ptr: *mut TqJSValidIteratorWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSValidIteratorWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSWeakCollection> {
    #[inline]
    pub unsafe fn call_tq_js_weak_collection(self, __ptr: *mut TqJSWeakCollection) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakCollectionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSWeakMap> {
    #[inline]
    pub unsafe fn call_tq_js_weak_map(self, __ptr: *mut TqJSWeakMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakMapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSWeakRef> {
    #[inline]
    pub unsafe fn call_tq_js_weak_ref(self, __ptr: *mut TqJSWeakRef) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakRefVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSWeakSet> {
    #[inline]
    pub unsafe fn call_tq_js_weak_set(self, __ptr: *mut TqJSWeakSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakSetVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqJSWrappedFunction> {
    #[inline]
    pub unsafe fn call_tq_js_wrapped_function(self, __ptr: *mut TqJSWrappedFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWrappedFunctionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqMap> {
    #[inline]
    pub unsafe fn call_tq_map(self, __ptr: *mut TqMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqMegaDomHandler> {
    #[inline]
    pub unsafe fn call_tq_mega_dom_handler(self, __ptr: *mut TqMegaDomHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMegaDomHandlerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqMicrotask> {
    #[inline]
    pub unsafe fn call_tq_microtask(self, __ptr: *mut TqMicrotask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMicrotaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqModule> {
    #[inline]
    pub unsafe fn call_tq_module(self, __ptr: *mut TqModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqModuleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqModuleRequest> {
    #[inline]
    pub unsafe fn call_tq_module_request(self, __ptr: *mut TqModuleRequest) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqModuleRequestVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqName> {
    #[inline]
    pub unsafe fn call_tq_name(self, __ptr: *mut TqName) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqNameVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqObject> {
    #[inline]
    pub unsafe fn call_tq_object(self, __ptr: *mut TqObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqObjectBoilerplateDescription> {
    #[inline]
    pub unsafe fn call_tq_object_boilerplate_description(self, __ptr: *mut TqObjectBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectBoilerplateDescriptionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqObjectTemplateInfo> {
    #[inline]
    pub unsafe fn call_tq_object_template_info(self, __ptr: *mut TqObjectTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectTemplateInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqOddball> {
    #[inline]
    pub unsafe fn call_tq_oddball(self, __ptr: *mut TqOddball) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqOddballVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqOnHeapBasicBlockProfilerData> {
    #[inline]
    pub unsafe fn call_tq_on_heap_basic_block_profiler_data(self, __ptr: *mut TqOnHeapBasicBlockProfilerData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqOnHeapBasicBlockProfilerDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPreparseData> {
    #[inline]
    pub unsafe fn call_tq_preparse_data(self, __ptr: *mut TqPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPreparseDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPrimitiveHeapObject> {
    #[inline]
    pub unsafe fn call_tq_primitive_heap_object(self, __ptr: *mut TqPrimitiveHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrimitiveHeapObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPromiseCapability> {
    #[inline]
    pub unsafe fn call_tq_promise_capability(self, __ptr: *mut TqPromiseCapability) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseCapabilityVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPromiseFulfillReactionJobTask> {
    #[inline]
    pub unsafe fn call_tq_promise_fulfill_reaction_job_task(self, __ptr: *mut TqPromiseFulfillReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseFulfillReactionJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPromiseReaction> {
    #[inline]
    pub unsafe fn call_tq_promise_reaction(self, __ptr: *mut TqPromiseReaction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseReactionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPromiseReactionJobTask> {
    #[inline]
    pub unsafe fn call_tq_promise_reaction_job_task(self, __ptr: *mut TqPromiseReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseReactionJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPromiseRejectReactionJobTask> {
    #[inline]
    pub unsafe fn call_tq_promise_reject_reaction_job_task(self, __ptr: *mut TqPromiseRejectReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseRejectReactionJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPromiseResolveThenableJobTask> {
    #[inline]
    pub unsafe fn call_tq_promise_resolve_thenable_job_task(self, __ptr: *mut TqPromiseResolveThenableJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseResolveThenableJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPropertyArray> {
    #[inline]
    pub unsafe fn call_tq_property_array(self, __ptr: *mut TqPropertyArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPropertyCell> {
    #[inline]
    pub unsafe fn call_tq_property_cell(self, __ptr: *mut TqPropertyCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyCellVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPropertyDescriptorObject> {
    #[inline]
    pub unsafe fn call_tq_property_descriptor_object(self, __ptr: *mut TqPropertyDescriptorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyDescriptorObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqProtectedFixedArray> {
    #[inline]
    pub unsafe fn call_tq_protected_fixed_array(self, __ptr: *mut TqProtectedFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqProtectedFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqProtectedWeakFixedArray> {
    #[inline]
    pub unsafe fn call_tq_protected_weak_fixed_array(self, __ptr: *mut TqProtectedWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqProtectedWeakFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPrototypeInfo> {
    #[inline]
    pub unsafe fn call_tq_prototype_info(self, __ptr: *mut TqPrototypeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrototypeInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqPrototypeSharedClosureInfo> {
    #[inline]
    pub unsafe fn call_tq_prototype_shared_closure_info(self, __ptr: *mut TqPrototypeSharedClosureInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrototypeSharedClosureInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqRegExpBoilerplateDescription> {
    #[inline]
    pub unsafe fn call_tq_regexp_boilerplate_description(self, __ptr: *mut TqRegExpBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpBoilerplateDescriptionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqRegExpData> {
    #[inline]
    pub unsafe fn call_tq_regexp_data(self, __ptr: *mut TqRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqRegExpDataWrapper> {
    #[inline]
    pub unsafe fn call_tq_regexp_data_wrapper(self, __ptr: *mut TqRegExpDataWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpDataWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqRegExpMatchInfo> {
    #[inline]
    pub unsafe fn call_tq_regexp_match_info(self, __ptr: *mut TqRegExpMatchInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpMatchInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqScopeInfo> {
    #[inline]
    pub unsafe fn call_tq_scope_info(self, __ptr: *mut TqScopeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScopeInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqScript> {
    #[inline]
    pub unsafe fn call_tq_script(self, __ptr: *mut TqScript) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqScriptContextTable> {
    #[inline]
    pub unsafe fn call_tq_script_context_table(self, __ptr: *mut TqScriptContextTable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptContextTableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqScriptOrModule> {
    #[inline]
    pub unsafe fn call_tq_script_or_module(self, __ptr: *mut TqScriptOrModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptOrModuleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSeqOneByteString> {
    #[inline]
    pub unsafe fn call_tq_seq_one_byte_string(self, __ptr: *mut TqSeqOneByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSeqOneByteStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSeqTwoByteString> {
    #[inline]
    pub unsafe fn call_tq_seq_two_byte_string(self, __ptr: *mut TqSeqTwoByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSeqTwoByteStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSharedFunctionInfo> {
    #[inline]
    pub unsafe fn call_tq_shared_function_info(self, __ptr: *mut TqSharedFunctionInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSharedFunctionInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSharedFunctionInfoWrapper> {
    #[inline]
    pub unsafe fn call_tq_shared_function_info_wrapper(self, __ptr: *mut TqSharedFunctionInfoWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSharedFunctionInfoWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSlicedString> {
    #[inline]
    pub unsafe fn call_tq_sliced_string(self, __ptr: *mut TqSlicedString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSlicedStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSloppyArgumentsElements> {
    #[inline]
    pub unsafe fn call_tq_sloppy_arguments_elements(self, __ptr: *mut TqSloppyArgumentsElements) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSloppyArgumentsElementsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSmallOrderedHashMap> {
    #[inline]
    pub unsafe fn call_tq_small_ordered_hash_map(self, __ptr: *mut TqSmallOrderedHashMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashMapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSmallOrderedHashSet> {
    #[inline]
    pub unsafe fn call_tq_small_ordered_hash_set(self, __ptr: *mut TqSmallOrderedHashSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashSetVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSmallOrderedHashTable> {
    #[inline]
    pub unsafe fn call_tq_small_ordered_hash_table(self, __ptr: *mut TqSmallOrderedHashTable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashTableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSmallOrderedNameDictionary> {
    #[inline]
    pub unsafe fn call_tq_small_ordered_name_dictionary(self, __ptr: *mut TqSmallOrderedNameDictionary) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedNameDictionaryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSortState> {
    #[inline]
    pub unsafe fn call_tq_sort_state(self, __ptr: *mut TqSortState) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSortStateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSourceTextModule> {
    #[inline]
    pub unsafe fn call_tq_source_text_module(self, __ptr: *mut TqSourceTextModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSourceTextModuleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSourceTextModuleInfoEntry> {
    #[inline]
    pub unsafe fn call_tq_source_text_module_info_entry(self, __ptr: *mut TqSourceTextModuleInfoEntry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSourceTextModuleInfoEntryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqStackFrameInfo> {
    #[inline]
    pub unsafe fn call_tq_stack_frame_info(self, __ptr: *mut TqStackFrameInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStackFrameInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqStackTraceInfo> {
    #[inline]
    pub unsafe fn call_tq_stack_trace_info(self, __ptr: *mut TqStackTraceInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStackTraceInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqString> {
    #[inline]
    pub unsafe fn call_tq_string(self, __ptr: *mut TqString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqStruct> {
    #[inline]
    pub unsafe fn call_tq_struct(self, __ptr: *mut TqStruct) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStructVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSwissNameDictionary> {
    #[inline]
    pub unsafe fn call_tq_swiss_name_dictionary(self, __ptr: *mut TqSwissNameDictionary) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSwissNameDictionaryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSymbol> {
    #[inline]
    pub unsafe fn call_tq_symbol(self, __ptr: *mut TqSymbol) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSymbolVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqSyntheticModule> {
    #[inline]
    pub unsafe fn call_tq_synthetic_module(self, __ptr: *mut TqSyntheticModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSyntheticModuleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTemplateInfo> {
    #[inline]
    pub unsafe fn call_tq_template_info(self, __ptr: *mut TqTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTemplateInfoWithProperties> {
    #[inline]
    pub unsafe fn call_tq_template_info_with_properties(self, __ptr: *mut TqTemplateInfoWithProperties) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateInfoWithPropertiesVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTemplateObjectDescription> {
    #[inline]
    pub unsafe fn call_tq_template_object_description(self, __ptr: *mut TqTemplateObjectDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateObjectDescriptionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqThinString> {
    #[inline]
    pub unsafe fn call_tq_thin_string(self, __ptr: *mut TqThinString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqThinStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTrustedByteArray> {
    #[inline]
    pub unsafe fn call_tq_trusted_byte_array(self, __ptr: *mut TqTrustedByteArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedByteArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTrustedFixedArray> {
    #[inline]
    pub unsafe fn call_tq_trusted_fixed_array(self, __ptr: *mut TqTrustedFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn call_tq_trusted_fixed_array_base(self, __ptr: *mut TqTrustedFixedArrayBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedFixedArrayBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTrustedForeign> {
    #[inline]
    pub unsafe fn call_tq_trusted_foreign(self, __ptr: *mut TqTrustedForeign) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedForeignVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTrustedObject> {
    #[inline]
    pub unsafe fn call_tq_trusted_object(self, __ptr: *mut TqTrustedObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTrustedWeakFixedArray> {
    #[inline]
    pub unsafe fn call_tq_trusted_weak_fixed_array(self, __ptr: *mut TqTrustedWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedWeakFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurbofanBitsetType> {
    #[inline]
    pub unsafe fn call_tq_turbofan_bitset_type(self, __ptr: *mut TqTurbofanBitsetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanBitsetTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurbofanHeapConstantType> {
    #[inline]
    pub unsafe fn call_tq_turbofan_heap_constant_type(self, __ptr: *mut TqTurbofanHeapConstantType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanHeapConstantTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurbofanOtherNumberConstantType> {
    #[inline]
    pub unsafe fn call_tq_turbofan_other_number_constant_type(self, __ptr: *mut TqTurbofanOtherNumberConstantType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanOtherNumberConstantTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurbofanRangeType> {
    #[inline]
    pub unsafe fn call_tq_turbofan_range_type(self, __ptr: *mut TqTurbofanRangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanRangeTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurbofanType> {
    #[inline]
    pub unsafe fn call_tq_turbofan_type(self, __ptr: *mut TqTurbofanType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurbofanUnionType> {
    #[inline]
    pub unsafe fn call_tq_turbofan_union_type(self, __ptr: *mut TqTurbofanUnionType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanUnionTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftFloat64RangeType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_float64_range_type(self, __ptr: *mut TqTurboshaftFloat64RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64RangeTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftFloat64SetType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_float64_set_type(self, __ptr: *mut TqTurboshaftFloat64SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64SetTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftFloat64Type> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_float64_type(self, __ptr: *mut TqTurboshaftFloat64Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64TypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_type(self, __ptr: *mut TqTurboshaftType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftWord32RangeType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_word32_range_type(self, __ptr: *mut TqTurboshaftWord32RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32RangeTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftWord32SetType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_word32_set_type(self, __ptr: *mut TqTurboshaftWord32SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32SetTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftWord32Type> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_word32_type(self, __ptr: *mut TqTurboshaftWord32Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32TypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftWord64RangeType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_word64_range_type(self, __ptr: *mut TqTurboshaftWord64RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64RangeTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftWord64SetType> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_word64_set_type(self, __ptr: *mut TqTurboshaftWord64SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64SetTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqTurboshaftWord64Type> {
    #[inline]
    pub unsafe fn call_tq_turboshaft_word64_type(self, __ptr: *mut TqTurboshaftWord64Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64TypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqUncompiledData> {
    #[inline]
    pub unsafe fn call_tq_uncompiled_data(self, __ptr: *mut TqUncompiledData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqUncompiledDataWithPreparseData> {
    #[inline]
    pub unsafe fn call_tq_uncompiled_data_with_preparse_data(self, __ptr: *mut TqUncompiledDataWithPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithPreparseDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqUncompiledDataWithPreparseDataAndJob> {
    #[inline]
    pub unsafe fn call_tq_uncompiled_data_with_preparse_data_and_job(
        self,
        __ptr: *mut TqUncompiledDataWithPreparseDataAndJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithPreparseDataAndJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqUncompiledDataWithoutPreparseData> {
    #[inline]
    pub unsafe fn call_tq_uncompiled_data_without_preparse_data(self, __ptr: *mut TqUncompiledDataWithoutPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithoutPreparseDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqUncompiledDataWithoutPreparseDataWithJob> {
    #[inline]
    pub unsafe fn call_tq_uncompiled_data_without_preparse_data_with_job(
        self,
        __ptr: *mut TqUncompiledDataWithoutPreparseDataWithJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithoutPreparseDataWithJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqUninitializedHeapNumber> {
    #[inline]
    pub unsafe fn call_tq_uninitialized_heap_number(self, __ptr: *mut TqUninitializedHeapNumber) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUninitializedHeapNumberVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmArray> {
    #[inline]
    pub unsafe fn call_tq_wasm_array(self, __ptr: *mut TqWasmArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmCapiFunctionData> {
    #[inline]
    pub unsafe fn call_tq_wasm_capi_function_data(self, __ptr: *mut TqWasmCapiFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCapiFunctionDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmContinuationObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_continuation_object(self, __ptr: *mut TqWasmContinuationObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmContinuationObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmCustomMap> {
    #[inline]
    pub unsafe fn call_tq_wasm_custom_map(self, __ptr: *mut TqWasmCustomMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCustomMapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmCustomMapWrapper> {
    #[inline]
    pub unsafe fn call_tq_wasm_custom_map_wrapper(self, __ptr: *mut TqWasmCustomMapWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCustomMapWrapperVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmExceptionTag> {
    #[inline]
    pub unsafe fn call_tq_wasm_exception_tag(self, __ptr: *mut TqWasmExceptionTag) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmExceptionTagVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmExportedFunctionData> {
    #[inline]
    pub unsafe fn call_tq_wasm_exported_function_data(self, __ptr: *mut TqWasmExportedFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmExportedFunctionDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmFastApiCallData> {
    #[inline]
    pub unsafe fn call_tq_wasm_fast_api_call_data(self, __ptr: *mut TqWasmFastApiCallData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFastApiCallDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmFuncRef> {
    #[inline]
    pub unsafe fn call_tq_wasm_func_ref(self, __ptr: *mut TqWasmFuncRef) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFuncRefVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmFunctionData> {
    #[inline]
    pub unsafe fn call_tq_wasm_function_data(self, __ptr: *mut TqWasmFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFunctionDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmGlobalObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_global_object(self, __ptr: *mut TqWasmGlobalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmGlobalObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmImportData> {
    #[inline]
    pub unsafe fn call_tq_wasm_import_data(self, __ptr: *mut TqWasmImportData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmImportDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmInstanceObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_instance_object(self, __ptr: *mut TqWasmInstanceObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmInstanceObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmInternalFunction> {
    #[inline]
    pub unsafe fn call_tq_wasm_internal_function(self, __ptr: *mut TqWasmInternalFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmInternalFunctionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmMemoryObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_memory_object(self, __ptr: *mut TqWasmMemoryObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmMemoryObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmModuleObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_module_object(self, __ptr: *mut TqWasmModuleObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmModuleObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_object(self, __ptr: *mut TqWasmObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmResumeData> {
    #[inline]
    pub unsafe fn call_tq_wasm_resume_data(self, __ptr: *mut TqWasmResumeData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmResumeDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmStackObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_stack_object(self, __ptr: *mut TqWasmStackObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStackObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmStringViewIter> {
    #[inline]
    pub unsafe fn call_tq_wasm_string_view_iter(self, __ptr: *mut TqWasmStringViewIter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStringViewIterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmStruct> {
    #[inline]
    pub unsafe fn call_tq_wasm_struct(self, __ptr: *mut TqWasmStruct) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStructVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmSuspenderObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_suspender_object(self, __ptr: *mut TqWasmSuspenderObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmSuspenderObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmSuspendingObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_suspending_object(self, __ptr: *mut TqWasmSuspendingObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmSuspendingObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmTableObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_table_object(self, __ptr: *mut TqWasmTableObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTableObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmTagObject> {
    #[inline]
    pub unsafe fn call_tq_wasm_tag_object(self, __ptr: *mut TqWasmTagObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTagObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWasmTypeInfo> {
    #[inline]
    pub unsafe fn call_tq_wasm_type_info(self, __ptr: *mut TqWasmTypeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTypeInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWeakArrayList> {
    #[inline]
    pub unsafe fn call_tq_weak_array_list(self, __ptr: *mut TqWeakArrayList) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakArrayListVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWeakCell> {
    #[inline]
    pub unsafe fn call_tq_weak_cell(self, __ptr: *mut TqWeakCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakCellVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWeakFixedArray> {
    #[inline]
    pub unsafe fn call_tq_weak_fixed_array(self, __ptr: *mut TqWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TqWeakHomomorphicFixedArray> {
    #[inline]
    pub unsafe fn call_tq_weak_homomorphic_fixed_array(self, __ptr: *mut TqWeakHomomorphicFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakHomomorphicFixedArrayVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrTqObject {
    #[inline]
    pub unsafe fn from_unique_ptr_tq_access_check_info(__u: *mut UniquePtrTqAccessCheckInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqAccessCheckInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAccessCheckInfo>(*UniquePtrTqAccessCheckInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_accessor_info(__u: *mut UniquePtrTqAccessorInfo) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqAccessorInfo::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqAccessorInfo>(*UniquePtrTqAccessorInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_aliased_arguments_entry(__u: *mut UniquePtrTqAliasedArgumentsEntry) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqAliasedArgumentsEntry::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAliasedArgumentsEntry>(*UniquePtrTqAliasedArgumentsEntry::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_array_boilerplate_description(
        __u: *mut UniquePtrTqArrayBoilerplateDescription,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqArrayBoilerplateDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqArrayBoilerplateDescription>(
            *UniquePtrTqArrayBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_array_list(__u: *mut UniquePtrTqArrayList) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqArrayList::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqArrayList>(*UniquePtrTqArrayList::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_async_generator_request(__u: *mut UniquePtrTqAsyncGeneratorRequest) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqAsyncGeneratorRequest::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAsyncGeneratorRequest>(*UniquePtrTqAsyncGeneratorRequest::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_async_resume_task(__u: *mut UniquePtrTqAsyncResumeTask) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqAsyncResumeTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAsyncResumeTask>(*UniquePtrTqAsyncResumeTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_atom_regexp_data(__u: *mut UniquePtrTqAtomRegExpData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqAtomRegExpData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAtomRegExpData>(*UniquePtrTqAtomRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_break_point(__u: *mut UniquePtrTqBreakPoint) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqBreakPoint::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBreakPoint>(*UniquePtrTqBreakPoint::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_break_point_info(__u: *mut UniquePtrTqBreakPointInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqBreakPointInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBreakPointInfo>(*UniquePtrTqBreakPointInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_byte_array(__u: *mut UniquePtrTqByteArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqByteArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqByteArray>(*UniquePtrTqByteArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_bytecode_array(__u: *mut UniquePtrTqBytecodeArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqBytecodeArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBytecodeArray>(*UniquePtrTqBytecodeArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_bytecode_wrapper(__u: *mut UniquePtrTqBytecodeWrapper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqBytecodeWrapper::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBytecodeWrapper>(*UniquePtrTqBytecodeWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_call_site_info(__u: *mut UniquePtrTqCallSiteInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqCallSiteInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCallSiteInfo>(*UniquePtrTqCallSiteInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_callable_task(__u: *mut UniquePtrTqCallableTask) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqCallableTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCallableTask>(*UniquePtrTqCallableTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_callback_task(__u: *mut UniquePtrTqCallbackTask) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqCallbackTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCallbackTask>(*UniquePtrTqCallbackTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cell(__u: *mut UniquePtrTqCell) -> Self {
        let this = Self { __ptr: &raw mut (*UniquePtrTqCell::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqCell>(*UniquePtrTqCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_class_boilerplate(__u: *mut UniquePtrTqClassBoilerplate) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqClassBoilerplate::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqClassBoilerplate>(*UniquePtrTqClassBoilerplate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_closure_feedback_cell_array(
        __u: *mut UniquePtrTqClosureFeedbackCellArray,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqClosureFeedbackCellArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqClosureFeedbackCellArray>(
            *UniquePtrTqClosureFeedbackCellArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cons_string(__u: *mut UniquePtrTqConsString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqConsString::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqConsString>(*UniquePtrTqConsString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_context(__u: *mut UniquePtrTqContext) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqContext::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqContext>(*UniquePtrTqContext::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_context_cell(__u: *mut UniquePtrTqContextCell) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqContextCell::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqContextCell>(*UniquePtrTqContextCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_coverage_info(__u: *mut UniquePtrTqCoverageInfo) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqCoverageInfo::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqCoverageInfo>(*UniquePtrTqCoverageInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cpp_gc_managed_base(__u: *mut UniquePtrTqCppGCManagedBase) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqCppGCManagedBase::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCppGCManagedBase>(*UniquePtrTqCppGCManagedBase::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cpp_heap_external_object(__u: *mut UniquePtrTqCppHeapExternalObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqCppHeapExternalObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCppHeapExternalObject>(*UniquePtrTqCppHeapExternalObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_data_handler(__u: *mut UniquePtrTqDataHandler) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqDataHandler::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDataHandler>(*UniquePtrTqDataHandler::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_debug_info(__u: *mut UniquePtrTqDebugInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqDebugInfo::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDebugInfo>(*UniquePtrTqDebugInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_debug_script_scope_info(__u: *mut UniquePtrTqDebugScriptScopeInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqDebugScriptScopeInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDebugScriptScopeInfo>(*UniquePtrTqDebugScriptScopeInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_descriptor_array(__u: *mut UniquePtrTqDescriptorArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqDescriptorArray::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDescriptorArray>(*UniquePtrTqDescriptorArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_dictionary_template_info(__u: *mut UniquePtrTqDictionaryTemplateInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqDictionaryTemplateInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDictionaryTemplateInfo>(
            *UniquePtrTqDictionaryTemplateInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_embedder_data_array(__u: *mut UniquePtrTqEmbedderDataArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqEmbedderDataArray::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqEmbedderDataArray>(*UniquePtrTqEmbedderDataArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_enum_cache(__u: *mut UniquePtrTqEnumCache) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqEnumCache::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqEnumCache>(*UniquePtrTqEnumCache::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_error_stack_data(__u: *mut UniquePtrTqErrorStackData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqErrorStackData::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqErrorStackData>(*UniquePtrTqErrorStackData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_exposed_trusted_object(__u: *mut UniquePtrTqExposedTrustedObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqExposedTrustedObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqExposedTrustedObject>(*UniquePtrTqExposedTrustedObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_external_one_byte_string(__u: *mut UniquePtrTqExternalOneByteString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqExternalOneByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqExternalOneByteString>(*UniquePtrTqExternalOneByteString::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_external_two_byte_string(__u: *mut UniquePtrTqExternalTwoByteString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqExternalTwoByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqExternalTwoByteString>(*UniquePtrTqExternalTwoByteString::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_cell(__u: *mut UniquePtrTqFeedbackCell) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFeedbackCell::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFeedbackCell>(*UniquePtrTqFeedbackCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_metadata(__u: *mut UniquePtrTqFeedbackMetadata) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFeedbackMetadata::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFeedbackMetadata>(*UniquePtrTqFeedbackMetadata::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_vector(__u: *mut UniquePtrTqFeedbackVector) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFeedbackVector::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFeedbackVector>(*UniquePtrTqFeedbackVector::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_array(__u: *mut UniquePtrTqFixedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFixedArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFixedArray>(*UniquePtrTqFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_array_base(__u: *mut UniquePtrTqFixedArrayBase) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFixedArrayBase::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFixedArrayBase>(*UniquePtrTqFixedArrayBase::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_double_array(__u: *mut UniquePtrTqFixedDoubleArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFixedDoubleArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFixedDoubleArray>(*UniquePtrTqFixedDoubleArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_for_in_enumerator_holder(__u: *mut UniquePtrTqForInEnumeratorHolder) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqForInEnumeratorHolder::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqForInEnumeratorHolder>(*UniquePtrTqForInEnumeratorHolder::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_foreign(__u: *mut UniquePtrTqForeign) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqForeign::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqForeign>(*UniquePtrTqForeign::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_function_template_info(__u: *mut UniquePtrTqFunctionTemplateInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFunctionTemplateInfo::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFunctionTemplateInfo>(*UniquePtrTqFunctionTemplateInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_function_template_rare_data(
        __u: *mut UniquePtrTqFunctionTemplateRareData,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqFunctionTemplateRareData::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFunctionTemplateRareData>(
            *UniquePtrTqFunctionTemplateRareData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_heap_number(__u: *mut UniquePtrTqHeapNumber) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqHeapNumber::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqHeapNumber>(*UniquePtrTqHeapNumber::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_interceptor_info(__u: *mut UniquePtrTqInterceptorInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqInterceptorInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqInterceptorInfo>(*UniquePtrTqInterceptorInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_interpreter_data(__u: *mut UniquePtrTqInterpreterData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqInterpreterData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqInterpreterData>(*UniquePtrTqInterpreterData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_ir_regexp_data(__u: *mut UniquePtrTqIrRegExpData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqIrRegExpData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqIrRegExpData>(*UniquePtrTqIrRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_jsapi_object_with_embedder_slots(
        __u: *mut UniquePtrTqJSAPIObjectWithEmbedderSlots,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSAPIObjectWithEmbedderSlots::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAPIObjectWithEmbedderSlots>(
            *UniquePtrTqJSAPIObjectWithEmbedderSlots::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_arguments_object(__u: *mut UniquePtrTqJSArgumentsObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSArgumentsObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArgumentsObject>(*UniquePtrTqJSArgumentsObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array(__u: *mut UniquePtrTqJSArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArray>(*UniquePtrTqJSArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_buffer(__u: *mut UniquePtrTqJSArrayBuffer) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSArrayBuffer::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArrayBuffer>(*UniquePtrTqJSArrayBuffer::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_buffer_view(__u: *mut UniquePtrTqJSArrayBufferView) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSArrayBufferView::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArrayBufferView>(*UniquePtrTqJSArrayBufferView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_iterator(__u: *mut UniquePtrTqJSArrayIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSArrayIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArrayIterator>(*UniquePtrTqJSArrayIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_disposable_stack(__u: *mut UniquePtrTqJSAsyncDisposableStack) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSAsyncDisposableStack::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncDisposableStack>(
            *UniquePtrTqJSAsyncDisposableStack::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_from_sync_iterator(__u: *mut UniquePtrTqJSAsyncFromSyncIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSAsyncFromSyncIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncFromSyncIterator>(
            *UniquePtrTqJSAsyncFromSyncIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_function_object(__u: *mut UniquePtrTqJSAsyncFunctionObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSAsyncFunctionObject::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncFunctionObject>(*UniquePtrTqJSAsyncFunctionObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_generator_object(__u: *mut UniquePtrTqJSAsyncGeneratorObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSAsyncGeneratorObject::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncGeneratorObject>(
            *UniquePtrTqJSAsyncGeneratorObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_bound_function(__u: *mut UniquePtrTqJSBoundFunction) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSBoundFunction::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSBoundFunction>(*UniquePtrTqJSBoundFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collator(__u: *mut UniquePtrTqJSCollator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSCollator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCollator>(*UniquePtrTqJSCollator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collection(__u: *mut UniquePtrTqJSCollection) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSCollection::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCollection>(*UniquePtrTqJSCollection::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collection_iterator(__u: *mut UniquePtrTqJSCollectionIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSCollectionIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCollectionIterator>(*UniquePtrTqJSCollectionIterator::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_custom_elements_object(__u: *mut UniquePtrTqJSCustomElementsObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSCustomElementsObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCustomElementsObject>(
            *UniquePtrTqJSCustomElementsObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_data_view(__u: *mut UniquePtrTqJSDataView) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDataView::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDataView>(*UniquePtrTqJSDataView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_data_view_or_rab_gsab_data_view(
        __u: *mut UniquePtrTqJSDataViewOrRabGsabDataView,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDataViewOrRabGsabDataView::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDataViewOrRabGsabDataView>(
            *UniquePtrTqJSDataViewOrRabGsabDataView::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_date(__u: *mut UniquePtrTqJSDate) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDate::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDate>(*UniquePtrTqJSDate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_date_time_format(__u: *mut UniquePtrTqJSDateTimeFormat) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDateTimeFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDateTimeFormat>(*UniquePtrTqJSDateTimeFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_deferred_module_namespace(
        __u: *mut UniquePtrTqJSDeferredModuleNamespace,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDeferredModuleNamespace::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDeferredModuleNamespace>(
            *UniquePtrTqJSDeferredModuleNamespace::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_detached_typed_array(__u: *mut UniquePtrTqJSDetachedTypedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDetachedTypedArray::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDetachedTypedArray>(*UniquePtrTqJSDetachedTypedArray::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_display_names(__u: *mut UniquePtrTqJSDisplayNames) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDisplayNames::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDisplayNames>(*UniquePtrTqJSDisplayNames::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_disposable_stack_base(__u: *mut UniquePtrTqJSDisposableStackBase) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDisposableStackBase::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDisposableStackBase>(*UniquePtrTqJSDisposableStackBase::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_duration_format(__u: *mut UniquePtrTqJSDurationFormat) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSDurationFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDurationFormat>(*UniquePtrTqJSDurationFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_external_object(__u: *mut UniquePtrTqJSExternalObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSExternalObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSExternalObject>(*UniquePtrTqJSExternalObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_finalization_registry(__u: *mut UniquePtrTqJSFinalizationRegistry) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSFinalizationRegistry::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFinalizationRegistry>(
            *UniquePtrTqJSFinalizationRegistry::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function(__u: *mut UniquePtrTqJSFunction) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSFunction::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunction>(*UniquePtrTqJSFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_or_bound_function_or_wrapped_function(
        __u: *mut UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunctionOrBoundFunctionOrWrappedFunction>(
            *UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_with_prototype(__u: *mut UniquePtrTqJSFunctionWithPrototype) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSFunctionWithPrototype::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunctionWithPrototype>(
            *UniquePtrTqJSFunctionWithPrototype::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_without_prototype(
        __u: *mut UniquePtrTqJSFunctionWithoutPrototype,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSFunctionWithoutPrototype::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunctionWithoutPrototype>(
            *UniquePtrTqJSFunctionWithoutPrototype::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_generator_object(__u: *mut UniquePtrTqJSGeneratorObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSGeneratorObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSGeneratorObject>(*UniquePtrTqJSGeneratorObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_global_object(__u: *mut UniquePtrTqJSGlobalObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSGlobalObject::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSGlobalObject>(*UniquePtrTqJSGlobalObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_global_proxy(__u: *mut UniquePtrTqJSGlobalProxy) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSGlobalProxy::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSGlobalProxy>(*UniquePtrTqJSGlobalProxy::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_concat_helper(__u: *mut UniquePtrTqJSIteratorConcatHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorConcatHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorConcatHelper>(
            *UniquePtrTqJSIteratorConcatHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_drop_helper(__u: *mut UniquePtrTqJSIteratorDropHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorDropHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorDropHelper>(*UniquePtrTqJSIteratorDropHelper::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_filter_helper(__u: *mut UniquePtrTqJSIteratorFilterHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorFilterHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorFilterHelper>(
            *UniquePtrTqJSIteratorFilterHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_flat_map_helper(__u: *mut UniquePtrTqJSIteratorFlatMapHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorFlatMapHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorFlatMapHelper>(
            *UniquePtrTqJSIteratorFlatMapHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_helper(__u: *mut UniquePtrTqJSIteratorHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorHelper::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorHelper>(*UniquePtrTqJSIteratorHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_helper_simple(__u: *mut UniquePtrTqJSIteratorHelperSimple) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorHelperSimple::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorHelperSimple>(
            *UniquePtrTqJSIteratorHelperSimple::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_map_helper(__u: *mut UniquePtrTqJSIteratorMapHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorMapHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorMapHelper>(*UniquePtrTqJSIteratorMapHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_take_helper(__u: *mut UniquePtrTqJSIteratorTakeHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorTakeHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorTakeHelper>(*UniquePtrTqJSIteratorTakeHelper::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_zip_helper(__u: *mut UniquePtrTqJSIteratorZipHelper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorZipHelper::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorZipHelper>(*UniquePtrTqJSIteratorZipHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_zip_keyed_helper(
        __u: *mut UniquePtrTqJSIteratorZipKeyedHelper,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSIteratorZipKeyedHelper::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorZipKeyedHelper>(
            *UniquePtrTqJSIteratorZipKeyedHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_list_format(__u: *mut UniquePtrTqJSListFormat) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSListFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSListFormat>(*UniquePtrTqJSListFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_locale(__u: *mut UniquePtrTqJSLocale) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSLocale::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSLocale>(*UniquePtrTqJSLocale::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_map(__u: *mut UniquePtrTqJSMap) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSMap::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSMap>(*UniquePtrTqJSMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_map_iterator(__u: *mut UniquePtrTqJSMapIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSMapIterator::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSMapIterator>(*UniquePtrTqJSMapIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_message_object(__u: *mut UniquePtrTqJSMessageObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSMessageObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSMessageObject>(*UniquePtrTqJSMessageObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_module_namespace(__u: *mut UniquePtrTqJSModuleNamespace) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSModuleNamespace::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSModuleNamespace>(*UniquePtrTqJSModuleNamespace::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_number_format(__u: *mut UniquePtrTqJSNumberFormat) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSNumberFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSNumberFormat>(*UniquePtrTqJSNumberFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_object(__u: *mut UniquePtrTqJSObject) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqJSObject::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSObject>(*UniquePtrTqJSObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_object_with_embedder_slots(
        __u: *mut UniquePtrTqJSObjectWithEmbedderSlots,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSObjectWithEmbedderSlots::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSObjectWithEmbedderSlots>(
            *UniquePtrTqJSObjectWithEmbedderSlots::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_plural_rules(__u: *mut UniquePtrTqJSPluralRules) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSPluralRules::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSPluralRules>(*UniquePtrTqJSPluralRules::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_primitive_wrapper(__u: *mut UniquePtrTqJSPrimitiveWrapper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSPrimitiveWrapper::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSPrimitiveWrapper>(*UniquePtrTqJSPrimitiveWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_promise(__u: *mut UniquePtrTqJSPromise) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSPromise::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSPromise>(*UniquePtrTqJSPromise::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_proxy(__u: *mut UniquePtrTqJSProxy) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqJSProxy::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSProxy>(*UniquePtrTqJSProxy::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_rab_gsab_data_view(__u: *mut UniquePtrTqJSRabGsabDataView) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSRabGsabDataView::release(__u)).base.base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRabGsabDataView>(*UniquePtrTqJSRabGsabDataView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_raw_json(__u: *mut UniquePtrTqJSRawJson) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSRawJson::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRawJson>(*UniquePtrTqJSRawJson::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_receiver(__u: *mut UniquePtrTqJSReceiver) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqJSReceiver::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSReceiver>(*UniquePtrTqJSReceiver::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_regexp(__u: *mut UniquePtrTqJSRegExp) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSRegExp::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRegExp>(*UniquePtrTqJSRegExp::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_regexp_string_iterator(__u: *mut UniquePtrTqJSRegExpStringIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSRegExpStringIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRegExpStringIterator>(
            *UniquePtrTqJSRegExpStringIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_relative_time_format(__u: *mut UniquePtrTqJSRelativeTimeFormat) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSRelativeTimeFormat::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRelativeTimeFormat>(*UniquePtrTqJSRelativeTimeFormat::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segment_iterator(__u: *mut UniquePtrTqJSSegmentIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSegmentIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSegmentIterator>(*UniquePtrTqJSSegmentIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segmenter(__u: *mut UniquePtrTqJSSegmenter) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSegmenter::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSegmenter>(*UniquePtrTqJSSegmenter::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segments(__u: *mut UniquePtrTqJSSegments) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSegments::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSegments>(*UniquePtrTqJSSegments::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_set(__u: *mut UniquePtrTqJSSet) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSet::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSet>(*UniquePtrTqJSSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_set_iterator(__u: *mut UniquePtrTqJSSetIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSetIterator::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSetIterator>(*UniquePtrTqJSSetIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_shadow_realm(__u: *mut UniquePtrTqJSShadowRealm) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSShadowRealm::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSShadowRealm>(*UniquePtrTqJSShadowRealm::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_special_object(__u: *mut UniquePtrTqJSSpecialObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSpecialObject::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSpecialObject>(*UniquePtrTqJSSpecialObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_string_iterator(__u: *mut UniquePtrTqJSStringIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSStringIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSStringIterator>(*UniquePtrTqJSStringIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_sync_disposable_stack(__u: *mut UniquePtrTqJSSyncDisposableStack) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSSyncDisposableStack::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSyncDisposableStack>(*UniquePtrTqJSSyncDisposableStack::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_duration(__u: *mut UniquePtrTqJSTemporalDuration) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalDuration::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalDuration>(*UniquePtrTqJSTemporalDuration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_instant(__u: *mut UniquePtrTqJSTemporalInstant) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalInstant::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalInstant>(*UniquePtrTqJSTemporalInstant::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_date(__u: *mut UniquePtrTqJSTemporalPlainDate) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalPlainDate::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainDate>(*UniquePtrTqJSTemporalPlainDate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_date_time(__u: *mut UniquePtrTqJSTemporalPlainDateTime) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalPlainDateTime::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainDateTime>(
            *UniquePtrTqJSTemporalPlainDateTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_month_day(__u: *mut UniquePtrTqJSTemporalPlainMonthDay) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalPlainMonthDay::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainMonthDay>(
            *UniquePtrTqJSTemporalPlainMonthDay::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_time(__u: *mut UniquePtrTqJSTemporalPlainTime) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalPlainTime::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainTime>(*UniquePtrTqJSTemporalPlainTime::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_year_month(
        __u: *mut UniquePtrTqJSTemporalPlainYearMonth,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalPlainYearMonth::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainYearMonth>(
            *UniquePtrTqJSTemporalPlainYearMonth::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_zoned_date_time(__u: *mut UniquePtrTqJSTemporalZonedDateTime) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTemporalZonedDateTime::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalZonedDateTime>(
            *UniquePtrTqJSTemporalZonedDateTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_typed_array(__u: *mut UniquePtrTqJSTypedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSTypedArray::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTypedArray>(*UniquePtrTqJSTypedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_jsv8_break_iterator(__u: *mut UniquePtrTqJSV8BreakIterator) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSV8BreakIterator::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSV8BreakIterator>(*UniquePtrTqJSV8BreakIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_valid_iterator_wrapper(__u: *mut UniquePtrTqJSValidIteratorWrapper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSValidIteratorWrapper::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSValidIteratorWrapper>(
            *UniquePtrTqJSValidIteratorWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_collection(__u: *mut UniquePtrTqJSWeakCollection) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSWeakCollection::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakCollection>(*UniquePtrTqJSWeakCollection::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_map(__u: *mut UniquePtrTqJSWeakMap) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSWeakMap::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakMap>(*UniquePtrTqJSWeakMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_ref(__u: *mut UniquePtrTqJSWeakRef) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSWeakRef::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakRef>(*UniquePtrTqJSWeakRef::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_set(__u: *mut UniquePtrTqJSWeakSet) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSWeakSet::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakSet>(*UniquePtrTqJSWeakSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_wrapped_function(__u: *mut UniquePtrTqJSWrappedFunction) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqJSWrappedFunction::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWrappedFunction>(*UniquePtrTqJSWrappedFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_map(__u: *mut UniquePtrTqMap) -> Self {
        let this = Self { __ptr: &raw mut (*UniquePtrTqMap::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqMap>(*UniquePtrTqMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_mega_dom_handler(__u: *mut UniquePtrTqMegaDomHandler) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqMegaDomHandler::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqMegaDomHandler>(*UniquePtrTqMegaDomHandler::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_microtask(__u: *mut UniquePtrTqMicrotask) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqMicrotask::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqMicrotask>(*UniquePtrTqMicrotask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_module(__u: *mut UniquePtrTqModule) -> Self {
        let this = Self { __ptr: &raw mut (*UniquePtrTqModule::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqModule>(*UniquePtrTqModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_module_request(__u: *mut UniquePtrTqModuleRequest) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqModuleRequest::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqModuleRequest>(*UniquePtrTqModuleRequest::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_name(__u: *mut UniquePtrTqName) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqName::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqName>(*UniquePtrTqName::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_object_boilerplate_description(
        __u: *mut UniquePtrTqObjectBoilerplateDescription,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqObjectBoilerplateDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqObjectBoilerplateDescription>(
            *UniquePtrTqObjectBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_object_template_info(__u: *mut UniquePtrTqObjectTemplateInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqObjectTemplateInfo::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqObjectTemplateInfo>(*UniquePtrTqObjectTemplateInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_oddball(__u: *mut UniquePtrTqOddball) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqOddball::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqOddball>(*UniquePtrTqOddball::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_on_heap_basic_block_profiler_data(
        __u: *mut UniquePtrTqOnHeapBasicBlockProfilerData,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqOnHeapBasicBlockProfilerData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqOnHeapBasicBlockProfilerData>(
            *UniquePtrTqOnHeapBasicBlockProfilerData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_preparse_data(__u: *mut UniquePtrTqPreparseData) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqPreparseData::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqPreparseData>(*UniquePtrTqPreparseData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_primitive_heap_object(__u: *mut UniquePtrTqPrimitiveHeapObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPrimitiveHeapObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPrimitiveHeapObject>(*UniquePtrTqPrimitiveHeapObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_capability(__u: *mut UniquePtrTqPromiseCapability) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPromiseCapability::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseCapability>(*UniquePtrTqPromiseCapability::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_fulfill_reaction_job_task(
        __u: *mut UniquePtrTqPromiseFulfillReactionJobTask,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPromiseFulfillReactionJobTask::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseFulfillReactionJobTask>(
            *UniquePtrTqPromiseFulfillReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reaction(__u: *mut UniquePtrTqPromiseReaction) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPromiseReaction::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseReaction>(*UniquePtrTqPromiseReaction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reaction_job_task(__u: *mut UniquePtrTqPromiseReactionJobTask) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPromiseReactionJobTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseReactionJobTask>(
            *UniquePtrTqPromiseReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reject_reaction_job_task(
        __u: *mut UniquePtrTqPromiseRejectReactionJobTask,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPromiseRejectReactionJobTask::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseRejectReactionJobTask>(
            *UniquePtrTqPromiseRejectReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_resolve_thenable_job_task(
        __u: *mut UniquePtrTqPromiseResolveThenableJobTask,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPromiseResolveThenableJobTask::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseResolveThenableJobTask>(
            *UniquePtrTqPromiseResolveThenableJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_array(__u: *mut UniquePtrTqPropertyArray) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqPropertyArray::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqPropertyArray>(*UniquePtrTqPropertyArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_cell(__u: *mut UniquePtrTqPropertyCell) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqPropertyCell::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqPropertyCell>(*UniquePtrTqPropertyCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_descriptor_object(__u: *mut UniquePtrTqPropertyDescriptorObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPropertyDescriptorObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPropertyDescriptorObject>(
            *UniquePtrTqPropertyDescriptorObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_protected_fixed_array(__u: *mut UniquePtrTqProtectedFixedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqProtectedFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqProtectedFixedArray>(*UniquePtrTqProtectedFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_protected_weak_fixed_array(__u: *mut UniquePtrTqProtectedWeakFixedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqProtectedWeakFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqProtectedWeakFixedArray>(
            *UniquePtrTqProtectedWeakFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_prototype_info(__u: *mut UniquePtrTqPrototypeInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPrototypeInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPrototypeInfo>(*UniquePtrTqPrototypeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_prototype_shared_closure_info(
        __u: *mut UniquePtrTqPrototypeSharedClosureInfo,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqPrototypeSharedClosureInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPrototypeSharedClosureInfo>(
            *UniquePtrTqPrototypeSharedClosureInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_boilerplate_description(
        __u: *mut UniquePtrTqRegExpBoilerplateDescription,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqRegExpBoilerplateDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpBoilerplateDescription>(
            *UniquePtrTqRegExpBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_data(__u: *mut UniquePtrTqRegExpData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqRegExpData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpData>(*UniquePtrTqRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_data_wrapper(__u: *mut UniquePtrTqRegExpDataWrapper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqRegExpDataWrapper::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpDataWrapper>(*UniquePtrTqRegExpDataWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_match_info(__u: *mut UniquePtrTqRegExpMatchInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqRegExpMatchInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpMatchInfo>(*UniquePtrTqRegExpMatchInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_scope_info(__u: *mut UniquePtrTqScopeInfo) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqScopeInfo::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqScopeInfo>(*UniquePtrTqScopeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script(__u: *mut UniquePtrTqScript) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqScript::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqScript>(*UniquePtrTqScript::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script_context_table(__u: *mut UniquePtrTqScriptContextTable) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqScriptContextTable::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqScriptContextTable>(*UniquePtrTqScriptContextTable::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script_or_module(__u: *mut UniquePtrTqScriptOrModule) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqScriptOrModule::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqScriptOrModule>(*UniquePtrTqScriptOrModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_seq_one_byte_string(__u: *mut UniquePtrTqSeqOneByteString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSeqOneByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSeqOneByteString>(*UniquePtrTqSeqOneByteString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_seq_two_byte_string(__u: *mut UniquePtrTqSeqTwoByteString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSeqTwoByteString::release(__u)).base.base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSeqTwoByteString>(*UniquePtrTqSeqTwoByteString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_shared_function_info(__u: *mut UniquePtrTqSharedFunctionInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSharedFunctionInfo::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSharedFunctionInfo>(*UniquePtrTqSharedFunctionInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_shared_function_info_wrapper(
        __u: *mut UniquePtrTqSharedFunctionInfoWrapper,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSharedFunctionInfoWrapper::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSharedFunctionInfoWrapper>(
            *UniquePtrTqSharedFunctionInfoWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sliced_string(__u: *mut UniquePtrTqSlicedString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSlicedString::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSlicedString>(*UniquePtrTqSlicedString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sloppy_arguments_elements(__u: *mut UniquePtrTqSloppyArgumentsElements) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSloppyArgumentsElements::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSloppyArgumentsElements>(
            *UniquePtrTqSloppyArgumentsElements::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_map(__u: *mut UniquePtrTqSmallOrderedHashMap) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSmallOrderedHashMap::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedHashMap>(*UniquePtrTqSmallOrderedHashMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_set(__u: *mut UniquePtrTqSmallOrderedHashSet) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSmallOrderedHashSet::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedHashSet>(*UniquePtrTqSmallOrderedHashSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_table(__u: *mut UniquePtrTqSmallOrderedHashTable) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSmallOrderedHashTable::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedHashTable>(*UniquePtrTqSmallOrderedHashTable::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_name_dictionary(
        __u: *mut UniquePtrTqSmallOrderedNameDictionary,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSmallOrderedNameDictionary::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedNameDictionary>(
            *UniquePtrTqSmallOrderedNameDictionary::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sort_state(__u: *mut UniquePtrTqSortState) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqSortState::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqSortState>(*UniquePtrTqSortState::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_source_text_module(__u: *mut UniquePtrTqSourceTextModule) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSourceTextModule::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSourceTextModule>(*UniquePtrTqSourceTextModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_source_text_module_info_entry(
        __u: *mut UniquePtrTqSourceTextModuleInfoEntry,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSourceTextModuleInfoEntry::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSourceTextModuleInfoEntry>(
            *UniquePtrTqSourceTextModuleInfoEntry::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_stack_frame_info(__u: *mut UniquePtrTqStackFrameInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqStackFrameInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqStackFrameInfo>(*UniquePtrTqStackFrameInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_stack_trace_info(__u: *mut UniquePtrTqStackTraceInfo) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqStackTraceInfo::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqStackTraceInfo>(*UniquePtrTqStackTraceInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_string(__u: *mut UniquePtrTqString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqString::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqString>(*UniquePtrTqString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_struct(__u: *mut UniquePtrTqStruct) -> Self {
        let this = Self { __ptr: &raw mut (*UniquePtrTqStruct::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqStruct>(*UniquePtrTqStruct::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_swiss_name_dictionary(__u: *mut UniquePtrTqSwissNameDictionary) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSwissNameDictionary::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSwissNameDictionary>(*UniquePtrTqSwissNameDictionary::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_symbol(__u: *mut UniquePtrTqSymbol) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSymbol::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSymbol>(*UniquePtrTqSymbol::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_synthetic_module(__u: *mut UniquePtrTqSyntheticModule) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqSyntheticModule::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSyntheticModule>(*UniquePtrTqSyntheticModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_info(__u: *mut UniquePtrTqTemplateInfo) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqTemplateInfo::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTemplateInfo>(*UniquePtrTqTemplateInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_info_with_properties(
        __u: *mut UniquePtrTqTemplateInfoWithProperties,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTemplateInfoWithProperties::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTemplateInfoWithProperties>(
            *UniquePtrTqTemplateInfoWithProperties::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_object_description(
        __u: *mut UniquePtrTqTemplateObjectDescription,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTemplateObjectDescription::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTemplateObjectDescription>(
            *UniquePtrTqTemplateObjectDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_thin_string(__u: *mut UniquePtrTqThinString) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqThinString::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqThinString>(*UniquePtrTqThinString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_byte_array(__u: *mut UniquePtrTqTrustedByteArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTrustedByteArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedByteArray>(*UniquePtrTqTrustedByteArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_fixed_array(__u: *mut UniquePtrTqTrustedFixedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTrustedFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedFixedArray>(*UniquePtrTqTrustedFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_fixed_array_base(__u: *mut UniquePtrTqTrustedFixedArrayBase) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTrustedFixedArrayBase::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedFixedArrayBase>(*UniquePtrTqTrustedFixedArrayBase::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_foreign(__u: *mut UniquePtrTqTrustedForeign) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTrustedForeign::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedForeign>(*UniquePtrTqTrustedForeign::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_object(__u: *mut UniquePtrTqTrustedObject) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqTrustedObject::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTrustedObject>(*UniquePtrTqTrustedObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_weak_fixed_array(__u: *mut UniquePtrTqTrustedWeakFixedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTrustedWeakFixedArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedWeakFixedArray>(*UniquePtrTqTrustedWeakFixedArray::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_bitset_type(__u: *mut UniquePtrTqTurbofanBitsetType) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurbofanBitsetType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanBitsetType>(*UniquePtrTqTurbofanBitsetType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_heap_constant_type(
        __u: *mut UniquePtrTqTurbofanHeapConstantType,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurbofanHeapConstantType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanHeapConstantType>(
            *UniquePtrTqTurbofanHeapConstantType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_other_number_constant_type(
        __u: *mut UniquePtrTqTurbofanOtherNumberConstantType,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurbofanOtherNumberConstantType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanOtherNumberConstantType>(
            *UniquePtrTqTurbofanOtherNumberConstantType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_range_type(__u: *mut UniquePtrTqTurbofanRangeType) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurbofanRangeType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanRangeType>(*UniquePtrTqTurbofanRangeType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_type(__u: *mut UniquePtrTqTurbofanType) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqTurbofanType::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTurbofanType>(*UniquePtrTqTurbofanType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_union_type(__u: *mut UniquePtrTqTurbofanUnionType) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurbofanUnionType::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanUnionType>(*UniquePtrTqTurbofanUnionType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_range_type(
        __u: *mut UniquePtrTqTurboshaftFloat64RangeType,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftFloat64RangeType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftFloat64RangeType>(
            *UniquePtrTqTurboshaftFloat64RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_set_type(
        __u: *mut UniquePtrTqTurboshaftFloat64SetType,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftFloat64SetType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftFloat64SetType>(
            *UniquePtrTqTurboshaftFloat64SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_type(__u: *mut UniquePtrTqTurboshaftFloat64Type) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftFloat64Type::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftFloat64Type>(*UniquePtrTqTurboshaftFloat64Type::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_type(__u: *mut UniquePtrTqTurboshaftType) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftType::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftType>(*UniquePtrTqTurboshaftType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_range_type(
        __u: *mut UniquePtrTqTurboshaftWord32RangeType,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftWord32RangeType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord32RangeType>(
            *UniquePtrTqTurboshaftWord32RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_set_type(__u: *mut UniquePtrTqTurboshaftWord32SetType) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftWord32SetType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord32SetType>(
            *UniquePtrTqTurboshaftWord32SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_type(__u: *mut UniquePtrTqTurboshaftWord32Type) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftWord32Type::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord32Type>(*UniquePtrTqTurboshaftWord32Type::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_range_type(
        __u: *mut UniquePtrTqTurboshaftWord64RangeType,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftWord64RangeType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord64RangeType>(
            *UniquePtrTqTurboshaftWord64RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_set_type(__u: *mut UniquePtrTqTurboshaftWord64SetType) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftWord64SetType::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord64SetType>(
            *UniquePtrTqTurboshaftWord64SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_type(__u: *mut UniquePtrTqTurboshaftWord64Type) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqTurboshaftWord64Type::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord64Type>(*UniquePtrTqTurboshaftWord64Type::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data(__u: *mut UniquePtrTqUncompiledData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqUncompiledData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledData>(*UniquePtrTqUncompiledData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_with_preparse_data(
        __u: *mut UniquePtrTqUncompiledDataWithPreparseData,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqUncompiledDataWithPreparseData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithPreparseData>(
            *UniquePtrTqUncompiledDataWithPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_with_preparse_data_and_job(
        __u: *mut UniquePtrTqUncompiledDataWithPreparseDataAndJob,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqUncompiledDataWithPreparseDataAndJob::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithPreparseDataAndJob>(
            *UniquePtrTqUncompiledDataWithPreparseDataAndJob::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_without_preparse_data(
        __u: *mut UniquePtrTqUncompiledDataWithoutPreparseData,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqUncompiledDataWithoutPreparseData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithoutPreparseData>(
            *UniquePtrTqUncompiledDataWithoutPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_without_preparse_data_with_job(
        __u: *mut UniquePtrTqUncompiledDataWithoutPreparseDataWithJob,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqUncompiledDataWithoutPreparseDataWithJob::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithoutPreparseDataWithJob>(
            *UniquePtrTqUncompiledDataWithoutPreparseDataWithJob::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uninitialized_heap_number(__u: *mut UniquePtrTqUninitializedHeapNumber) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqUninitializedHeapNumber::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUninitializedHeapNumber>(
            *UniquePtrTqUninitializedHeapNumber::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_array(__u: *mut UniquePtrTqWasmArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmArray::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmArray>(*UniquePtrTqWasmArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_capi_function_data(__u: *mut UniquePtrTqWasmCapiFunctionData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmCapiFunctionData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmCapiFunctionData>(*UniquePtrTqWasmCapiFunctionData::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_continuation_object(__u: *mut UniquePtrTqWasmContinuationObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmContinuationObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmContinuationObject>(
            *UniquePtrTqWasmContinuationObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_custom_map(__u: *mut UniquePtrTqWasmCustomMap) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmCustomMap::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmCustomMap>(*UniquePtrTqWasmCustomMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_custom_map_wrapper(__u: *mut UniquePtrTqWasmCustomMapWrapper) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmCustomMapWrapper::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmCustomMapWrapper>(*UniquePtrTqWasmCustomMapWrapper::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_exception_tag(__u: *mut UniquePtrTqWasmExceptionTag) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmExceptionTag::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmExceptionTag>(*UniquePtrTqWasmExceptionTag::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_exported_function_data(
        __u: *mut UniquePtrTqWasmExportedFunctionData,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmExportedFunctionData::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmExportedFunctionData>(
            *UniquePtrTqWasmExportedFunctionData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_fast_api_call_data(__u: *mut UniquePtrTqWasmFastApiCallData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmFastApiCallData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmFastApiCallData>(*UniquePtrTqWasmFastApiCallData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_func_ref(__u: *mut UniquePtrTqWasmFuncRef) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqWasmFuncRef::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqWasmFuncRef>(*UniquePtrTqWasmFuncRef::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_function_data(__u: *mut UniquePtrTqWasmFunctionData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmFunctionData::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmFunctionData>(*UniquePtrTqWasmFunctionData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_global_object(__u: *mut UniquePtrTqWasmGlobalObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmGlobalObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmGlobalObject>(*UniquePtrTqWasmGlobalObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_import_data(__u: *mut UniquePtrTqWasmImportData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmImportData::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmImportData>(*UniquePtrTqWasmImportData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_instance_object(__u: *mut UniquePtrTqWasmInstanceObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmInstanceObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmInstanceObject>(*UniquePtrTqWasmInstanceObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_internal_function(__u: *mut UniquePtrTqWasmInternalFunction) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmInternalFunction::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmInternalFunction>(*UniquePtrTqWasmInternalFunction::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_memory_object(__u: *mut UniquePtrTqWasmMemoryObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmMemoryObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmMemoryObject>(*UniquePtrTqWasmMemoryObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_module_object(__u: *mut UniquePtrTqWasmModuleObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmModuleObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmModuleObject>(*UniquePtrTqWasmModuleObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_object(__u: *mut UniquePtrTqWasmObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmObject::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmObject>(*UniquePtrTqWasmObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_resume_data(__u: *mut UniquePtrTqWasmResumeData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmResumeData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmResumeData>(*UniquePtrTqWasmResumeData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_stack_object(__u: *mut UniquePtrTqWasmStackObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmStackObject::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmStackObject>(*UniquePtrTqWasmStackObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_string_view_iter(__u: *mut UniquePtrTqWasmStringViewIter) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmStringViewIter::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmStringViewIter>(*UniquePtrTqWasmStringViewIter::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_struct(__u: *mut UniquePtrTqWasmStruct) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmStruct::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmStruct>(*UniquePtrTqWasmStruct::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_suspender_object(__u: *mut UniquePtrTqWasmSuspenderObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmSuspenderObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmSuspenderObject>(*UniquePtrTqWasmSuspenderObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_suspending_object(__u: *mut UniquePtrTqWasmSuspendingObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmSuspendingObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmSuspendingObject>(*UniquePtrTqWasmSuspendingObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_table_object(__u: *mut UniquePtrTqWasmTableObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmTableObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmTableObject>(*UniquePtrTqWasmTableObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_tag_object(__u: *mut UniquePtrTqWasmTagObject) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWasmTagObject::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmTagObject>(*UniquePtrTqWasmTagObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_type_info(__u: *mut UniquePtrTqWasmTypeInfo) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqWasmTypeInfo::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqWasmTypeInfo>(*UniquePtrTqWasmTypeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_array_list(__u: *mut UniquePtrTqWeakArrayList) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqWeakArrayList::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqWeakArrayList>(*UniquePtrTqWeakArrayList::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_cell(__u: *mut UniquePtrTqWeakCell) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrTqWeakCell::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqWeakCell>(*UniquePtrTqWeakCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_fixed_array(__u: *mut UniquePtrTqWeakFixedArray) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWeakFixedArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWeakFixedArray>(*UniquePtrTqWeakFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_homomorphic_fixed_array(
        __u: *mut UniquePtrTqWeakHomomorphicFixedArray,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTqWeakHomomorphicFixedArray::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWeakHomomorphicFixedArray>(
            *UniquePtrTqWeakHomomorphicFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn reset_tq_object(this: *mut Self, __p: *mut TqObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqObject> { _empty: 0, _of: std::marker::PhantomData }.call_tq_object(tmp);
        }
    }
}

impl UniquePtrTqAccessCheckInfo {
    #[inline]
    pub unsafe fn reset_tq_access_check_info(this: *mut Self, __p: *mut TqAccessCheckInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqAccessCheckInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_access_check_info(tmp);
        }
    }
}

impl UniquePtrTqAccessorInfo {
    #[inline]
    pub unsafe fn reset_tq_accessor_info(this: *mut Self, __p: *mut TqAccessorInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqAccessorInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_accessor_info(tmp);
        }
    }
}

impl UniquePtrTqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn reset_tq_aliased_arguments_entry(this: *mut Self, __p: *mut TqAliasedArgumentsEntry) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqAliasedArgumentsEntry> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_aliased_arguments_entry(tmp);
        }
    }
}

impl UniquePtrTqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn reset_tq_array_boilerplate_description(this: *mut Self, __p: *mut TqArrayBoilerplateDescription) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqArrayBoilerplateDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_array_boilerplate_description(tmp);
        }
    }
}

impl UniquePtrTqArrayList {
    #[inline]
    pub unsafe fn reset_tq_array_list(this: *mut Self, __p: *mut TqArrayList) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqArrayList> { _empty: 0, _of: std::marker::PhantomData }.call_tq_array_list(tmp);
        }
    }
}

impl UniquePtrTqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn reset_tq_async_generator_request(this: *mut Self, __p: *mut TqAsyncGeneratorRequest) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqAsyncGeneratorRequest> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_async_generator_request(tmp);
        }
    }
}

impl UniquePtrTqAsyncResumeTask {
    #[inline]
    pub unsafe fn reset_tq_async_resume_task(this: *mut Self, __p: *mut TqAsyncResumeTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqAsyncResumeTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_async_resume_task(tmp);
        }
    }
}

impl UniquePtrTqAtomRegExpData {
    #[inline]
    pub unsafe fn reset_tq_atom_regexp_data(this: *mut Self, __p: *mut TqAtomRegExpData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqAtomRegExpData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_atom_regexp_data(tmp);
        }
    }
}

impl UniquePtrTqBreakPoint {
    #[inline]
    pub unsafe fn reset_tq_break_point(this: *mut Self, __p: *mut TqBreakPoint) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqBreakPoint> { _empty: 0, _of: std::marker::PhantomData }.call_tq_break_point(tmp);
        }
    }
}

impl UniquePtrTqBreakPointInfo {
    #[inline]
    pub unsafe fn reset_tq_break_point_info(this: *mut Self, __p: *mut TqBreakPointInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqBreakPointInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_break_point_info(tmp);
        }
    }
}

impl UniquePtrTqByteArray {
    #[inline]
    pub unsafe fn reset_tq_byte_array(this: *mut Self, __p: *mut TqByteArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqByteArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_byte_array(tmp);
        }
    }
}

impl UniquePtrTqBytecodeArray {
    #[inline]
    pub unsafe fn reset_tq_bytecode_array(this: *mut Self, __p: *mut TqBytecodeArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqBytecodeArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_bytecode_array(tmp);
        }
    }
}

impl UniquePtrTqBytecodeWrapper {
    #[inline]
    pub unsafe fn reset_tq_bytecode_wrapper(this: *mut Self, __p: *mut TqBytecodeWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqBytecodeWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_bytecode_wrapper(tmp);
        }
    }
}

impl UniquePtrTqCallSiteInfo {
    #[inline]
    pub unsafe fn reset_tq_call_site_info(this: *mut Self, __p: *mut TqCallSiteInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCallSiteInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_call_site_info(tmp);
        }
    }
}

impl UniquePtrTqCallableTask {
    #[inline]
    pub unsafe fn reset_tq_callable_task(this: *mut Self, __p: *mut TqCallableTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCallableTask> { _empty: 0, _of: std::marker::PhantomData }.call_tq_callable_task(tmp);
        }
    }
}

impl UniquePtrTqCallbackTask {
    #[inline]
    pub unsafe fn reset_tq_callback_task(this: *mut Self, __p: *mut TqCallbackTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCallbackTask> { _empty: 0, _of: std::marker::PhantomData }.call_tq_callback_task(tmp);
        }
    }
}

impl UniquePtrTqCell {
    #[inline]
    pub unsafe fn reset_tq_cell(this: *mut Self, __p: *mut TqCell) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCell> { _empty: 0, _of: std::marker::PhantomData }.call_tq_cell(tmp);
        }
    }
}

impl UniquePtrTqClassBoilerplate {
    #[inline]
    pub unsafe fn reset_tq_class_boilerplate(this: *mut Self, __p: *mut TqClassBoilerplate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqClassBoilerplate> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_class_boilerplate(tmp);
        }
    }
}

impl UniquePtrTqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn reset_tq_closure_feedback_cell_array(this: *mut Self, __p: *mut TqClosureFeedbackCellArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqClosureFeedbackCellArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_closure_feedback_cell_array(tmp);
        }
    }
}

impl UniquePtrTqConsString {
    #[inline]
    pub unsafe fn reset_tq_cons_string(this: *mut Self, __p: *mut TqConsString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqConsString> { _empty: 0, _of: std::marker::PhantomData }.call_tq_cons_string(tmp);
        }
    }
}

impl UniquePtrTqContext {
    #[inline]
    pub unsafe fn reset_tq_context(this: *mut Self, __p: *mut TqContext) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqContext> { _empty: 0, _of: std::marker::PhantomData }.call_tq_context(tmp);
        }
    }
}

impl UniquePtrTqContextCell {
    #[inline]
    pub unsafe fn reset_tq_context_cell(this: *mut Self, __p: *mut TqContextCell) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqContextCell> { _empty: 0, _of: std::marker::PhantomData }.call_tq_context_cell(tmp);
        }
    }
}

impl UniquePtrTqCoverageInfo {
    #[inline]
    pub unsafe fn reset_tq_coverage_info(this: *mut Self, __p: *mut TqCoverageInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCoverageInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_coverage_info(tmp);
        }
    }
}

impl UniquePtrTqCppGCManagedBase {
    #[inline]
    pub unsafe fn reset_tq_cpp_gc_managed_base(this: *mut Self, __p: *mut TqCppGCManagedBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCppGCManagedBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_cpp_gc_managed_base(tmp);
        }
    }
}

impl UniquePtrTqCppHeapExternalObject {
    #[inline]
    pub unsafe fn reset_tq_cpp_heap_external_object(this: *mut Self, __p: *mut TqCppHeapExternalObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqCppHeapExternalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_cpp_heap_external_object(tmp);
        }
    }
}

impl UniquePtrTqDataHandler {
    #[inline]
    pub unsafe fn reset_tq_data_handler(this: *mut Self, __p: *mut TqDataHandler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqDataHandler> { _empty: 0, _of: std::marker::PhantomData }.call_tq_data_handler(tmp);
        }
    }
}

impl UniquePtrTqDebugInfo {
    #[inline]
    pub unsafe fn reset_tq_debug_info(this: *mut Self, __p: *mut TqDebugInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqDebugInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_debug_info(tmp);
        }
    }
}

impl UniquePtrTqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn reset_tq_debug_script_scope_info(this: *mut Self, __p: *mut TqDebugScriptScopeInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqDebugScriptScopeInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_debug_script_scope_info(tmp);
        }
    }
}

impl UniquePtrTqDescriptorArray {
    #[inline]
    pub unsafe fn reset_tq_descriptor_array(this: *mut Self, __p: *mut TqDescriptorArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqDescriptorArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_descriptor_array(tmp);
        }
    }
}

impl UniquePtrTqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn reset_tq_dictionary_template_info(this: *mut Self, __p: *mut TqDictionaryTemplateInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqDictionaryTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_dictionary_template_info(tmp);
        }
    }
}

impl UniquePtrTqEmbedderDataArray {
    #[inline]
    pub unsafe fn reset_tq_embedder_data_array(this: *mut Self, __p: *mut TqEmbedderDataArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqEmbedderDataArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_embedder_data_array(tmp);
        }
    }
}

impl UniquePtrTqEnumCache {
    #[inline]
    pub unsafe fn reset_tq_enum_cache(this: *mut Self, __p: *mut TqEnumCache) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqEnumCache> { _empty: 0, _of: std::marker::PhantomData }.call_tq_enum_cache(tmp);
        }
    }
}

impl UniquePtrTqErrorStackData {
    #[inline]
    pub unsafe fn reset_tq_error_stack_data(this: *mut Self, __p: *mut TqErrorStackData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqErrorStackData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_error_stack_data(tmp);
        }
    }
}

impl UniquePtrTqExposedTrustedObject {
    #[inline]
    pub unsafe fn reset_tq_exposed_trusted_object(this: *mut Self, __p: *mut TqExposedTrustedObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqExposedTrustedObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_exposed_trusted_object(tmp);
        }
    }
}

impl UniquePtrTqExternalOneByteString {
    #[inline]
    pub unsafe fn reset_tq_external_one_byte_string(this: *mut Self, __p: *mut TqExternalOneByteString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqExternalOneByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_external_one_byte_string(tmp);
        }
    }
}

impl UniquePtrTqExternalTwoByteString {
    #[inline]
    pub unsafe fn reset_tq_external_two_byte_string(this: *mut Self, __p: *mut TqExternalTwoByteString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqExternalTwoByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_external_two_byte_string(tmp);
        }
    }
}

impl UniquePtrTqFeedbackCell {
    #[inline]
    pub unsafe fn reset_tq_feedback_cell(this: *mut Self, __p: *mut TqFeedbackCell) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFeedbackCell> { _empty: 0, _of: std::marker::PhantomData }.call_tq_feedback_cell(tmp);
        }
    }
}

impl UniquePtrTqFeedbackMetadata {
    #[inline]
    pub unsafe fn reset_tq_feedback_metadata(this: *mut Self, __p: *mut TqFeedbackMetadata) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFeedbackMetadata> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_feedback_metadata(tmp);
        }
    }
}

impl UniquePtrTqFeedbackVector {
    #[inline]
    pub unsafe fn reset_tq_feedback_vector(this: *mut Self, __p: *mut TqFeedbackVector) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFeedbackVector> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_feedback_vector(tmp);
        }
    }
}

impl UniquePtrTqFixedArray {
    #[inline]
    pub unsafe fn reset_tq_fixed_array(this: *mut Self, __p: *mut TqFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFixedArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_fixed_array(tmp);
        }
    }
}

impl UniquePtrTqFixedArrayBase {
    #[inline]
    pub unsafe fn reset_tq_fixed_array_base(this: *mut Self, __p: *mut TqFixedArrayBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFixedArrayBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_fixed_array_base(tmp);
        }
    }
}

impl UniquePtrTqFixedDoubleArray {
    #[inline]
    pub unsafe fn reset_tq_fixed_double_array(this: *mut Self, __p: *mut TqFixedDoubleArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFixedDoubleArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_fixed_double_array(tmp);
        }
    }
}

impl UniquePtrTqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn reset_tq_for_in_enumerator_holder(this: *mut Self, __p: *mut TqForInEnumeratorHolder) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqForInEnumeratorHolder> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_for_in_enumerator_holder(tmp);
        }
    }
}

impl UniquePtrTqForeign {
    #[inline]
    pub unsafe fn reset_tq_foreign(this: *mut Self, __p: *mut TqForeign) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqForeign> { _empty: 0, _of: std::marker::PhantomData }.call_tq_foreign(tmp);
        }
    }
}

impl UniquePtrTqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn reset_tq_function_template_info(this: *mut Self, __p: *mut TqFunctionTemplateInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFunctionTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_function_template_info(tmp);
        }
    }
}

impl UniquePtrTqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn reset_tq_function_template_rare_data(this: *mut Self, __p: *mut TqFunctionTemplateRareData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqFunctionTemplateRareData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_function_template_rare_data(tmp);
        }
    }
}

impl UniquePtrTqHeapNumber {
    #[inline]
    pub unsafe fn reset_tq_heap_number(this: *mut Self, __p: *mut TqHeapNumber) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqHeapNumber> { _empty: 0, _of: std::marker::PhantomData }.call_tq_heap_number(tmp);
        }
    }
}

impl UniquePtrTqHeapObject {
    #[inline]
    pub unsafe fn reset_tq_heap_object(this: *mut Self, __p: *mut TqHeapObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqHeapObject> { _empty: 0, _of: std::marker::PhantomData }.call_tq_heap_object(tmp);
        }
    }
}

impl UniquePtrTqInterceptorInfo {
    #[inline]
    pub unsafe fn reset_tq_interceptor_info(this: *mut Self, __p: *mut TqInterceptorInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqInterceptorInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_interceptor_info(tmp);
        }
    }
}

impl UniquePtrTqInterpreterData {
    #[inline]
    pub unsafe fn reset_tq_interpreter_data(this: *mut Self, __p: *mut TqInterpreterData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqInterpreterData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_interpreter_data(tmp);
        }
    }
}

impl UniquePtrTqIrRegExpData {
    #[inline]
    pub unsafe fn reset_tq_ir_regexp_data(this: *mut Self, __p: *mut TqIrRegExpData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqIrRegExpData> { _empty: 0, _of: std::marker::PhantomData }.call_tq_ir_regexp_data(tmp);
        }
    }
}

impl UniquePtrTqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn reset_tq_jsapi_object_with_embedder_slots(this: *mut Self, __p: *mut TqJSAPIObjectWithEmbedderSlots) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSAPIObjectWithEmbedderSlots> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_jsapi_object_with_embedder_slots(tmp);
        }
    }
}

impl UniquePtrTqJSArgumentsObject {
    #[inline]
    pub unsafe fn reset_tq_js_arguments_object(this: *mut Self, __p: *mut TqJSArgumentsObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSArgumentsObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_arguments_object(tmp);
        }
    }
}

impl UniquePtrTqJSArray {
    #[inline]
    pub unsafe fn reset_tq_js_array(this: *mut Self, __p: *mut TqJSArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_array(tmp);
        }
    }
}

impl UniquePtrTqJSArrayBuffer {
    #[inline]
    pub unsafe fn reset_tq_js_array_buffer(this: *mut Self, __p: *mut TqJSArrayBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSArrayBuffer> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_array_buffer(tmp);
        }
    }
}

impl UniquePtrTqJSArrayBufferView {
    #[inline]
    pub unsafe fn reset_tq_js_array_buffer_view(this: *mut Self, __p: *mut TqJSArrayBufferView) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSArrayBufferView> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_array_buffer_view(tmp);
        }
    }
}

impl UniquePtrTqJSArrayIterator {
    #[inline]
    pub unsafe fn reset_tq_js_array_iterator(this: *mut Self, __p: *mut TqJSArrayIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSArrayIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_array_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn reset_tq_js_async_disposable_stack(this: *mut Self, __p: *mut TqJSAsyncDisposableStack) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSAsyncDisposableStack> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_async_disposable_stack(tmp);
        }
    }
}

impl UniquePtrTqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn reset_tq_js_async_from_sync_iterator(this: *mut Self, __p: *mut TqJSAsyncFromSyncIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSAsyncFromSyncIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_async_from_sync_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn reset_tq_js_async_function_object(this: *mut Self, __p: *mut TqJSAsyncFunctionObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSAsyncFunctionObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_async_function_object(tmp);
        }
    }
}

impl UniquePtrTqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn reset_tq_js_async_generator_object(this: *mut Self, __p: *mut TqJSAsyncGeneratorObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSAsyncGeneratorObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_async_generator_object(tmp);
        }
    }
}

impl UniquePtrTqJSBoundFunction {
    #[inline]
    pub unsafe fn reset_tq_js_bound_function(this: *mut Self, __p: *mut TqJSBoundFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSBoundFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_bound_function(tmp);
        }
    }
}

impl UniquePtrTqJSCollator {
    #[inline]
    pub unsafe fn reset_tq_js_collator(this: *mut Self, __p: *mut TqJSCollator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSCollator> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_collator(tmp);
        }
    }
}

impl UniquePtrTqJSCollection {
    #[inline]
    pub unsafe fn reset_tq_js_collection(this: *mut Self, __p: *mut TqJSCollection) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSCollection> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_collection(tmp);
        }
    }
}

impl UniquePtrTqJSCollectionIterator {
    #[inline]
    pub unsafe fn reset_tq_js_collection_iterator(this: *mut Self, __p: *mut TqJSCollectionIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSCollectionIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_collection_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSCustomElementsObject {
    #[inline]
    pub unsafe fn reset_tq_js_custom_elements_object(this: *mut Self, __p: *mut TqJSCustomElementsObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSCustomElementsObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_custom_elements_object(tmp);
        }
    }
}

impl UniquePtrTqJSDataView {
    #[inline]
    pub unsafe fn reset_tq_js_data_view(this: *mut Self, __p: *mut TqJSDataView) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDataView> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_data_view(tmp);
        }
    }
}

impl UniquePtrTqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn reset_tq_js_data_view_or_rab_gsab_data_view(
        this: *mut Self,
        __p: *mut TqJSDataViewOrRabGsabDataView,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDataViewOrRabGsabDataView> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_data_view_or_rab_gsab_data_view(tmp);
        }
    }
}

impl UniquePtrTqJSDate {
    #[inline]
    pub unsafe fn reset_tq_js_date(this: *mut Self, __p: *mut TqJSDate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDate> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_date(tmp);
        }
    }
}

impl UniquePtrTqJSDateTimeFormat {
    #[inline]
    pub unsafe fn reset_tq_js_date_time_format(this: *mut Self, __p: *mut TqJSDateTimeFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDateTimeFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_date_time_format(tmp);
        }
    }
}

impl UniquePtrTqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn reset_tq_js_deferred_module_namespace(this: *mut Self, __p: *mut TqJSDeferredModuleNamespace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDeferredModuleNamespace> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_deferred_module_namespace(tmp);
        }
    }
}

impl UniquePtrTqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn reset_tq_js_detached_typed_array(this: *mut Self, __p: *mut TqJSDetachedTypedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDetachedTypedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_detached_typed_array(tmp);
        }
    }
}

impl UniquePtrTqJSDisplayNames {
    #[inline]
    pub unsafe fn reset_tq_js_display_names(this: *mut Self, __p: *mut TqJSDisplayNames) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDisplayNames> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_display_names(tmp);
        }
    }
}

impl UniquePtrTqJSDisposableStackBase {
    #[inline]
    pub unsafe fn reset_tq_js_disposable_stack_base(this: *mut Self, __p: *mut TqJSDisposableStackBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDisposableStackBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_disposable_stack_base(tmp);
        }
    }
}

impl UniquePtrTqJSDurationFormat {
    #[inline]
    pub unsafe fn reset_tq_js_duration_format(this: *mut Self, __p: *mut TqJSDurationFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSDurationFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_duration_format(tmp);
        }
    }
}

impl UniquePtrTqJSExternalObject {
    #[inline]
    pub unsafe fn reset_tq_js_external_object(this: *mut Self, __p: *mut TqJSExternalObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSExternalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_external_object(tmp);
        }
    }
}

impl UniquePtrTqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn reset_tq_js_finalization_registry(this: *mut Self, __p: *mut TqJSFinalizationRegistry) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSFinalizationRegistry> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_finalization_registry(tmp);
        }
    }
}

impl UniquePtrTqJSFunction {
    #[inline]
    pub unsafe fn reset_tq_js_function(this: *mut Self, __p: *mut TqJSFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSFunction> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_function(tmp);
        }
    }
}

impl UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction {
    #[inline]
    pub unsafe fn reset_tq_js_function_or_bound_function_or_wrapped_function(
        this: *mut Self,
        __p: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSFunctionOrBoundFunctionOrWrappedFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_function_or_bound_function_or_wrapped_function(tmp);
        }
    }
}

impl UniquePtrTqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn reset_tq_js_function_with_prototype(this: *mut Self, __p: *mut TqJSFunctionWithPrototype) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSFunctionWithPrototype> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_function_with_prototype(tmp);
        }
    }
}

impl UniquePtrTqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn reset_tq_js_function_without_prototype(this: *mut Self, __p: *mut TqJSFunctionWithoutPrototype) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSFunctionWithoutPrototype> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_function_without_prototype(tmp);
        }
    }
}

impl UniquePtrTqJSGeneratorObject {
    #[inline]
    pub unsafe fn reset_tq_js_generator_object(this: *mut Self, __p: *mut TqJSGeneratorObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSGeneratorObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_generator_object(tmp);
        }
    }
}

impl UniquePtrTqJSGlobalObject {
    #[inline]
    pub unsafe fn reset_tq_js_global_object(this: *mut Self, __p: *mut TqJSGlobalObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSGlobalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_global_object(tmp);
        }
    }
}

impl UniquePtrTqJSGlobalProxy {
    #[inline]
    pub unsafe fn reset_tq_js_global_proxy(this: *mut Self, __p: *mut TqJSGlobalProxy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSGlobalProxy> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_global_proxy(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_concat_helper(this: *mut Self, __p: *mut TqJSIteratorConcatHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorConcatHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_concat_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_drop_helper(this: *mut Self, __p: *mut TqJSIteratorDropHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorDropHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_drop_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_filter_helper(this: *mut Self, __p: *mut TqJSIteratorFilterHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorFilterHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_filter_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_flat_map_helper(this: *mut Self, __p: *mut TqJSIteratorFlatMapHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorFlatMapHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_flat_map_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_helper(this: *mut Self, __p: *mut TqJSIteratorHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_helper_simple(this: *mut Self, __p: *mut TqJSIteratorHelperSimple) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorHelperSimple> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_helper_simple(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_map_helper(this: *mut Self, __p: *mut TqJSIteratorMapHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorMapHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_map_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_take_helper(this: *mut Self, __p: *mut TqJSIteratorTakeHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorTakeHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_take_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_zip_helper(this: *mut Self, __p: *mut TqJSIteratorZipHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorZipHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_zip_helper(tmp);
        }
    }
}

impl UniquePtrTqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn reset_tq_js_iterator_zip_keyed_helper(this: *mut Self, __p: *mut TqJSIteratorZipKeyedHelper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSIteratorZipKeyedHelper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_iterator_zip_keyed_helper(tmp);
        }
    }
}

impl UniquePtrTqJSListFormat {
    #[inline]
    pub unsafe fn reset_tq_js_list_format(this: *mut Self, __p: *mut TqJSListFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSListFormat> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_list_format(tmp);
        }
    }
}

impl UniquePtrTqJSLocale {
    #[inline]
    pub unsafe fn reset_tq_js_locale(this: *mut Self, __p: *mut TqJSLocale) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSLocale> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_locale(tmp);
        }
    }
}

impl UniquePtrTqJSMap {
    #[inline]
    pub unsafe fn reset_tq_js_map(this: *mut Self, __p: *mut TqJSMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSMap> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_map(tmp);
        }
    }
}

impl UniquePtrTqJSMapIterator {
    #[inline]
    pub unsafe fn reset_tq_js_map_iterator(this: *mut Self, __p: *mut TqJSMapIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSMapIterator> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_map_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSMessageObject {
    #[inline]
    pub unsafe fn reset_tq_js_message_object(this: *mut Self, __p: *mut TqJSMessageObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSMessageObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_message_object(tmp);
        }
    }
}

impl UniquePtrTqJSModuleNamespace {
    #[inline]
    pub unsafe fn reset_tq_js_module_namespace(this: *mut Self, __p: *mut TqJSModuleNamespace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSModuleNamespace> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_module_namespace(tmp);
        }
    }
}

impl UniquePtrTqJSNumberFormat {
    #[inline]
    pub unsafe fn reset_tq_js_number_format(this: *mut Self, __p: *mut TqJSNumberFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSNumberFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_number_format(tmp);
        }
    }
}

impl UniquePtrTqJSObject {
    #[inline]
    pub unsafe fn reset_tq_js_object(this: *mut Self, __p: *mut TqJSObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSObject> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_object(tmp);
        }
    }
}

impl UniquePtrTqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn reset_tq_js_object_with_embedder_slots(this: *mut Self, __p: *mut TqJSObjectWithEmbedderSlots) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSObjectWithEmbedderSlots> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_object_with_embedder_slots(tmp);
        }
    }
}

impl UniquePtrTqJSPluralRules {
    #[inline]
    pub unsafe fn reset_tq_js_plural_rules(this: *mut Self, __p: *mut TqJSPluralRules) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSPluralRules> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_plural_rules(tmp);
        }
    }
}

impl UniquePtrTqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn reset_tq_js_primitive_wrapper(this: *mut Self, __p: *mut TqJSPrimitiveWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSPrimitiveWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_primitive_wrapper(tmp);
        }
    }
}

impl UniquePtrTqJSPromise {
    #[inline]
    pub unsafe fn reset_tq_js_promise(this: *mut Self, __p: *mut TqJSPromise) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSPromise> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_promise(tmp);
        }
    }
}

impl UniquePtrTqJSProxy {
    #[inline]
    pub unsafe fn reset_tq_js_proxy(this: *mut Self, __p: *mut TqJSProxy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSProxy> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_proxy(tmp);
        }
    }
}

impl UniquePtrTqJSRabGsabDataView {
    #[inline]
    pub unsafe fn reset_tq_js_rab_gsab_data_view(this: *mut Self, __p: *mut TqJSRabGsabDataView) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSRabGsabDataView> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_rab_gsab_data_view(tmp);
        }
    }
}

impl UniquePtrTqJSRawJson {
    #[inline]
    pub unsafe fn reset_tq_js_raw_json(this: *mut Self, __p: *mut TqJSRawJson) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSRawJson> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_raw_json(tmp);
        }
    }
}

impl UniquePtrTqJSReceiver {
    #[inline]
    pub unsafe fn reset_tq_js_receiver(this: *mut Self, __p: *mut TqJSReceiver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSReceiver> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_receiver(tmp);
        }
    }
}

impl UniquePtrTqJSRegExp {
    #[inline]
    pub unsafe fn reset_tq_js_regexp(this: *mut Self, __p: *mut TqJSRegExp) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSRegExp> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_regexp(tmp);
        }
    }
}

impl UniquePtrTqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn reset_tq_js_regexp_string_iterator(this: *mut Self, __p: *mut TqJSRegExpStringIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSRegExpStringIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_regexp_string_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn reset_tq_js_relative_time_format(this: *mut Self, __p: *mut TqJSRelativeTimeFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSRelativeTimeFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_relative_time_format(tmp);
        }
    }
}

impl UniquePtrTqJSSegmentIterator {
    #[inline]
    pub unsafe fn reset_tq_js_segment_iterator(this: *mut Self, __p: *mut TqJSSegmentIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSegmentIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_segment_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSSegmenter {
    #[inline]
    pub unsafe fn reset_tq_js_segmenter(this: *mut Self, __p: *mut TqJSSegmenter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSegmenter> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_segmenter(tmp);
        }
    }
}

impl UniquePtrTqJSSegments {
    #[inline]
    pub unsafe fn reset_tq_js_segments(this: *mut Self, __p: *mut TqJSSegments) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSegments> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_segments(tmp);
        }
    }
}

impl UniquePtrTqJSSet {
    #[inline]
    pub unsafe fn reset_tq_js_set(this: *mut Self, __p: *mut TqJSSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSet> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_set(tmp);
        }
    }
}

impl UniquePtrTqJSSetIterator {
    #[inline]
    pub unsafe fn reset_tq_js_set_iterator(this: *mut Self, __p: *mut TqJSSetIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSetIterator> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_set_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSShadowRealm {
    #[inline]
    pub unsafe fn reset_tq_js_shadow_realm(this: *mut Self, __p: *mut TqJSShadowRealm) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSShadowRealm> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_shadow_realm(tmp);
        }
    }
}

impl UniquePtrTqJSSpecialObject {
    #[inline]
    pub unsafe fn reset_tq_js_special_object(this: *mut Self, __p: *mut TqJSSpecialObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSpecialObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_special_object(tmp);
        }
    }
}

impl UniquePtrTqJSStringIterator {
    #[inline]
    pub unsafe fn reset_tq_js_string_iterator(this: *mut Self, __p: *mut TqJSStringIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSStringIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_string_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn reset_tq_js_sync_disposable_stack(this: *mut Self, __p: *mut TqJSSyncDisposableStack) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSSyncDisposableStack> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_sync_disposable_stack(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalDuration {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_duration(this: *mut Self, __p: *mut TqJSTemporalDuration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalDuration> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_duration(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalInstant {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_instant(this: *mut Self, __p: *mut TqJSTemporalInstant) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalInstant> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_instant(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_plain_date(this: *mut Self, __p: *mut TqJSTemporalPlainDate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalPlainDate> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_plain_date(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_plain_date_time(this: *mut Self, __p: *mut TqJSTemporalPlainDateTime) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalPlainDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_plain_date_time(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_plain_month_day(this: *mut Self, __p: *mut TqJSTemporalPlainMonthDay) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalPlainMonthDay> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_plain_month_day(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_plain_time(this: *mut Self, __p: *mut TqJSTemporalPlainTime) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalPlainTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_plain_time(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_plain_year_month(this: *mut Self, __p: *mut TqJSTemporalPlainYearMonth) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalPlainYearMonth> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_plain_year_month(tmp);
        }
    }
}

impl UniquePtrTqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn reset_tq_js_temporal_zoned_date_time(this: *mut Self, __p: *mut TqJSTemporalZonedDateTime) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTemporalZonedDateTime> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_temporal_zoned_date_time(tmp);
        }
    }
}

impl UniquePtrTqJSTypedArray {
    #[inline]
    pub unsafe fn reset_tq_js_typed_array(this: *mut Self, __p: *mut TqJSTypedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSTypedArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_typed_array(tmp);
        }
    }
}

impl UniquePtrTqJSV8BreakIterator {
    #[inline]
    pub unsafe fn reset_tq_jsv8_break_iterator(this: *mut Self, __p: *mut TqJSV8BreakIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSV8BreakIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_jsv8_break_iterator(tmp);
        }
    }
}

impl UniquePtrTqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn reset_tq_js_valid_iterator_wrapper(this: *mut Self, __p: *mut TqJSValidIteratorWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSValidIteratorWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_valid_iterator_wrapper(tmp);
        }
    }
}

impl UniquePtrTqJSWeakCollection {
    #[inline]
    pub unsafe fn reset_tq_js_weak_collection(this: *mut Self, __p: *mut TqJSWeakCollection) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSWeakCollection> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_weak_collection(tmp);
        }
    }
}

impl UniquePtrTqJSWeakMap {
    #[inline]
    pub unsafe fn reset_tq_js_weak_map(this: *mut Self, __p: *mut TqJSWeakMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSWeakMap> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_weak_map(tmp);
        }
    }
}

impl UniquePtrTqJSWeakRef {
    #[inline]
    pub unsafe fn reset_tq_js_weak_ref(this: *mut Self, __p: *mut TqJSWeakRef) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSWeakRef> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_weak_ref(tmp);
        }
    }
}

impl UniquePtrTqJSWeakSet {
    #[inline]
    pub unsafe fn reset_tq_js_weak_set(this: *mut Self, __p: *mut TqJSWeakSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSWeakSet> { _empty: 0, _of: std::marker::PhantomData }.call_tq_js_weak_set(tmp);
        }
    }
}

impl UniquePtrTqJSWrappedFunction {
    #[inline]
    pub unsafe fn reset_tq_js_wrapped_function(this: *mut Self, __p: *mut TqJSWrappedFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqJSWrappedFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_js_wrapped_function(tmp);
        }
    }
}

impl UniquePtrTqMap {
    #[inline]
    pub unsafe fn reset_tq_map(this: *mut Self, __p: *mut TqMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqMap> { _empty: 0, _of: std::marker::PhantomData }.call_tq_map(tmp);
        }
    }
}

impl UniquePtrTqMegaDomHandler {
    #[inline]
    pub unsafe fn reset_tq_mega_dom_handler(this: *mut Self, __p: *mut TqMegaDomHandler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqMegaDomHandler> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_mega_dom_handler(tmp);
        }
    }
}

impl UniquePtrTqMicrotask {
    #[inline]
    pub unsafe fn reset_tq_microtask(this: *mut Self, __p: *mut TqMicrotask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqMicrotask> { _empty: 0, _of: std::marker::PhantomData }.call_tq_microtask(tmp);
        }
    }
}

impl UniquePtrTqModule {
    #[inline]
    pub unsafe fn reset_tq_module(this: *mut Self, __p: *mut TqModule) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqModule> { _empty: 0, _of: std::marker::PhantomData }.call_tq_module(tmp);
        }
    }
}

impl UniquePtrTqModuleRequest {
    #[inline]
    pub unsafe fn reset_tq_module_request(this: *mut Self, __p: *mut TqModuleRequest) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqModuleRequest> { _empty: 0, _of: std::marker::PhantomData }.call_tq_module_request(tmp);
        }
    }
}

impl UniquePtrTqName {
    #[inline]
    pub unsafe fn reset_tq_name(this: *mut Self, __p: *mut TqName) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqName> { _empty: 0, _of: std::marker::PhantomData }.call_tq_name(tmp);
        }
    }
}

impl UniquePtrTqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn reset_tq_object_boilerplate_description(this: *mut Self, __p: *mut TqObjectBoilerplateDescription) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqObjectBoilerplateDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_object_boilerplate_description(tmp);
        }
    }
}

impl UniquePtrTqObjectTemplateInfo {
    #[inline]
    pub unsafe fn reset_tq_object_template_info(this: *mut Self, __p: *mut TqObjectTemplateInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqObjectTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_object_template_info(tmp);
        }
    }
}

impl UniquePtrTqOddball {
    #[inline]
    pub unsafe fn reset_tq_oddball(this: *mut Self, __p: *mut TqOddball) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqOddball> { _empty: 0, _of: std::marker::PhantomData }.call_tq_oddball(tmp);
        }
    }
}

impl UniquePtrTqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn reset_tq_on_heap_basic_block_profiler_data(
        this: *mut Self,
        __p: *mut TqOnHeapBasicBlockProfilerData,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqOnHeapBasicBlockProfilerData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_on_heap_basic_block_profiler_data(tmp);
        }
    }
}

impl UniquePtrTqPreparseData {
    #[inline]
    pub unsafe fn reset_tq_preparse_data(this: *mut Self, __p: *mut TqPreparseData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPreparseData> { _empty: 0, _of: std::marker::PhantomData }.call_tq_preparse_data(tmp);
        }
    }
}

impl UniquePtrTqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn reset_tq_primitive_heap_object(this: *mut Self, __p: *mut TqPrimitiveHeapObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPrimitiveHeapObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_primitive_heap_object(tmp);
        }
    }
}

impl UniquePtrTqPromiseCapability {
    #[inline]
    pub unsafe fn reset_tq_promise_capability(this: *mut Self, __p: *mut TqPromiseCapability) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPromiseCapability> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_promise_capability(tmp);
        }
    }
}

impl UniquePtrTqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn reset_tq_promise_fulfill_reaction_job_task(
        this: *mut Self,
        __p: *mut TqPromiseFulfillReactionJobTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPromiseFulfillReactionJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_promise_fulfill_reaction_job_task(tmp);
        }
    }
}

impl UniquePtrTqPromiseReaction {
    #[inline]
    pub unsafe fn reset_tq_promise_reaction(this: *mut Self, __p: *mut TqPromiseReaction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPromiseReaction> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_promise_reaction(tmp);
        }
    }
}

impl UniquePtrTqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn reset_tq_promise_reaction_job_task(this: *mut Self, __p: *mut TqPromiseReactionJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPromiseReactionJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_promise_reaction_job_task(tmp);
        }
    }
}

impl UniquePtrTqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn reset_tq_promise_reject_reaction_job_task(this: *mut Self, __p: *mut TqPromiseRejectReactionJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPromiseRejectReactionJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_promise_reject_reaction_job_task(tmp);
        }
    }
}

impl UniquePtrTqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn reset_tq_promise_resolve_thenable_job_task(
        this: *mut Self,
        __p: *mut TqPromiseResolveThenableJobTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPromiseResolveThenableJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_promise_resolve_thenable_job_task(tmp);
        }
    }
}

impl UniquePtrTqPropertyArray {
    #[inline]
    pub unsafe fn reset_tq_property_array(this: *mut Self, __p: *mut TqPropertyArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPropertyArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_property_array(tmp);
        }
    }
}

impl UniquePtrTqPropertyCell {
    #[inline]
    pub unsafe fn reset_tq_property_cell(this: *mut Self, __p: *mut TqPropertyCell) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPropertyCell> { _empty: 0, _of: std::marker::PhantomData }.call_tq_property_cell(tmp);
        }
    }
}

impl UniquePtrTqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn reset_tq_property_descriptor_object(this: *mut Self, __p: *mut TqPropertyDescriptorObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPropertyDescriptorObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_property_descriptor_object(tmp);
        }
    }
}

impl UniquePtrTqProtectedFixedArray {
    #[inline]
    pub unsafe fn reset_tq_protected_fixed_array(this: *mut Self, __p: *mut TqProtectedFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqProtectedFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_protected_fixed_array(tmp);
        }
    }
}

impl UniquePtrTqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn reset_tq_protected_weak_fixed_array(this: *mut Self, __p: *mut TqProtectedWeakFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqProtectedWeakFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_protected_weak_fixed_array(tmp);
        }
    }
}

impl UniquePtrTqPrototypeInfo {
    #[inline]
    pub unsafe fn reset_tq_prototype_info(this: *mut Self, __p: *mut TqPrototypeInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPrototypeInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_prototype_info(tmp);
        }
    }
}

impl UniquePtrTqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn reset_tq_prototype_shared_closure_info(this: *mut Self, __p: *mut TqPrototypeSharedClosureInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqPrototypeSharedClosureInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_prototype_shared_closure_info(tmp);
        }
    }
}

impl UniquePtrTqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn reset_tq_regexp_boilerplate_description(this: *mut Self, __p: *mut TqRegExpBoilerplateDescription) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqRegExpBoilerplateDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_regexp_boilerplate_description(tmp);
        }
    }
}

impl UniquePtrTqRegExpData {
    #[inline]
    pub unsafe fn reset_tq_regexp_data(this: *mut Self, __p: *mut TqRegExpData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqRegExpData> { _empty: 0, _of: std::marker::PhantomData }.call_tq_regexp_data(tmp);
        }
    }
}

impl UniquePtrTqRegExpDataWrapper {
    #[inline]
    pub unsafe fn reset_tq_regexp_data_wrapper(this: *mut Self, __p: *mut TqRegExpDataWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqRegExpDataWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_regexp_data_wrapper(tmp);
        }
    }
}

impl UniquePtrTqRegExpMatchInfo {
    #[inline]
    pub unsafe fn reset_tq_regexp_match_info(this: *mut Self, __p: *mut TqRegExpMatchInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqRegExpMatchInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_regexp_match_info(tmp);
        }
    }
}

impl UniquePtrTqScopeInfo {
    #[inline]
    pub unsafe fn reset_tq_scope_info(this: *mut Self, __p: *mut TqScopeInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqScopeInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_scope_info(tmp);
        }
    }
}

impl UniquePtrTqScript {
    #[inline]
    pub unsafe fn reset_tq_script(this: *mut Self, __p: *mut TqScript) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqScript> { _empty: 0, _of: std::marker::PhantomData }.call_tq_script(tmp);
        }
    }
}

impl UniquePtrTqScriptContextTable {
    #[inline]
    pub unsafe fn reset_tq_script_context_table(this: *mut Self, __p: *mut TqScriptContextTable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqScriptContextTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_script_context_table(tmp);
        }
    }
}

impl UniquePtrTqScriptOrModule {
    #[inline]
    pub unsafe fn reset_tq_script_or_module(this: *mut Self, __p: *mut TqScriptOrModule) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqScriptOrModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_script_or_module(tmp);
        }
    }
}

impl UniquePtrTqSeqOneByteString {
    #[inline]
    pub unsafe fn reset_tq_seq_one_byte_string(this: *mut Self, __p: *mut TqSeqOneByteString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSeqOneByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_seq_one_byte_string(tmp);
        }
    }
}

impl UniquePtrTqSeqTwoByteString {
    #[inline]
    pub unsafe fn reset_tq_seq_two_byte_string(this: *mut Self, __p: *mut TqSeqTwoByteString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSeqTwoByteString> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_seq_two_byte_string(tmp);
        }
    }
}

impl UniquePtrTqSharedFunctionInfo {
    #[inline]
    pub unsafe fn reset_tq_shared_function_info(this: *mut Self, __p: *mut TqSharedFunctionInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSharedFunctionInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_shared_function_info(tmp);
        }
    }
}

impl UniquePtrTqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn reset_tq_shared_function_info_wrapper(this: *mut Self, __p: *mut TqSharedFunctionInfoWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSharedFunctionInfoWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_shared_function_info_wrapper(tmp);
        }
    }
}

impl UniquePtrTqSlicedString {
    #[inline]
    pub unsafe fn reset_tq_sliced_string(this: *mut Self, __p: *mut TqSlicedString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSlicedString> { _empty: 0, _of: std::marker::PhantomData }.call_tq_sliced_string(tmp);
        }
    }
}

impl UniquePtrTqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn reset_tq_sloppy_arguments_elements(this: *mut Self, __p: *mut TqSloppyArgumentsElements) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSloppyArgumentsElements> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_sloppy_arguments_elements(tmp);
        }
    }
}

impl UniquePtrTqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn reset_tq_small_ordered_hash_map(this: *mut Self, __p: *mut TqSmallOrderedHashMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSmallOrderedHashMap> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_small_ordered_hash_map(tmp);
        }
    }
}

impl UniquePtrTqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn reset_tq_small_ordered_hash_set(this: *mut Self, __p: *mut TqSmallOrderedHashSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSmallOrderedHashSet> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_small_ordered_hash_set(tmp);
        }
    }
}

impl UniquePtrTqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn reset_tq_small_ordered_hash_table(this: *mut Self, __p: *mut TqSmallOrderedHashTable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSmallOrderedHashTable> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_small_ordered_hash_table(tmp);
        }
    }
}

impl UniquePtrTqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn reset_tq_small_ordered_name_dictionary(this: *mut Self, __p: *mut TqSmallOrderedNameDictionary) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSmallOrderedNameDictionary> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_small_ordered_name_dictionary(tmp);
        }
    }
}

impl UniquePtrTqSortState {
    #[inline]
    pub unsafe fn reset_tq_sort_state(this: *mut Self, __p: *mut TqSortState) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSortState> { _empty: 0, _of: std::marker::PhantomData }.call_tq_sort_state(tmp);
        }
    }
}

impl UniquePtrTqSourceTextModule {
    #[inline]
    pub unsafe fn reset_tq_source_text_module(this: *mut Self, __p: *mut TqSourceTextModule) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSourceTextModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_source_text_module(tmp);
        }
    }
}

impl UniquePtrTqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn reset_tq_source_text_module_info_entry(this: *mut Self, __p: *mut TqSourceTextModuleInfoEntry) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSourceTextModuleInfoEntry> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_source_text_module_info_entry(tmp);
        }
    }
}

impl UniquePtrTqStackFrameInfo {
    #[inline]
    pub unsafe fn reset_tq_stack_frame_info(this: *mut Self, __p: *mut TqStackFrameInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqStackFrameInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_stack_frame_info(tmp);
        }
    }
}

impl UniquePtrTqStackTraceInfo {
    #[inline]
    pub unsafe fn reset_tq_stack_trace_info(this: *mut Self, __p: *mut TqStackTraceInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqStackTraceInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_stack_trace_info(tmp);
        }
    }
}

impl UniquePtrTqString {
    #[inline]
    pub unsafe fn reset_tq_string(this: *mut Self, __p: *mut TqString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqString> { _empty: 0, _of: std::marker::PhantomData }.call_tq_string(tmp);
        }
    }
}

impl UniquePtrTqStruct {
    #[inline]
    pub unsafe fn reset_tq_struct(this: *mut Self, __p: *mut TqStruct) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqStruct> { _empty: 0, _of: std::marker::PhantomData }.call_tq_struct(tmp);
        }
    }
}

impl UniquePtrTqSwissNameDictionary {
    #[inline]
    pub unsafe fn reset_tq_swiss_name_dictionary(this: *mut Self, __p: *mut TqSwissNameDictionary) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSwissNameDictionary> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_swiss_name_dictionary(tmp);
        }
    }
}

impl UniquePtrTqSymbol {
    #[inline]
    pub unsafe fn reset_tq_symbol(this: *mut Self, __p: *mut TqSymbol) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSymbol> { _empty: 0, _of: std::marker::PhantomData }.call_tq_symbol(tmp);
        }
    }
}

impl UniquePtrTqSyntheticModule {
    #[inline]
    pub unsafe fn reset_tq_synthetic_module(this: *mut Self, __p: *mut TqSyntheticModule) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqSyntheticModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_synthetic_module(tmp);
        }
    }
}

impl UniquePtrTqTemplateInfo {
    #[inline]
    pub unsafe fn reset_tq_template_info(this: *mut Self, __p: *mut TqTemplateInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTemplateInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_template_info(tmp);
        }
    }
}

impl UniquePtrTqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn reset_tq_template_info_with_properties(this: *mut Self, __p: *mut TqTemplateInfoWithProperties) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTemplateInfoWithProperties> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_template_info_with_properties(tmp);
        }
    }
}

impl UniquePtrTqTemplateObjectDescription {
    #[inline]
    pub unsafe fn reset_tq_template_object_description(this: *mut Self, __p: *mut TqTemplateObjectDescription) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTemplateObjectDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_template_object_description(tmp);
        }
    }
}

impl UniquePtrTqThinString {
    #[inline]
    pub unsafe fn reset_tq_thin_string(this: *mut Self, __p: *mut TqThinString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqThinString> { _empty: 0, _of: std::marker::PhantomData }.call_tq_thin_string(tmp);
        }
    }
}

impl UniquePtrTqTrustedByteArray {
    #[inline]
    pub unsafe fn reset_tq_trusted_byte_array(this: *mut Self, __p: *mut TqTrustedByteArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTrustedByteArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_trusted_byte_array(tmp);
        }
    }
}

impl UniquePtrTqTrustedFixedArray {
    #[inline]
    pub unsafe fn reset_tq_trusted_fixed_array(this: *mut Self, __p: *mut TqTrustedFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTrustedFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_trusted_fixed_array(tmp);
        }
    }
}

impl UniquePtrTqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn reset_tq_trusted_fixed_array_base(this: *mut Self, __p: *mut TqTrustedFixedArrayBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTrustedFixedArrayBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_trusted_fixed_array_base(tmp);
        }
    }
}

impl UniquePtrTqTrustedForeign {
    #[inline]
    pub unsafe fn reset_tq_trusted_foreign(this: *mut Self, __p: *mut TqTrustedForeign) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTrustedForeign> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_trusted_foreign(tmp);
        }
    }
}

impl UniquePtrTqTrustedObject {
    #[inline]
    pub unsafe fn reset_tq_trusted_object(this: *mut Self, __p: *mut TqTrustedObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTrustedObject> { _empty: 0, _of: std::marker::PhantomData }.call_tq_trusted_object(tmp);
        }
    }
}

impl UniquePtrTqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn reset_tq_trusted_weak_fixed_array(this: *mut Self, __p: *mut TqTrustedWeakFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTrustedWeakFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_trusted_weak_fixed_array(tmp);
        }
    }
}

impl UniquePtrTqTurbofanBitsetType {
    #[inline]
    pub unsafe fn reset_tq_turbofan_bitset_type(this: *mut Self, __p: *mut TqTurbofanBitsetType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurbofanBitsetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turbofan_bitset_type(tmp);
        }
    }
}

impl UniquePtrTqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn reset_tq_turbofan_heap_constant_type(this: *mut Self, __p: *mut TqTurbofanHeapConstantType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurbofanHeapConstantType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turbofan_heap_constant_type(tmp);
        }
    }
}

impl UniquePtrTqTurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn reset_tq_turbofan_other_number_constant_type(
        this: *mut Self,
        __p: *mut TqTurbofanOtherNumberConstantType,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurbofanOtherNumberConstantType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turbofan_other_number_constant_type(tmp);
        }
    }
}

impl UniquePtrTqTurbofanRangeType {
    #[inline]
    pub unsafe fn reset_tq_turbofan_range_type(this: *mut Self, __p: *mut TqTurbofanRangeType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurbofanRangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turbofan_range_type(tmp);
        }
    }
}

impl UniquePtrTqTurbofanType {
    #[inline]
    pub unsafe fn reset_tq_turbofan_type(this: *mut Self, __p: *mut TqTurbofanType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurbofanType> { _empty: 0, _of: std::marker::PhantomData }.call_tq_turbofan_type(tmp);
        }
    }
}

impl UniquePtrTqTurbofanUnionType {
    #[inline]
    pub unsafe fn reset_tq_turbofan_union_type(this: *mut Self, __p: *mut TqTurbofanUnionType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurbofanUnionType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turbofan_union_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_float64_range_type(this: *mut Self, __p: *mut TqTurboshaftFloat64RangeType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftFloat64RangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_float64_range_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_float64_set_type(this: *mut Self, __p: *mut TqTurboshaftFloat64SetType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftFloat64SetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_float64_set_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_float64_type(this: *mut Self, __p: *mut TqTurboshaftFloat64Type) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftFloat64Type> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_float64_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_type(this: *mut Self, __p: *mut TqTurboshaftType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_word32_range_type(this: *mut Self, __p: *mut TqTurboshaftWord32RangeType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftWord32RangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_word32_range_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_word32_set_type(this: *mut Self, __p: *mut TqTurboshaftWord32SetType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftWord32SetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_word32_set_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_word32_type(this: *mut Self, __p: *mut TqTurboshaftWord32Type) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftWord32Type> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_word32_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_word64_range_type(this: *mut Self, __p: *mut TqTurboshaftWord64RangeType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftWord64RangeType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_word64_range_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_word64_set_type(this: *mut Self, __p: *mut TqTurboshaftWord64SetType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftWord64SetType> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_word64_set_type(tmp);
        }
    }
}

impl UniquePtrTqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn reset_tq_turboshaft_word64_type(this: *mut Self, __p: *mut TqTurboshaftWord64Type) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqTurboshaftWord64Type> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_turboshaft_word64_type(tmp);
        }
    }
}

impl UniquePtrTqUncompiledData {
    #[inline]
    pub unsafe fn reset_tq_uncompiled_data(this: *mut Self, __p: *mut TqUncompiledData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqUncompiledData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_uncompiled_data(tmp);
        }
    }
}

impl UniquePtrTqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn reset_tq_uncompiled_data_with_preparse_data(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithPreparseData,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqUncompiledDataWithPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_uncompiled_data_with_preparse_data(tmp);
        }
    }
}

impl UniquePtrTqUncompiledDataWithPreparseDataAndJob {
    #[inline]
    pub unsafe fn reset_tq_uncompiled_data_with_preparse_data_and_job(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithPreparseDataAndJob,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqUncompiledDataWithPreparseDataAndJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_uncompiled_data_with_preparse_data_and_job(tmp);
        }
    }
}

impl UniquePtrTqUncompiledDataWithoutPreparseData {
    #[inline]
    pub unsafe fn reset_tq_uncompiled_data_without_preparse_data(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithoutPreparseData,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqUncompiledDataWithoutPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_uncompiled_data_without_preparse_data(tmp);
        }
    }
}

impl UniquePtrTqUncompiledDataWithoutPreparseDataWithJob {
    #[inline]
    pub unsafe fn reset_tq_uncompiled_data_without_preparse_data_with_job(
        this: *mut Self,
        __p: *mut TqUncompiledDataWithoutPreparseDataWithJob,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqUncompiledDataWithoutPreparseDataWithJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_uncompiled_data_without_preparse_data_with_job(tmp);
        }
    }
}

impl UniquePtrTqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn reset_tq_uninitialized_heap_number(this: *mut Self, __p: *mut TqUninitializedHeapNumber) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqUninitializedHeapNumber> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_uninitialized_heap_number(tmp);
        }
    }
}

impl UniquePtrTqWasmArray {
    #[inline]
    pub unsafe fn reset_tq_wasm_array(this: *mut Self, __p: *mut TqWasmArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmArray> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_array(tmp);
        }
    }
}

impl UniquePtrTqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn reset_tq_wasm_capi_function_data(this: *mut Self, __p: *mut TqWasmCapiFunctionData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmCapiFunctionData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_capi_function_data(tmp);
        }
    }
}

impl UniquePtrTqWasmContinuationObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_continuation_object(this: *mut Self, __p: *mut TqWasmContinuationObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmContinuationObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_continuation_object(tmp);
        }
    }
}

impl UniquePtrTqWasmCustomMap {
    #[inline]
    pub unsafe fn reset_tq_wasm_custom_map(this: *mut Self, __p: *mut TqWasmCustomMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmCustomMap> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_custom_map(tmp);
        }
    }
}

impl UniquePtrTqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn reset_tq_wasm_custom_map_wrapper(this: *mut Self, __p: *mut TqWasmCustomMapWrapper) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmCustomMapWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_custom_map_wrapper(tmp);
        }
    }
}

impl UniquePtrTqWasmExceptionTag {
    #[inline]
    pub unsafe fn reset_tq_wasm_exception_tag(this: *mut Self, __p: *mut TqWasmExceptionTag) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmExceptionTag> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_exception_tag(tmp);
        }
    }
}

impl UniquePtrTqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn reset_tq_wasm_exported_function_data(this: *mut Self, __p: *mut TqWasmExportedFunctionData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmExportedFunctionData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_exported_function_data(tmp);
        }
    }
}

impl UniquePtrTqWasmFastApiCallData {
    #[inline]
    pub unsafe fn reset_tq_wasm_fast_api_call_data(this: *mut Self, __p: *mut TqWasmFastApiCallData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmFastApiCallData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_fast_api_call_data(tmp);
        }
    }
}

impl UniquePtrTqWasmFuncRef {
    #[inline]
    pub unsafe fn reset_tq_wasm_func_ref(this: *mut Self, __p: *mut TqWasmFuncRef) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmFuncRef> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_func_ref(tmp);
        }
    }
}

impl UniquePtrTqWasmFunctionData {
    #[inline]
    pub unsafe fn reset_tq_wasm_function_data(this: *mut Self, __p: *mut TqWasmFunctionData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmFunctionData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_function_data(tmp);
        }
    }
}

impl UniquePtrTqWasmGlobalObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_global_object(this: *mut Self, __p: *mut TqWasmGlobalObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmGlobalObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_global_object(tmp);
        }
    }
}

impl UniquePtrTqWasmImportData {
    #[inline]
    pub unsafe fn reset_tq_wasm_import_data(this: *mut Self, __p: *mut TqWasmImportData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmImportData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_import_data(tmp);
        }
    }
}

impl UniquePtrTqWasmInstanceObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_instance_object(this: *mut Self, __p: *mut TqWasmInstanceObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmInstanceObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_instance_object(tmp);
        }
    }
}

impl UniquePtrTqWasmInternalFunction {
    #[inline]
    pub unsafe fn reset_tq_wasm_internal_function(this: *mut Self, __p: *mut TqWasmInternalFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmInternalFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_internal_function(tmp);
        }
    }
}

impl UniquePtrTqWasmMemoryObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_memory_object(this: *mut Self, __p: *mut TqWasmMemoryObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmMemoryObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_memory_object(tmp);
        }
    }
}

impl UniquePtrTqWasmModuleObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_module_object(this: *mut Self, __p: *mut TqWasmModuleObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmModuleObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_module_object(tmp);
        }
    }
}

impl UniquePtrTqWasmObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_object(this: *mut Self, __p: *mut TqWasmObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmObject> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_object(tmp);
        }
    }
}

impl UniquePtrTqWasmResumeData {
    #[inline]
    pub unsafe fn reset_tq_wasm_resume_data(this: *mut Self, __p: *mut TqWasmResumeData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmResumeData> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_resume_data(tmp);
        }
    }
}

impl UniquePtrTqWasmStackObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_stack_object(this: *mut Self, __p: *mut TqWasmStackObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmStackObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_stack_object(tmp);
        }
    }
}

impl UniquePtrTqWasmStringViewIter {
    #[inline]
    pub unsafe fn reset_tq_wasm_string_view_iter(this: *mut Self, __p: *mut TqWasmStringViewIter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmStringViewIter> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_string_view_iter(tmp);
        }
    }
}

impl UniquePtrTqWasmStruct {
    #[inline]
    pub unsafe fn reset_tq_wasm_struct(this: *mut Self, __p: *mut TqWasmStruct) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmStruct> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_struct(tmp);
        }
    }
}

impl UniquePtrTqWasmSuspenderObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_suspender_object(this: *mut Self, __p: *mut TqWasmSuspenderObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmSuspenderObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_suspender_object(tmp);
        }
    }
}

impl UniquePtrTqWasmSuspendingObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_suspending_object(this: *mut Self, __p: *mut TqWasmSuspendingObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmSuspendingObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_suspending_object(tmp);
        }
    }
}

impl UniquePtrTqWasmTableObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_table_object(this: *mut Self, __p: *mut TqWasmTableObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmTableObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_wasm_table_object(tmp);
        }
    }
}

impl UniquePtrTqWasmTagObject {
    #[inline]
    pub unsafe fn reset_tq_wasm_tag_object(this: *mut Self, __p: *mut TqWasmTagObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmTagObject> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_tag_object(tmp);
        }
    }
}

impl UniquePtrTqWasmTypeInfo {
    #[inline]
    pub unsafe fn reset_tq_wasm_type_info(this: *mut Self, __p: *mut TqWasmTypeInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWasmTypeInfo> { _empty: 0, _of: std::marker::PhantomData }.call_tq_wasm_type_info(tmp);
        }
    }
}

impl UniquePtrTqWeakArrayList {
    #[inline]
    pub unsafe fn reset_tq_weak_array_list(this: *mut Self, __p: *mut TqWeakArrayList) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWeakArrayList> { _empty: 0, _of: std::marker::PhantomData }.call_tq_weak_array_list(tmp);
        }
    }
}

impl UniquePtrTqWeakCell {
    #[inline]
    pub unsafe fn reset_tq_weak_cell(this: *mut Self, __p: *mut TqWeakCell) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWeakCell> { _empty: 0, _of: std::marker::PhantomData }.call_tq_weak_cell(tmp);
        }
    }
}

impl UniquePtrTqWeakFixedArray {
    #[inline]
    pub unsafe fn reset_tq_weak_fixed_array(this: *mut Self, __p: *mut TqWeakFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWeakFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_weak_fixed_array(tmp);
        }
    }
}

impl UniquePtrTqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn reset_tq_weak_homomorphic_fixed_array(this: *mut Self, __p: *mut TqWeakHomomorphicFixedArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TqWeakHomomorphicFixedArray> { _empty: 0, _of: std::marker::PhantomData }
                .call_tq_weak_homomorphic_fixed_array(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrObjectPropertiesResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectPropertiesResult) {
        UniquePtrObjectPropertiesResult::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectProperty) { UniquePtrObjectProperty::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrStackFrameResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStackFrameResult) { UniquePtrStackFrameResult::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrStructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStructProperty) { UniquePtrStructProperty::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrTqAccessCheckInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqAccessCheckInfo) { UniquePtrTqAccessCheckInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqAccessorInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqAccessorInfo) { UniquePtrTqAccessorInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqAliasedArgumentsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqAliasedArgumentsEntry) {
        UniquePtrTqAliasedArgumentsEntry::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqArrayBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqArrayBoilerplateDescription) {
        UniquePtrTqArrayBoilerplateDescription::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqArrayList) { UniquePtrTqArrayList::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqAsyncGeneratorRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqAsyncGeneratorRequest) {
        UniquePtrTqAsyncGeneratorRequest::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqAsyncResumeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqAsyncResumeTask) { UniquePtrTqAsyncResumeTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqAtomRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqAtomRegExpData) { UniquePtrTqAtomRegExpData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqBreakPoint) { UniquePtrTqBreakPoint::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqBreakPointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqBreakPointInfo) { UniquePtrTqBreakPointInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqByteArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqByteArray) { UniquePtrTqByteArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqBytecodeArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqBytecodeArray) { UniquePtrTqBytecodeArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqBytecodeWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqBytecodeWrapper) { UniquePtrTqBytecodeWrapper::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqCallSiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCallSiteInfo) { UniquePtrTqCallSiteInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqCallableTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCallableTask) { UniquePtrTqCallableTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqCallbackTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCallbackTask) { UniquePtrTqCallbackTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCell) { UniquePtrTqCell::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqClassBoilerplate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqClassBoilerplate) {
        UniquePtrTqClassBoilerplate::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqClosureFeedbackCellArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqClosureFeedbackCellArray) {
        UniquePtrTqClosureFeedbackCellArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqConsString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqConsString) { UniquePtrTqConsString::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqContext) { UniquePtrTqContext::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqContextCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqContextCell) { UniquePtrTqContextCell::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqCoverageInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCoverageInfo) { UniquePtrTqCoverageInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqCppGCManagedBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCppGCManagedBase) {
        UniquePtrTqCppGCManagedBase::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqCppHeapExternalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqCppHeapExternalObject) {
        UniquePtrTqCppHeapExternalObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqDataHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqDataHandler) { UniquePtrTqDataHandler::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqDebugInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqDebugInfo) { UniquePtrTqDebugInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqDebugScriptScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqDebugScriptScopeInfo) {
        UniquePtrTqDebugScriptScopeInfo::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqDescriptorArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqDescriptorArray) { UniquePtrTqDescriptorArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqDictionaryTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqDictionaryTemplateInfo) {
        UniquePtrTqDictionaryTemplateInfo::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqEmbedderDataArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqEmbedderDataArray) {
        UniquePtrTqEmbedderDataArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqEnumCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqEnumCache) { UniquePtrTqEnumCache::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqErrorStackData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqErrorStackData) { UniquePtrTqErrorStackData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqExposedTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqExposedTrustedObject) {
        UniquePtrTqExposedTrustedObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqExternalOneByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqExternalOneByteString) {
        UniquePtrTqExternalOneByteString::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqExternalTwoByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqExternalTwoByteString) {
        UniquePtrTqExternalTwoByteString::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqFeedbackCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFeedbackCell) { UniquePtrTqFeedbackCell::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqFeedbackMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFeedbackMetadata) {
        UniquePtrTqFeedbackMetadata::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqFeedbackVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFeedbackVector) { UniquePtrTqFeedbackVector::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFixedArray) { UniquePtrTqFixedArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqFixedArrayBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFixedArrayBase) { UniquePtrTqFixedArrayBase::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqFixedDoubleArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFixedDoubleArray) {
        UniquePtrTqFixedDoubleArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqForInEnumeratorHolder {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqForInEnumeratorHolder) {
        UniquePtrTqForInEnumeratorHolder::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqForeign {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqForeign) { UniquePtrTqForeign::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqFunctionTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFunctionTemplateInfo) {
        UniquePtrTqFunctionTemplateInfo::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqFunctionTemplateRareData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqFunctionTemplateRareData) {
        UniquePtrTqFunctionTemplateRareData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqHeapNumber) { UniquePtrTqHeapNumber::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqHeapObject) { UniquePtrTqHeapObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqInterceptorInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqInterceptorInfo) { UniquePtrTqInterceptorInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqInterpreterData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqInterpreterData) { UniquePtrTqInterpreterData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqIrRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqIrRegExpData) { UniquePtrTqIrRegExpData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSAPIObjectWithEmbedderSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSAPIObjectWithEmbedderSlots) {
        UniquePtrTqJSAPIObjectWithEmbedderSlots::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSArgumentsObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSArgumentsObject) {
        UniquePtrTqJSArgumentsObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSArray) { UniquePtrTqJSArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSArrayBuffer) { UniquePtrTqJSArrayBuffer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSArrayBufferView {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSArrayBufferView) {
        UniquePtrTqJSArrayBufferView::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSArrayIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSArrayIterator) { UniquePtrTqJSArrayIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSAsyncDisposableStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSAsyncDisposableStack) {
        UniquePtrTqJSAsyncDisposableStack::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSAsyncFromSyncIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSAsyncFromSyncIterator) {
        UniquePtrTqJSAsyncFromSyncIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSAsyncFunctionObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSAsyncFunctionObject) {
        UniquePtrTqJSAsyncFunctionObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSAsyncGeneratorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSAsyncGeneratorObject) {
        UniquePtrTqJSAsyncGeneratorObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSBoundFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSBoundFunction) { UniquePtrTqJSBoundFunction::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSCollator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSCollator) { UniquePtrTqJSCollator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSCollection) { UniquePtrTqJSCollection::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSCollectionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSCollectionIterator) {
        UniquePtrTqJSCollectionIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSCustomElementsObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSCustomElementsObject) {
        UniquePtrTqJSCustomElementsObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDataView) { UniquePtrTqJSDataView::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSDataViewOrRabGsabDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDataViewOrRabGsabDataView) {
        UniquePtrTqJSDataViewOrRabGsabDataView::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDate) { UniquePtrTqJSDate::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSDateTimeFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDateTimeFormat) {
        UniquePtrTqJSDateTimeFormat::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSDeferredModuleNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDeferredModuleNamespace) {
        UniquePtrTqJSDeferredModuleNamespace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSDetachedTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDetachedTypedArray) {
        UniquePtrTqJSDetachedTypedArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSDisplayNames {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDisplayNames) { UniquePtrTqJSDisplayNames::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSDisposableStackBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDisposableStackBase) {
        UniquePtrTqJSDisposableStackBase::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSDurationFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSDurationFormat) {
        UniquePtrTqJSDurationFormat::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSExternalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSExternalObject) {
        UniquePtrTqJSExternalObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSFinalizationRegistry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSFinalizationRegistry) {
        UniquePtrTqJSFinalizationRegistry::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSFunction) { UniquePtrTqJSFunction::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction) {
        UniquePtrTqJSFunctionOrBoundFunctionOrWrappedFunction::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSFunctionWithPrototype {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSFunctionWithPrototype) {
        UniquePtrTqJSFunctionWithPrototype::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSFunctionWithoutPrototype {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSFunctionWithoutPrototype) {
        UniquePtrTqJSFunctionWithoutPrototype::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSGeneratorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSGeneratorObject) {
        UniquePtrTqJSGeneratorObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSGlobalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSGlobalObject) { UniquePtrTqJSGlobalObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSGlobalProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSGlobalProxy) { UniquePtrTqJSGlobalProxy::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSIteratorConcatHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorConcatHelper) {
        UniquePtrTqJSIteratorConcatHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorDropHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorDropHelper) {
        UniquePtrTqJSIteratorDropHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorFilterHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorFilterHelper) {
        UniquePtrTqJSIteratorFilterHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorFlatMapHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorFlatMapHelper) {
        UniquePtrTqJSIteratorFlatMapHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorHelper) {
        UniquePtrTqJSIteratorHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorHelperSimple {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorHelperSimple) {
        UniquePtrTqJSIteratorHelperSimple::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorMapHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorMapHelper) {
        UniquePtrTqJSIteratorMapHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorTakeHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorTakeHelper) {
        UniquePtrTqJSIteratorTakeHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorZipHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorZipHelper) {
        UniquePtrTqJSIteratorZipHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSIteratorZipKeyedHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSIteratorZipKeyedHelper) {
        UniquePtrTqJSIteratorZipKeyedHelper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSListFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSListFormat) { UniquePtrTqJSListFormat::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSLocale) { UniquePtrTqJSLocale::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSMap) { UniquePtrTqJSMap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSMapIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSMapIterator) { UniquePtrTqJSMapIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSMessageObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSMessageObject) { UniquePtrTqJSMessageObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSModuleNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSModuleNamespace) {
        UniquePtrTqJSModuleNamespace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSNumberFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSNumberFormat) { UniquePtrTqJSNumberFormat::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSObject) { UniquePtrTqJSObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSObjectWithEmbedderSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSObjectWithEmbedderSlots) {
        UniquePtrTqJSObjectWithEmbedderSlots::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSPluralRules {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSPluralRules) { UniquePtrTqJSPluralRules::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSPrimitiveWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSPrimitiveWrapper) {
        UniquePtrTqJSPrimitiveWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSPromise {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSPromise) { UniquePtrTqJSPromise::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSProxy) { UniquePtrTqJSProxy::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSRabGsabDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSRabGsabDataView) {
        UniquePtrTqJSRabGsabDataView::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSRawJson {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSRawJson) { UniquePtrTqJSRawJson::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSReceiver) { UniquePtrTqJSReceiver::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSRegExp {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSRegExp) { UniquePtrTqJSRegExp::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSRegExpStringIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSRegExpStringIterator) {
        UniquePtrTqJSRegExpStringIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSRelativeTimeFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSRelativeTimeFormat) {
        UniquePtrTqJSRelativeTimeFormat::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSSegmentIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSegmentIterator) {
        UniquePtrTqJSSegmentIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSSegmenter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSegmenter) { UniquePtrTqJSSegmenter::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSSegments {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSegments) { UniquePtrTqJSSegments::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSet) { UniquePtrTqJSSet::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSSetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSetIterator) { UniquePtrTqJSSetIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSShadowRealm {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSShadowRealm) { UniquePtrTqJSShadowRealm::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSSpecialObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSpecialObject) { UniquePtrTqJSSpecialObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSStringIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSStringIterator) {
        UniquePtrTqJSStringIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSSyncDisposableStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSSyncDisposableStack) {
        UniquePtrTqJSSyncDisposableStack::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalDuration) {
        UniquePtrTqJSTemporalDuration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalInstant) {
        UniquePtrTqJSTemporalInstant::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalPlainDate) {
        UniquePtrTqJSTemporalPlainDate::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalPlainDateTime) {
        UniquePtrTqJSTemporalPlainDateTime::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalPlainMonthDay) {
        UniquePtrTqJSTemporalPlainMonthDay::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalPlainTime) {
        UniquePtrTqJSTemporalPlainTime::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalPlainYearMonth) {
        UniquePtrTqJSTemporalPlainYearMonth::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTemporalZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTemporalZonedDateTime) {
        UniquePtrTqJSTemporalZonedDateTime::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSTypedArray) { UniquePtrTqJSTypedArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSV8BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSV8BreakIterator) {
        UniquePtrTqJSV8BreakIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSValidIteratorWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSValidIteratorWrapper) {
        UniquePtrTqJSValidIteratorWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSWeakCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSWeakCollection) {
        UniquePtrTqJSWeakCollection::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqJSWeakMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSWeakMap) { UniquePtrTqJSWeakMap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSWeakRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSWeakRef) { UniquePtrTqJSWeakRef::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSWeakSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSWeakSet) { UniquePtrTqJSWeakSet::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqJSWrappedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqJSWrappedFunction) {
        UniquePtrTqJSWrappedFunction::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqMap) { UniquePtrTqMap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqMegaDomHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqMegaDomHandler) { UniquePtrTqMegaDomHandler::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqMicrotask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqMicrotask) { UniquePtrTqMicrotask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqModule) { UniquePtrTqModule::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqModuleRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqModuleRequest) { UniquePtrTqModuleRequest::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqName {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqName) { UniquePtrTqName::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqObject) { UniquePtrTqObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqObjectBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqObjectBoilerplateDescription) {
        UniquePtrTqObjectBoilerplateDescription::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqObjectTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqObjectTemplateInfo) {
        UniquePtrTqObjectTemplateInfo::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqOddball {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqOddball) { UniquePtrTqOddball::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqOnHeapBasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqOnHeapBasicBlockProfilerData) {
        UniquePtrTqOnHeapBasicBlockProfilerData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPreparseData) { UniquePtrTqPreparseData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqPrimitiveHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPrimitiveHeapObject) {
        UniquePtrTqPrimitiveHeapObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPromiseCapability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPromiseCapability) {
        UniquePtrTqPromiseCapability::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPromiseFulfillReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPromiseFulfillReactionJobTask) {
        UniquePtrTqPromiseFulfillReactionJobTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPromiseReaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPromiseReaction) { UniquePtrTqPromiseReaction::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqPromiseReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPromiseReactionJobTask) {
        UniquePtrTqPromiseReactionJobTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPromiseRejectReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPromiseRejectReactionJobTask) {
        UniquePtrTqPromiseRejectReactionJobTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPromiseResolveThenableJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPromiseResolveThenableJobTask) {
        UniquePtrTqPromiseResolveThenableJobTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPropertyArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPropertyArray) { UniquePtrTqPropertyArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqPropertyCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPropertyCell) { UniquePtrTqPropertyCell::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqPropertyDescriptorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPropertyDescriptorObject) {
        UniquePtrTqPropertyDescriptorObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqProtectedFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqProtectedFixedArray) {
        UniquePtrTqProtectedFixedArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqProtectedWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqProtectedWeakFixedArray) {
        UniquePtrTqProtectedWeakFixedArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqPrototypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPrototypeInfo) { UniquePtrTqPrototypeInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqPrototypeSharedClosureInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqPrototypeSharedClosureInfo) {
        UniquePtrTqPrototypeSharedClosureInfo::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqRegExpBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqRegExpBoilerplateDescription) {
        UniquePtrTqRegExpBoilerplateDescription::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqRegExpData) { UniquePtrTqRegExpData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqRegExpDataWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqRegExpDataWrapper) {
        UniquePtrTqRegExpDataWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqRegExpMatchInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqRegExpMatchInfo) { UniquePtrTqRegExpMatchInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqScopeInfo) { UniquePtrTqScopeInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqScript) { UniquePtrTqScript::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqScriptContextTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqScriptContextTable) {
        UniquePtrTqScriptContextTable::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqScriptOrModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqScriptOrModule) { UniquePtrTqScriptOrModule::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqSeqOneByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSeqOneByteString) {
        UniquePtrTqSeqOneByteString::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSeqTwoByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSeqTwoByteString) {
        UniquePtrTqSeqTwoByteString::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSharedFunctionInfo) {
        UniquePtrTqSharedFunctionInfo::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSharedFunctionInfoWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSharedFunctionInfoWrapper) {
        UniquePtrTqSharedFunctionInfoWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSlicedString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSlicedString) { UniquePtrTqSlicedString::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqSloppyArgumentsElements {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSloppyArgumentsElements) {
        UniquePtrTqSloppyArgumentsElements::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSmallOrderedHashMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSmallOrderedHashMap) {
        UniquePtrTqSmallOrderedHashMap::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSmallOrderedHashSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSmallOrderedHashSet) {
        UniquePtrTqSmallOrderedHashSet::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSmallOrderedHashTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSmallOrderedHashTable) {
        UniquePtrTqSmallOrderedHashTable::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSmallOrderedNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSmallOrderedNameDictionary) {
        UniquePtrTqSmallOrderedNameDictionary::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSortState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSortState) { UniquePtrTqSortState::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSourceTextModule) {
        UniquePtrTqSourceTextModule::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSourceTextModuleInfoEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSourceTextModuleInfoEntry) {
        UniquePtrTqSourceTextModuleInfoEntry::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqStackFrameInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqStackFrameInfo) { UniquePtrTqStackFrameInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqStackTraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqStackTraceInfo) { UniquePtrTqStackTraceInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqString) { UniquePtrTqString::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqStruct) { UniquePtrTqStruct::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqSwissNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSwissNameDictionary) {
        UniquePtrTqSwissNameDictionary::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSymbol) { UniquePtrTqSymbol::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqSyntheticModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqSyntheticModule) { UniquePtrTqSyntheticModule::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTemplateInfo) { UniquePtrTqTemplateInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTemplateInfoWithProperties {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTemplateInfoWithProperties) {
        UniquePtrTqTemplateInfoWithProperties::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTemplateObjectDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTemplateObjectDescription) {
        UniquePtrTqTemplateObjectDescription::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqThinString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqThinString) { UniquePtrTqThinString::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTrustedByteArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTrustedByteArray) {
        UniquePtrTqTrustedByteArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTrustedFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTrustedFixedArray) {
        UniquePtrTqTrustedFixedArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTrustedFixedArrayBase) {
        UniquePtrTqTrustedFixedArrayBase::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTrustedForeign {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTrustedForeign) { UniquePtrTqTrustedForeign::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTrustedObject) { UniquePtrTqTrustedObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTrustedWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTrustedWeakFixedArray) {
        UniquePtrTqTrustedWeakFixedArray::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurbofanBitsetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurbofanBitsetType) {
        UniquePtrTqTurbofanBitsetType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurbofanHeapConstantType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurbofanHeapConstantType) {
        UniquePtrTqTurbofanHeapConstantType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurbofanOtherNumberConstantType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurbofanOtherNumberConstantType) {
        UniquePtrTqTurbofanOtherNumberConstantType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurbofanRangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurbofanRangeType) {
        UniquePtrTqTurbofanRangeType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurbofanType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurbofanType) { UniquePtrTqTurbofanType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTurbofanUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurbofanUnionType) {
        UniquePtrTqTurbofanUnionType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftFloat64RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftFloat64RangeType) {
        UniquePtrTqTurboshaftFloat64RangeType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftFloat64SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftFloat64SetType) {
        UniquePtrTqTurboshaftFloat64SetType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftFloat64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftFloat64Type) {
        UniquePtrTqTurboshaftFloat64Type::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftType) { UniquePtrTqTurboshaftType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqTurboshaftWord32RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftWord32RangeType) {
        UniquePtrTqTurboshaftWord32RangeType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftWord32SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftWord32SetType) {
        UniquePtrTqTurboshaftWord32SetType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftWord32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftWord32Type) {
        UniquePtrTqTurboshaftWord32Type::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftWord64RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftWord64RangeType) {
        UniquePtrTqTurboshaftWord64RangeType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftWord64SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftWord64SetType) {
        UniquePtrTqTurboshaftWord64SetType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqTurboshaftWord64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqTurboshaftWord64Type) {
        UniquePtrTqTurboshaftWord64Type::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqUncompiledData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqUncompiledData) { UniquePtrTqUncompiledData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqUncompiledDataWithPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqUncompiledDataWithPreparseData) {
        UniquePtrTqUncompiledDataWithPreparseData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqUncompiledDataWithPreparseDataAndJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqUncompiledDataWithPreparseDataAndJob) {
        UniquePtrTqUncompiledDataWithPreparseDataAndJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqUncompiledDataWithoutPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqUncompiledDataWithoutPreparseData) {
        UniquePtrTqUncompiledDataWithoutPreparseData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqUncompiledDataWithoutPreparseDataWithJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqUncompiledDataWithoutPreparseDataWithJob) {
        UniquePtrTqUncompiledDataWithoutPreparseDataWithJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqUninitializedHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqUninitializedHeapNumber) {
        UniquePtrTqUninitializedHeapNumber::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmArray) { UniquePtrTqWasmArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmCapiFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmCapiFunctionData) {
        UniquePtrTqWasmCapiFunctionData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmContinuationObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmContinuationObject) {
        UniquePtrTqWasmContinuationObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmCustomMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmCustomMap) { UniquePtrTqWasmCustomMap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmCustomMapWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmCustomMapWrapper) {
        UniquePtrTqWasmCustomMapWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmExceptionTag {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmExceptionTag) {
        UniquePtrTqWasmExceptionTag::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmExportedFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmExportedFunctionData) {
        UniquePtrTqWasmExportedFunctionData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmFastApiCallData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmFastApiCallData) {
        UniquePtrTqWasmFastApiCallData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmFuncRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmFuncRef) { UniquePtrTqWasmFuncRef::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmFunctionData) {
        UniquePtrTqWasmFunctionData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmGlobalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmGlobalObject) {
        UniquePtrTqWasmGlobalObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmImportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmImportData) { UniquePtrTqWasmImportData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmInstanceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmInstanceObject) {
        UniquePtrTqWasmInstanceObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmInternalFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmInternalFunction) {
        UniquePtrTqWasmInternalFunction::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmMemoryObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmMemoryObject) {
        UniquePtrTqWasmMemoryObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmModuleObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmModuleObject) {
        UniquePtrTqWasmModuleObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmObject) { UniquePtrTqWasmObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmResumeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmResumeData) { UniquePtrTqWasmResumeData::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmStackObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmStackObject) { UniquePtrTqWasmStackObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmStringViewIter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmStringViewIter) {
        UniquePtrTqWasmStringViewIter::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmStruct) { UniquePtrTqWasmStruct::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmSuspenderObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmSuspenderObject) {
        UniquePtrTqWasmSuspenderObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmSuspendingObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmSuspendingObject) {
        UniquePtrTqWasmSuspendingObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTqWasmTableObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmTableObject) { UniquePtrTqWasmTableObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmTagObject) { UniquePtrTqWasmTagObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWasmTypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWasmTypeInfo) { UniquePtrTqWasmTypeInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWeakArrayList) { UniquePtrTqWeakArrayList::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWeakCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWeakCell) { UniquePtrTqWeakCell::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWeakFixedArray) { UniquePtrTqWeakFixedArray::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTqWeakHomomorphicFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTqWeakHomomorphicFixedArray) {
        UniquePtrTqWeakHomomorphicFixedArray::destroy::<(), (), ()>(this)
    }
}

#[inline]
pub unsafe fn make_unique_string_ref_type_check_result_ref(
    __args: TypeCheckResult,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut *const i8,
    __args_4: *mut VectorObjectPropertyUniquePtrAllocator,
    __args_5: *mut VectorStringAllocator,
) -> UniquePtrObjectPropertiesResult {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, VectorObjectPropertyUniquePtrAllocator);
    rt::temp!(t_4, VectorStringAllocator);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct_with_properties(
        p,
        __args,
        {
            <basic_string<i8>>::construct_copy(t.p(), __args_2);
            t.live()
        },
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), *__args_3, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        {
            *t_3.p() = VectorObjectPropertyUniquePtrAllocator::new_move(__args_4);
            t_3.live()
        },
        {
            *t_4.p() = VectorStringAllocator::new_move(__args_5);
            t_4.live()
        },
    );
    UniquePtrObjectPropertiesResult::with_p(p)
}

#[inline]
pub unsafe fn make_unique_i8_object_properties_result(
    __args: TypeCheckResult,
    __args_2: *const [i8; 17],
    __args_3: *const [i8; 25],
) -> UniquePtrObjectPropertiesResult {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct(
        p,
        __args,
        {
            <basic_string<i8>>::construct_with_s(t.p(), __args_2 as *const i8, rt::zeroed!(allocator<i8>));
            t.live()
        },
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), __args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
    );
    UniquePtrObjectPropertiesResult::with_p(p)
}

#[inline]
pub unsafe fn make_unique_string_ref_type_check_result(
    __args: TypeCheckResult,
    __args_2: *mut basic_string<i8>,
    __args_3: *const [i8; 26],
) -> UniquePtrObjectPropertiesResult {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct(
        p,
        __args,
        {
            <basic_string<i8>>::construct_copy(t.p(), __args_2);
            t.live()
        },
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), __args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
    );
    UniquePtrObjectPropertiesResult::with_p(p)
}

#[inline]
pub unsafe fn make_unique_string_basic_string(
    __args: TypeCheckResult,
    __args_2: *mut basic_string<i8>,
    __args_3: *const [i8; 18],
) -> UniquePtrObjectPropertiesResult {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct(
        p,
        __args,
        {
            <basic_string<i8>>::construct_move(t.p(), __args_2);
            t.live()
        },
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), __args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
    );
    UniquePtrObjectPropertiesResult::with_p(p)
}

#[inline]
pub unsafe fn make_unique_str_usize(
    __args: *const [i8; 10],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *const i32,
    __args_6: *mut VectorStructPropertyUniquePtrAllocator,
    __args_7: *mut PropertyKind,
) -> UniquePtrObjectProperty {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, VectorStructPropertyUniquePtrAllocator);
    let p = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    <basic_string<i8>>::construct_with_s(t.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::construct(
        p,
        t.live(),
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), *__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3,
        *__args_4,
        *__args_5 as usize,
        {
            *t_3.p() = VectorStructPropertyUniquePtrAllocator::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    UniquePtrObjectProperty::with_p(p)
}

#[inline]
pub unsafe fn make_unique_i8_object_property(
    __args: *const [i8; 20],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *const i32,
    __args_5: *const i32,
    __args_6: *mut VectorStructPropertyUniquePtrAllocator,
    __args_7: *mut PropertyKind,
) -> UniquePtrObjectProperty {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, VectorStructPropertyUniquePtrAllocator);
    let p = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    <basic_string<i8>>::construct_with_s(t.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::construct(
        p,
        t.live(),
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), __args_2 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_3.p() = VectorStructPropertyUniquePtrAllocator::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    UniquePtrObjectProperty::with_p(p)
}

#[inline]
pub unsafe fn make_unique_str_i32(
    __args: *const [i8; 31],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut usize,
    __args_6: *mut VectorStructPropertyUniquePtrAllocator,
    __args_7: *mut PropertyKind,
) -> UniquePtrObjectProperty {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, VectorStructPropertyUniquePtrAllocator);
    let p = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    <basic_string<i8>>::construct_with_s(t.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::construct(
        p,
        t.live(),
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), *__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5,
        {
            *t_3.p() = VectorStructPropertyUniquePtrAllocator::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    UniquePtrObjectProperty::with_p(p)
}

#[inline]
pub unsafe fn make_unique_0(__args: *mut VectorObjectPropertyUniquePtrAllocator) -> UniquePtrStackFrameResult {
    rt::temp!(t, VectorObjectPropertyUniquePtrAllocator);
    let p = rt::operator_new(size_of::<StackFrameResult>()) as *mut StackFrameResult;
    *t.p() = VectorObjectPropertyUniquePtrAllocator::new_move(__args);
    StackFrameResult::construct(p, t.live());
    UniquePtrStackFrameResult::with_p(p)
}

#[inline]
pub unsafe fn make_unique_str_ref(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *const i32,
    __args_5: *mut i32,
) -> UniquePtrStructProperty {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    let p = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    <basic_string<i8>>::construct_with_s(t.p(), __args, rt::zeroed!(allocator<i8>));
    StructProperty::construct(
        p,
        t.live(),
        {
            <basic_string<i8>>::construct_with_s(t_2.p(), *__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    UniquePtrStructProperty::with_p(p)
}
